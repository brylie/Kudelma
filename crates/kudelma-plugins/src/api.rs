//! Small private ABI for the two adapters. C++ holds opaque pointers.
//! All references are non-null. Each engine has exactly one caller at a time.
//! C++ must copy the returned samples before calling that engine again.
use crate::{
    engine::{Engine, Event},
    keyboard::FIRST,
    state::{Chunk, DEFAULT, Shared},
};
use std::sync::atomic::Ordering::{Acquire, Release};

/// Allocate the part shared by controller and audio processor.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_new() -> *mut Shared {
    Box::into_raw(Box::new(Shared::new()))
}

/// Free a control surface after the engine and view have gone.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn kp_delete(s: *mut Shared) {
    // SAFETY: the owner returns its unique allocation from kp_new exactly once.
    unsafe { drop(Box::from_raw(s)) }
}

/// Read a normalised factory setting.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_default(id: u32) -> f64 {
    DEFAULT.get(id as usize).copied().unwrap_or(0.)
}

/// Read a normalised live setting on either thread.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_get(s: &Shared, id: u32) -> f64 {
    s.get(id as usize)
}

/// Apply a normalised control from the editor, host or automation.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_set(s: &Shared, id: u32, value: f64) -> bool {
    s.set(id as usize, value)
}

/// Write the shared preset to a complete, caller-owned chunk.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_save(s: &Shared, dst: &mut Chunk) -> bool {
    s.save(dst)
}

/// Validate and restore a complete chunk without touching active voices here.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_load(s: &Shared, src: &Chunk) -> bool {
    s.load(src)
}

/// Send a local key from the editor without touching the audio object.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_audition(s: &Shared, key: u32, v: f32) {
    s.audition(key as usize, v)
}

/// A local emergency stop is independent of host automation.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_panic(s: &Shared) {
    // The host may have suspended processing after a mouse down.
    // Cancel that request too. A click after this stop must still play.
    for slot in &s.pending {
        slot.store(0, Release);
    }
    s.panic.store(true, Release)
}

/// Read the strike velocity while a key remains down.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_held(s: &Shared, key: u32) -> f32 {
    s.keys
        .get((key as usize).wrapping_sub(FIRST))
        .map_or(0., |v| f32::from_bits(v.load(Acquire)))
}

/// Read the actual damper, soft or sostenuto position including MIDI.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_pedal(s: &Shared, index: u32) -> f32 {
    s.pedals
        .get(index as usize)
        .map_or(0., |v| f32::from_bits(v.load(Acquire)))
}

/// Prepare a particular instance and sample rate on the control thread.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_activate(rate: f64) -> *mut Engine {
    if !(1000.0..=1536000.0).contains(&rate) {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(Engine::new(rate as f32)))
}

/// Give back the buffers after the last block.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn kp_deactivate(e: *mut Engine) {
    // SAFETY: the owner returns the unique non-null result of kp_activate once.
    unsafe { drop(Box::from_raw(e)) }
}

/// Forget every transient source of sound.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_reset(e: &mut Engine, s: &Shared) {
    e.reset(s)
}

/// Drain the local view at the start of a host process callback.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_begin(e: &mut Engine, s: &Shared) {
    e.begin(s)
}

/// Play, release or choke one addressed note.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_note(
    e: &mut Engine,
    s: &Shared,
    kind: i16,
    key: i16,
    channel: i16,
    id: i32,
    velocity: f32,
) {
    e.note(
        s,
        Event {
            kind,
            key,
            channel,
            id,
            velocity,
        },
    );
}

/// Ask if a CLAP note still has an acoustic tail.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_alive(e: &Engine, key: u32, channel: i16, id: i32) -> bool {
    e.alive(key as usize, channel, id)
}

/// Query acoustic activity before the room and master faders.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_motion(e: &Engine) -> bool {
    e.motion()
}

/// Apply a normalised external controller.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_controller(e: &mut Engine, s: &Shared, id: u16, v: f32) {
    e.controller(s, id, v)
}

/// Render up to 1024 stereo frames, with a fixed plane stride.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_render(e: &mut Engine, s: &Shared, count: u32) -> *const f32 {
    e.render(s, count as usize).as_ptr()
}
