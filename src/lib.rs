//! A Star in Seven Hearts. The geometry and playback tests run without a GPU.
#![cfg(any(target_arch = "wasm32", test))]

mod model;
mod reunion;
mod scene;
mod starlight;

#[cfg(target_arch = "wasm32")]
mod gpu;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::{Sky, start};
