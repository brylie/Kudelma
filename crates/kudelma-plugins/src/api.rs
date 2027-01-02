//! Small private ABI for the two adapters. C++ holds opaque pointers.
//! All references are non-null. Each engine has exactly one caller at a time.
//! C++ must copy the returned samples before calling that engine again.
use crate::{
    engine::Engine,
    parameter,
    state::{DEFAULT, Shared, stepped},
};
use std::ffi::{CStr, c_char, c_void};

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

/// A permanent, nul-terminated parameter name for the two host APIs.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_name(id: u32) -> *const c_char {
    crate::state::NAMES.get(id as usize).copied().unwrap_or(c"").as_ptr()
}

/// Match host step counts to the exact controls quantised by Shared.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_stepped(id: u32) -> bool {
    stepped(id as usize)
}

/// Write into the buffer supplied by the host. A short buffer is still terminated.
///
/// # Safety
/// A non-null output provides exclusive access to size writable bytes.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn kp_format(id: u32, value: f64, out: *mut u8, size: u32) -> bool {
    if out.is_null() || size == 0 {
        return false;
    }
    // Host buffers can be uninitialised. Write the label and its terminator
    // without forming a Rust reference to the destination.
    let mut label = [0; 16];
    let capacity = label.len().min(size as usize);
    let ok = parameter::format(id as usize, value, &mut label[..capacity]);
    let length = label.iter().take_while(|&&b| b != 0).count() + 1;
    // SAFETY: format reserves the last byte for the terminator. The local
    // array and the host buffer cannot overlap.
    unsafe { out.copy_from_nonoverlapping(label.as_ptr(), length) };
    ok
}

/// Leave the old value intact if the host submits incomplete text.
///
/// # Safety
/// The input is a valid C string and out points to a separate, writable double.
/// Either may be null.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn kp_parse(id: u32, text: *const c_char, out: *mut f64) -> bool {
    if text.is_null() || out.is_null() {
        return false;
    }
    // SAFETY: CLAP supplies a C string. VST3 converts to a bounded local buffer.
    let input = unsafe { CStr::from_ptr(text) };
    let Some(value) = input.to_str().ok().and_then(|s| parameter::parse(id as usize, s)) else {
        return false;
    };
    // SAFETY: the adapter supplies storage for one result, possibly uninitialised.
    unsafe { out.write(value) };
    true
}

type Step = unsafe extern "C" fn(*mut c_void, *mut u8, i32) -> i64;

/// Finish a full preset before changing any parameter.
///
/// # Safety
/// The adapter owns the context until return. Each callback reads or writes
/// at most the requested prefix and retains neither pointer.
// SAFETY: this symbol belongs only to Kudelma's private bridge.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn kp_stream(state: &Shared, load: bool, context: *mut c_void, step: Step) -> bool {
    state.transfer(load, |mut tail| {
        while !tail.is_empty() {
            // SAFETY: the live closure gets only the remaining, exclusively borrowed slice.
            let n = unsafe { step(context, tail.as_mut_ptr(), tail.len() as i32) };
            if n <= 0 || n > tail.len() as i64 {
                return false;
            }
            tail = &mut tail[n as usize..];
        }
        true
    })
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
    s.silence()
}

/// Read the strike velocity while a key remains down.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_held(s: &Shared, key: u32) -> f32 {
    s.held(key as usize)
}

/// Read the actual damper, soft or sostenuto position including MIDI.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_pedal(s: &Shared, index: u32) -> f32 {
    s.pedal(index as usize)
}

/// Prepare a particular instance and sample rate on the control thread.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_activate(s: &Shared, rate: f64) -> *mut Engine {
    if !(1000.0..=1536000.0).contains(&rate) {
        return std::ptr::null_mut();
    }
    Engine::activate(s, rate as f32).map_or(std::ptr::null_mut(), |engine| Box::into_raw(Box::new(engine)))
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

pub(crate) const ON: i16 = 1;
pub(crate) const OFF: i16 = 0;

/// A host note. Release and choke can include wildcard address fields.
#[derive(Clone, Copy)]
pub(crate) struct Event {
    pub(crate) kind: i16,
    pub(crate) key: i16,
    pub(crate) channel: i16,
    pub(crate) id: i32,
    pub(crate) velocity: f32,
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

#[cfg(not(feature = "patch-player"))]
/// Ask if a CLAP note still has an acoustic tail.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_alive(e: &Engine, key: u32, channel: i16, id: i32) -> bool {
    e.alive(key as usize, channel, id)
}

#[cfg(not(feature = "patch-player"))]
/// Query acoustic activity before the room and master faders.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_motion(e: &Engine) -> bool {
    e.motion()
}

/// Apply a normalised external controller.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_controller(e: &mut Engine, s: &Shared, id: u16, v: f32, channel: u8) {
    e.channel_control(s, id, v, channel)
}

/// Render up to 1024 stereo frames, with a fixed plane stride.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_render(e: &mut Engine, s: &Shared, count: u32) -> *const f32 {
    e.render(s, count as usize).as_ptr()
}
