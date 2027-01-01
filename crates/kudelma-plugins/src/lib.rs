//! Kudelma Pianos. The native adapters and the offline player share one
//! stereo keyboard. Each key plays the lab's own physical model.
//! Host interfaces and AppKit stay outside the Rust build.

mod controls;
mod keyboard;
mod room;

#[cfg(any(test, target_arch = "wasm32"))]
mod web;

#[cfg(not(target_arch = "wasm32"))]
mod api;
#[cfg(not(target_arch = "wasm32"))]
mod engine;
#[cfg(all(not(target_arch = "wasm32"), any(target_os = "linux", target_os = "windows", test)))]
mod panel;
#[cfg(not(target_arch = "wasm32"))]
mod parameter;
#[cfg(not(target_arch = "wasm32"))]
mod rates;
#[cfg(not(target_arch = "wasm32"))]
mod state;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
