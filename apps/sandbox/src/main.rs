use engine_runtime::{RuntimeConfig, run};

fn main() {
    if let Err(error) = initialize_logging() {
        eprintln!("could not initialize logging: {error}");
    }

    log::info!("starting K1 sandbox");
    if let Err(error) = run(RuntimeConfig::default()) {
        log::error!("sandbox failed: {error}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn initialize_logging() -> Result<(), String> {
    let environment = env_logger::Env::default().default_filter_or("info");
    env_logger::Builder::from_env(environment)
        .try_init()
        .map_err(|error| error.to_string())
}

#[cfg(target_arch = "wasm32")]
fn initialize_logging() -> Result<(), String> {
    #[cfg(debug_assertions)]
    console_error_panic_hook::set_once();

    console_log::init_with_level(log::Level::Info).map_err(|error| error.to_string())
}
