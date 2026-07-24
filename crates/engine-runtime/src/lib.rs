//! Window, lifecycle, and GPU bootstrap for the retro engine.

mod app;
mod error;
mod gpu;
mod platform;

pub use error::RuntimeError;

/// Settings used to launch the engine runtime.
#[derive(Clone, Debug)]
pub struct RuntimeConfig {
    pub title: String,
    pub initial_width: u32,
    pub initial_height: u32,
    pub clear_color: [f64; 4],
    pub updates_per_second: u32,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            title: "K1 Sandbox".to_owned(),
            initial_width: 960,
            initial_height: 540,
            clear_color: [0.04, 0.09, 0.16, 1.0],
            updates_per_second: 60,
        }
    }
}

/// Runs the platform event loop until the application exits.
pub fn run(config: RuntimeConfig) -> Result<(), RuntimeError> {
    if config.initial_width == 0 || config.initial_height == 0 {
        return Err(RuntimeError::InvalidConfig(
            "initial dimensions must be non-zero",
        ));
    }
    if config.updates_per_second == 0 {
        return Err(RuntimeError::InvalidConfig(
            "updates per second must be non-zero",
        ));
    }

    platform::run(app::RuntimeApp::new(config))
}
