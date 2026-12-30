pub mod adventure;

#[cfg(not(target_arch = "wasm32"))]
mod classic;
#[cfg(not(target_arch = "wasm32"))]
pub use classic::*;
