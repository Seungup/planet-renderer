use wasm_bindgen::prelude::*;

mod camera;
pub mod geometry;
mod projection;
mod renderer;

pub use camera::Camera;
pub use renderer::PlanetRenderer;

#[wasm_bindgen(start)]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Info).ok();
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => ($crate::log(&format_args!($($t)*).to_string()))
}

pub(crate) use console_log;
