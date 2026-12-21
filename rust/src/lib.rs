pub mod math;
pub mod data;
pub mod fb;
pub mod art;
pub mod game;
pub mod render;

#[cfg(target_arch = "wasm32")]
pub mod wasm_api;
