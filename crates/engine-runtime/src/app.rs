use std::sync::Arc;

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use engine_core::FixedStepClock;
use web_time::Instant;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use crate::{
    RuntimeConfig,
    gpu::{GpuState, RenderStatus},
    platform,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lifecycle {
    Uninitialized,
    GpuInitializing,
    Running,
    SurfaceSuspended,
    Failed,
}

#[cfg(target_arch = "wasm32")]
type GpuCompletion = Rc<RefCell<Option<Result<GpuState, crate::RuntimeError>>>>;

pub(crate) struct RuntimeApp {
    config: RuntimeConfig,
    lifecycle: Lifecycle,
    window: Option<Arc<Window>>,
    gpu: Option<GpuState>,
    clock: Option<FixedStepClock>,
    #[cfg(target_arch = "wasm32")]
    gpu_completion: Option<GpuCompletion>,
}

impl RuntimeApp {
    pub(crate) fn new(config: RuntimeConfig) -> Self {
        Self {
            config,
            lifecycle: Lifecycle::Uninitialized,
            window: None,
            gpu: None,
            clock: None,
            #[cfg(target_arch = "wasm32")]
            gpu_completion: None,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: &dyn std::fmt::Display) {
        log::error!("fatal runtime error: {error}");
        self.lifecycle = Lifecycle::Failed;
        platform::exit(event_loop);
    }

    fn install_gpu(&mut self, gpu: GpuState, event_loop: &ActiveEventLoop) {
        match FixedStepClock::new(self.config.updates_per_second) {
            Ok(clock) => {
                self.gpu = Some(gpu);
                self.clock = Some(clock);
                self.lifecycle = Lifecycle::Running;
                log::info!("runtime initialized");
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            Err(error) => self.fail(event_loop, &error),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn consume_gpu_completion(&mut self, event_loop: &ActiveEventLoop) {
        let result = self
            .gpu_completion
            .as_ref()
            .and_then(|completion| completion.borrow_mut().take());
        if let Some(result) = result {
            self.gpu_completion = None;
            match result {
                Ok(gpu) => self.install_gpu(gpu, event_loop),
                Err(error) => self.fail(event_loop, &error),
            }
        }
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_arch = "wasm32")]
        self.consume_gpu_completion(event_loop);

        if self.lifecycle != Lifecycle::Running {
            return;
        }

        let now = Instant::now();
        let Some(clock) = self.clock.as_mut() else {
            self.fail(event_loop, &"fixed-step clock is missing");
            return;
        };
        let frame_step = clock.advance(now);
        for _ in 0..frame_step.updates {
            // The first game-facing update boundary will be added with the sprite sandbox.
        }
        if frame_step.was_clamped {
            log::debug!("large frame gap clamped; dropping stale simulation time");
            clock.reset(now);
        }

        let Some(gpu) = self.gpu.as_mut() else {
            self.fail(event_loop, &"GPU state is missing");
            return;
        };
        match gpu.render(self.config.clear_color) {
            RenderStatus::Rendered => {}
            RenderStatus::Suboptimal | RenderStatus::Outdated => {
                log::warn!("surface was suboptimal or outdated; reconfiguring");
                gpu.reconfigure();
            }
            RenderStatus::Lost => {
                log::warn!("surface was lost; recreating it");
                if let Err(error) = gpu.recreate_surface() {
                    self.fail(event_loop, &error);
                }
            }
            RenderStatus::Timeout => {
                log::warn!("timed out while acquiring the next surface texture");
            }
            RenderStatus::Occluded => {}
            RenderStatus::Validation => {
                log::error!("surface texture acquisition failed validation");
            }
        }
    }
}

impl ApplicationHandler for RuntimeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.lifecycle == Lifecycle::SurfaceSuspended {
            if let Some(clock) = &mut self.clock {
                clock.reset(Instant::now());
            }
            if let Some(gpu) = &self.gpu {
                gpu.reconfigure();
                self.lifecycle = if gpu.can_render() {
                    Lifecycle::Running
                } else {
                    Lifecycle::SurfaceSuspended
                };
            }
            return;
        }
        if self.lifecycle != Lifecycle::Uninitialized {
            return;
        }

        let attributes = match platform::window_attributes(&self.config) {
            Ok(attributes) => attributes,
            Err(error) => {
                self.fail(event_loop, &error);
                return;
            }
        };
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, &error);
                return;
            }
        };
        self.window = Some(window.clone());
        self.lifecycle = Lifecycle::GpuInitializing;

        #[cfg(not(target_arch = "wasm32"))]
        match platform::initialize_gpu(window) {
            Ok(gpu) => self.install_gpu(gpu, event_loop),
            Err(error) => self.fail(event_loop, &error),
        }

        #[cfg(target_arch = "wasm32")]
        {
            let completion: GpuCompletion = Rc::new(RefCell::new(None));
            let future_completion = completion.clone();
            let wake_window = window.clone();
            wasm_bindgen_futures::spawn_local(async move {
                *future_completion.borrow_mut() = Some(GpuState::new(window).await);
                wake_window.request_redraw();
            });
            self.gpu_completion = Some(completion);
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        if matches!(self.lifecycle, Lifecycle::Running) {
            self.lifecycle = Lifecycle::SurfaceSuspended;
            if let Some(clock) = &mut self.clock {
                clock.reset(Instant::now());
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self
            .window
            .as_ref()
            .is_none_or(|window| window.id() != window_id)
        {
            return;
        }

        match event {
            WindowEvent::CloseRequested => platform::exit(event_loop),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size);
                    self.lifecycle = if gpu.can_render() {
                        Lifecycle::Running
                    } else {
                        Lifecycle::SurfaceSuspended
                    };
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            } => platform::focus_canvas(),
            WindowEvent::Occluded(false) => {
                if let Some(clock) = &mut self.clock {
                    clock.reset(Instant::now());
                }
                if self.gpu.as_ref().is_some_and(GpuState::can_render) {
                    self.lifecycle = Lifecycle::Running;
                }
            }
            WindowEvent::Occluded(true) => {
                if let Some(clock) = &mut self.clock {
                    clock.reset(Instant::now());
                }
                self.lifecycle = Lifecycle::SurfaceSuspended;
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_arch = "wasm32")]
        self.consume_gpu_completion(event_loop);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = event_loop;

        if self.lifecycle == Lifecycle::Running
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
    }
}
