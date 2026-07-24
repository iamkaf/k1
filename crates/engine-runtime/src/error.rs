/// A fatal runtime setup or event-loop error.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("could not create or run the event loop: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),

    #[error("could not create the application window: {0}")]
    Window(#[from] winit::error::OsError),

    #[error("could not create the GPU surface: {0}")]
    Surface(#[from] wgpu::CreateSurfaceError),

    #[error("no compatible GPU adapter is available: {0}")]
    Adapter(#[from] wgpu::RequestAdapterError),

    #[error("the GPU surface reported no supported {0}")]
    SurfaceCapabilities(&'static str),

    #[error("could not request a GPU device: {0}")]
    Device(#[from] wgpu::RequestDeviceError),

    #[error("invalid runtime configuration: {0}")]
    InvalidConfig(&'static str),

    #[cfg(target_arch = "wasm32")]
    #[error("browser window is unavailable")]
    BrowserWindowUnavailable,

    #[cfg(target_arch = "wasm32")]
    #[error("browser document is unavailable")]
    BrowserDocumentUnavailable,

    #[cfg(target_arch = "wasm32")]
    #[error("browser element #{0} was not found")]
    BrowserElementMissing(&'static str),

    #[cfg(target_arch = "wasm32")]
    #[error("browser element #{0} is not a canvas")]
    BrowserElementNotCanvas(&'static str),
}
