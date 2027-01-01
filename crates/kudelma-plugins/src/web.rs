//! Browser entry points. Each worklet owns its WebAssembly instance.
use crate::controls as key;
use crate::keyboard::Keyboard;
use std::cell::RefCell;

thread_local! {
    static KEYBOARD: RefCell<Option<Keyboard>> = const { RefCell::new(None) };
}

/// Start from the same voicing as a host with its trims centred.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn factory(upright: bool, deep: bool, index: usize) -> f32 {
    let [lid, hammer, bridge, room, action, bass] = key::voicing(upright, deep);
    match key::WORKLET.get(index).copied() {
        Some(key::LID) => lid,
        Some(key::HARDNESS) => hammer,
        Some(key::RESONANCE) => bridge,
        Some(key::ACTION) => action,
        Some(key::ROOM) => room / 100.,
        Some(key::BASS) => bass,
        Some(key::MODEL) => f32::from(upright),
        Some(key::SEED) => 1.,
        Some(key::VOLUME) => key::gain(0.6),
        _ => 0.,
    }
}

/// Convert the player's level slider to the keyboard's linear gain.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn gain(level: f64) -> f32 {
    key::gain(level)
}

/// Prepare this worklet at its output rate.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn init(sr: f32) {
    KEYBOARD.with_borrow_mut(|g| *g = Some(Keyboard::new(sr.clamp(32000., 192000.))))
}
/// Strike or release a MIDI key.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn note(n: usize, v: f32) {
    KEYBOARD.with_borrow_mut(|g| g.as_mut().unwrap().play(n, v))
}
/// Set a physical control or microphone setting.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn control(n: usize, v: f32) {
    if let Some(&slot) = key::WORKLET.get(n) {
        KEYBOARD.with_borrow_mut(|g| g.as_mut().unwrap().update(slot, v))
    }
}
/// Return the start of the fixed planar output buffer.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn render(n: usize) -> *const f32 {
    KEYBOARD.with_borrow_mut(|g| g.as_mut().unwrap().run(n).as_ptr())
}
/// Release the instrument and empty the room.
// SAFETY: this name belongs to the standalone worklet interface.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn clear() {
    KEYBOARD.with_borrow_mut(|g| g.as_mut().unwrap().clear())
}
