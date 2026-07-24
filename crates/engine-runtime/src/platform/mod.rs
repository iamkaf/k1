#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{exit, focus_canvas, initialize_gpu, run, window_attributes};
#[cfg(target_arch = "wasm32")]
pub(crate) use web::{exit, focus_canvas, run, window_attributes};
