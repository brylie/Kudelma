//! Acoustic modules: instruments that are calculated as they are played
//! (docs/design/physical-instruments.md). The algorithms are in `loom_dsp`;
//! these modules add ports, parameters, smoothing, and guards.

mod bars;
mod bowed;
mod bowing;
mod drum;
#[cfg(test)]
mod playing;
mod plucked;
mod section;
mod shaker;

pub use bars::BARS_AND_BELLS;
#[cfg(test)]
pub(crate) use bowed::BOWED_STREAMS;
pub use bowed::BOWED_STRING;
pub use drum::DRUM;
#[cfg(test)]
pub(crate) use drum::DRUM_STREAMS;
use loom_core::signal::pitch;
use loom_core::{ModuleDescriptor, ParamSpec};
pub use plucked::PLUCKED_STRING;
#[cfg(test)]
pub(crate) use section::SECTION_STREAMS;
pub use section::STRING_SECTION;
#[cfg(test)]
pub(crate) use shaker::SHAKEN_STREAMS;
pub use shaker::SHAKER_AND_SCRAPER;

/// Every module of this set.
pub(crate) const MODULES: &[&ModuleDescriptor] = &[
    &BARS_AND_BELLS,
    &BOWED_STRING,
    &DRUM,
    &PLUCKED_STRING,
    &SHAKER_AND_SCRAPER,
    &STRING_SECTION,
];

/// The lowest and highest note, in hertz: a pitch beyond them plays at them.
const LOWEST_HZ: f32 = 8.0;
const HIGHEST_HZ: f32 = 20_000.0;

/// How long a knob that acts at once takes to arrive, in seconds.
const GLIDE: f32 = 0.02;

/// A swing this small is no longer seen.
const STILL: f32 = 1e-3;

/// `value` held in the range of `spec`, or its default when it is not a finite
/// number.
#[inline]
fn bounded(spec: &ParamSpec, value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(spec.min, spec.max)
    } else {
        spec.default
    }
}

/// The note of a pitch signal at `value`, in hertz, or `last` when it is no
/// number.
#[inline]
fn note(value: f32, last: f32) -> f32 {
    let hz = pitch::to_hz(value);
    if hz.is_finite() {
        hz.clamp(LOWEST_HZ, HIGHEST_HZ)
    } else {
        last
    }
}

/// How hard a stroke is at a velocity of `value`: none when it is no number.
#[inline]
fn strength(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }
}
