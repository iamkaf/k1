use std::sync::Arc;

use winit::{dpi::PhysicalSize, window::Window};

use crate::RuntimeError;

pub(crate) struct GpuState {
    instance: wgpu::Instance,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    _adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    configuration: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RenderStatus {
    Rendered,
    Suboptimal,
    Timeout,
    Occluded,
    Outdated,
    Lost,
    Validation,
}

impl GpuState {
    pub(crate) async fn new(window: Arc<Window>) -> Result<Self, RuntimeError> {
        let instance = wgpu::util::new_instance_with_webgpu_detection(
            wgpu::InstanceDescriptor::new_without_display_handle(),
        )
        .await;
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await?;

        let adapter_info = adapter.get_info();
        log::info!(
            "GPU adapter: {} ({:?}, {:?})",
            adapter_info.name,
            adapter_info.backend,
            adapter_info.device_type
        );

        let limits = wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("retro-engine device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
            })
            .await?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| capabilities.formats.first().copied())
            .ok_or(RuntimeError::SurfaceCapabilities("texture formats"))?;
        let alpha_mode = capabilities
            .alpha_modes
            .first()
            .copied()
            .ok_or(RuntimeError::SurfaceCapabilities("alpha modes"))?;
        let size = window.inner_size();
        let configuration = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };

        let state = Self {
            instance,
            window,
            surface,
            _adapter: adapter,
            device,
            queue,
            configuration,
            size,
        };
        if state.can_render() {
            state.surface.configure(&state.device, &state.configuration);
        }

        log::info!(
            "surface configured as {:?} at {}x{}",
            format,
            size.width,
            size.height
        );
        Ok(state)
    }

    pub(crate) fn resize(&mut self, size: PhysicalSize<u32>) {
        self.size = size;
        if !self.can_render() {
            log::debug!("surface suspended at zero size");
            return;
        }

        self.configuration.width = size.width;
        self.configuration.height = size.height;
        self.reconfigure();
        log::info!("surface resized to {}x{}", size.width, size.height);
    }

    pub(crate) fn can_render(&self) -> bool {
        self.size.width != 0 && self.size.height != 0
    }

    pub(crate) fn reconfigure(&self) {
        if self.can_render() {
            self.surface.configure(&self.device, &self.configuration);
        }
    }

    pub(crate) fn recreate_surface(&mut self) -> Result<(), RuntimeError> {
        self.surface = self.instance.create_surface(self.window.clone())?;
        self.reconfigure();
        Ok(())
    }

    pub(crate) fn render(&self, clear_color: [f64; 4]) -> RenderStatus {
        if !self.can_render() {
            return RenderStatus::Occluded;
        }

        let (frame, status) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => (frame, RenderStatus::Rendered),
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (frame, RenderStatus::Suboptimal),
            wgpu::CurrentSurfaceTexture::Timeout => return RenderStatus::Timeout,
            wgpu::CurrentSurfaceTexture::Occluded => return RenderStatus::Occluded,
            wgpu::CurrentSurfaceTexture::Outdated => return RenderStatus::Outdated,
            wgpu::CurrentSurfaceTexture::Lost => return RenderStatus::Lost,
            wgpu::CurrentSurfaceTexture::Validation => return RenderStatus::Validation,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("clear encoder"),
            });
        {
            let _clear_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("surface clear pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear_color[0],
                            g: clear_color[1],
                            b: clear_color[2],
                            a: clear_color[3],
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        status
    }
}
