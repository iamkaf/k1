use wasm_bindgen::JsCast;
use winit::{
    event_loop::{ActiveEventLoop, EventLoop},
    platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys},
    window::{Window, WindowAttributes},
};

use crate::{RuntimeConfig, RuntimeError, app::RuntimeApp};

const CANVAS_ID: &str = "game-canvas";

pub(crate) fn window_attributes(config: &RuntimeConfig) -> Result<WindowAttributes, RuntimeError> {
    let browser_window = web_sys::window().ok_or(RuntimeError::BrowserWindowUnavailable)?;
    let document = browser_window
        .document()
        .ok_or(RuntimeError::BrowserDocumentUnavailable)?;
    let element = document
        .get_element_by_id(CANVAS_ID)
        .ok_or(RuntimeError::BrowserElementMissing(CANVAS_ID))?;
    let canvas = element
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| RuntimeError::BrowserElementNotCanvas(CANVAS_ID))?;

    if let Err(error) = canvas.focus() {
        log::warn!("could not initially focus the game canvas: {error:?}");
    }

    Ok(Window::default_attributes()
        .with_title(&config.title)
        .with_canvas(Some(canvas)))
}

pub(crate) fn run(app: RuntimeApp) -> Result<(), RuntimeError> {
    let event_loop = EventLoop::new()?;
    event_loop.spawn_app(app);
    Ok(())
}

pub(crate) fn exit(event_loop: &ActiveEventLoop) {
    event_loop.exit();
}

pub(crate) fn focus_canvas() {
    let Some(browser_window) = web_sys::window() else {
        log::warn!("could not focus canvas: browser window is unavailable");
        return;
    };
    let Some(document) = browser_window.document() else {
        log::warn!("could not focus canvas: browser document is unavailable");
        return;
    };
    let Some(element) = document.get_element_by_id(CANVAS_ID) else {
        log::warn!("could not focus canvas: #{CANVAS_ID} is missing");
        return;
    };
    let Ok(canvas) = element.dyn_into::<web_sys::HtmlCanvasElement>() else {
        log::warn!("could not focus canvas: #{CANVAS_ID} is not a canvas");
        return;
    };
    if let Err(error) = canvas.focus() {
        log::warn!("could not focus the game canvas: {error:?}");
    }
}
