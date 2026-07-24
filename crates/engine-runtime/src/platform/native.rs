use winit::{
    dpi::LogicalSize,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowAttributes},
};

use crate::{RuntimeConfig, RuntimeError, app::RuntimeApp};

pub(crate) fn window_attributes(config: &RuntimeConfig) -> Result<WindowAttributes, RuntimeError> {
    Ok(Window::default_attributes()
        .with_title(&config.title)
        .with_inner_size(LogicalSize::new(
            config.initial_width,
            config.initial_height,
        ))
        .with_resizable(true))
}

pub(crate) fn run(mut app: RuntimeApp) -> Result<(), RuntimeError> {
    let event_loop = EventLoop::new()?;
    event_loop.run_app(&mut app)?;
    Ok(())
}

pub(crate) fn initialize_gpu(
    window: std::sync::Arc<Window>,
) -> Result<crate::gpu::GpuState, RuntimeError> {
    pollster::block_on(crate::gpu::GpuState::new(window))
}

pub(crate) fn exit(event_loop: &ActiveEventLoop) {
    event_loop.exit();
}

pub(crate) fn focus_canvas() {}
