//! Kudelma native instruments. Each build selects one Rust engine behind
//! the same host interface. The offline keyboard needs no native adapter.

#![cfg(any(feature = "pianos", all(feature = "patch-player", not(target_arch = "wasm32"))))]

pub(crate) const N: usize = 1024;
pub(crate) const VOICES: usize = 88;
pub(crate) const FIRST: usize = 21;

#[cfg(any(not(feature = "patch-player"), target_arch = "wasm32"))]
mod controls;
#[cfg(any(not(feature = "patch-player"), target_arch = "wasm32"))]
mod keyboard;
#[cfg(any(not(feature = "patch-player"), target_arch = "wasm32"))]
mod room;
#[cfg(any(all(test, not(feature = "patch-player")), target_arch = "wasm32"))]
mod web;

#[cfg(not(target_arch = "wasm32"))]
mod api;
#[cfg(all(not(feature = "patch-player"), not(target_arch = "wasm32")))]
mod engine;
#[cfg(all(feature = "patch-player", not(target_arch = "wasm32")))]
mod player;
#[cfg(all(feature = "patch-player", not(target_arch = "wasm32")))]
use player as engine;
#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "patch-player", target_os = "linux", target_os = "windows", test)
))]
mod panel;
#[cfg(not(target_arch = "wasm32"))]
mod parameter;
#[cfg(all(not(feature = "patch-player"), not(target_arch = "wasm32")))]
mod rates;
#[cfg(not(target_arch = "wasm32"))]
mod state;

#[cfg(all(test, not(target_arch = "wasm32"), debug_assertions))]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

#[cfg(all(test, not(feature = "patch-player"), not(target_arch = "wasm32")))]
mod tests;
