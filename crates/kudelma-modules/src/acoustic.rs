//! Acoustic modules: instruments that are calculated as they are played
//! (docs/design/physical-instruments.md). The algorithms are in `kudelma_dsp`;
//! these modules add ports, parameters, smoothing, and guards.

mod bars;
mod bowed;
mod bowing;
mod cymbal;
mod drum;
mod hand;
#[cfg(test)]
mod playing;
mod plucked;
mod rest;
mod section;
mod shaker;
mod wind;

pub use bars::{
    BALAFON, BARS, BELLS, GLOCKENSPIEL, HAND_CHIMES, MARIMBA, TUBULAR_BELLS, TUBULAR_GLOCKENSPIEL, VIBRAPHONE,
    XYLOPHONE,
};
#[cfg(test)]
pub(crate) use bowed::{
    BOWED_STREAMS, CELLO_STREAMS, DOUBLE_BASS_STREAMS, ERHU_STREAMS, VIOLA_DA_GAMBA_STREAMS, VIOLA_STREAMS,
    VIOLIN_STREAMS,
};
pub use bowed::{BOWED_STRING, CELLO, DOUBLE_BASS, ERHU, VIOLA, VIOLA_DA_GAMBA, VIOLIN};
pub use cymbal::CYMBAL;
#[cfg(test)]
pub(crate) use cymbal::CYMBAL_STREAMS;
pub use drum::*;
use kudelma_core::signal::pitch;
use kudelma_core::{ModuleDescriptor, Param, ParamOptions, ParamSpec};
pub use plucked::{HARP, KORA, KOTO, LUTE, NYLON_GUITAR, PLUCKED_STRING, STEEL_GUITAR};
#[cfg(test)]
pub(crate) use section::SECTION_STREAMS;
pub use section::STRING_SECTION;
#[cfg(test)]
pub(crate) use shaker::SHAKEN_STREAMS;
pub use shaker::SHAKER;
pub use wind::{
    ALTO_SAX, BARITONE_SAX, BASS_CLARINET, BASSOON, CLARINET, DUDUK, FLUTE, HORN, OBOE, OCARINA, PAN_FLUTE, PICCOLO,
    SOPRANO_RECORDER, SOPRANO_SAX, TENOR_SAX, TROMBONE, TRUMPET, TUBA,
};
#[cfg(test)]
pub(crate) use wind::{
    ALTO_SAX_STREAMS, BARITONE_SAX_STREAMS, BASS_CLARINET_STREAMS, BASSOON_STREAMS, CLARINET_STREAMS, DUDUK_STREAMS,
    FLUTE_STREAMS, HORN_STREAMS, OBOE_STREAMS, OCARINA_STREAMS, PAN_FLUTE_STREAMS, PICCOLO_STREAMS,
    SOPRANO_RECORDER_STREAMS, SOPRANO_SAX_STREAMS, TENOR_SAX_STREAMS, TROMBONE_STREAMS, TRUMPET_STREAMS, TUBA_STREAMS,
};

use crate::time::MappedKnob;
use rest::Rest;

/// Every module of this set.
pub(crate) const MODULES: &[&ModuleDescriptor] = &[
    &BARS,
    &BELLS,
    &MARIMBA,
    &XYLOPHONE,
    &VIBRAPHONE,
    &GLOCKENSPIEL,
    &TUBULAR_BELLS,
    &HAND_CHIMES,
    &TUBULAR_GLOCKENSPIEL,
    &BALAFON,
    &BOWED_STRING,
    &NYLON_GUITAR,
    &STEEL_GUITAR,
    &HARP,
    &LUTE,
    &KOTO,
    &KORA,
    &VIOLIN,
    &VIOLA,
    &CELLO,
    &DOUBLE_BASS,
    &VIOLA_DA_GAMBA,
    &ERHU,
    &CYMBAL,
    &KICK,
    &SNARE,
    &TOM,
    &RIM,
    &BASS_DRUM,
    &TIMPANI,
    &FRAME_DRUM,
    &HAND_DRUM,
    &DJEMBE,
    &BONGO,
    &TABLA,
    &CLAP,
    &AGOGO,
    &COWBELL,
    &CLAVES,
    &WOODBLOCK,
    &HAT,
    &CRASH,
    &RIDE,
    &PLUCKED_STRING,
    &SHAKER,
    &STRING_SECTION,
    &BASSOON,
    &BASS_CLARINET,
    &CLARINET,
    &DUDUK,
    &FLUTE,
    &HORN,
    &OBOE,
    &OCARINA,
    &PAN_FLUTE,
    &PICCOLO,
    &SOPRANO_RECORDER,
    &TROMBONE,
    &TRUMPET,
    &TUBA,
    &SOPRANO_SAX,
    &ALTO_SAX,
    &TENOR_SAX,
    &BARITONE_SAX,
];

/// A named string omits the family's first control, Instrument. Keep
/// the shared player's indices for settings, smoothing and modulation.
#[derive(Clone, Copy, PartialEq, Eq)]
struct StringLayout {
    skipped: usize,
}

impl StringLayout {
    const FAMILY: Self = Self { skipped: 0 };
    const NAMED: Self = Self { skipped: 1 };

    /// Read modulation by the family index. A fixed instrument has none.
    fn read<'a>(self, io: &kudelma_core::PortIo<'a>, index: usize) -> Param<'a> {
        index.checked_sub(self.skipped).map(|i| io.param(i)).unwrap_or_default()
    }

    /// The control in the shared player that a panel control addresses.
    fn player(self, index: usize) -> usize {
        index + self.skipped
    }
}

/// The lowest and highest note, in hertz: a pitch beyond them plays at them.
const LOWEST_HZ: f32 = 8.0;
const HIGHEST_HZ: f32 = 20_000.0;

/// The Octave setting of every pitched instrument here, in the inspector: whole
/// octaves added to the note, worded and shown as on the oscillators. *Why -4
/// to 4:* an instrument plays about 7 octaves, so 4 either way covers every
/// useful move, as Pitch Math's does.
const OCTAVE: ParamSpec = ParamSpec {
    name: "octave",
    label: "Octave",
    description: "Shifts the pitch in octaves.",
    min: -4.0,
    max: 4.0,
    default: 0.0,
    unit: "oct",
    options: ParamOptions::DEFAULT,
}
.signed()
.integer();

/// The octave to play in frame `i`: the whole number nearest `param` while it
/// is modulated, otherwise `own`, held in Octave's range.
#[inline]
fn octave_at(param: &Param<'_>, i: usize, own: f32) -> f32 {
    bounded(&OCTAVE, param.map_or(i, own, f32::round))
}

/// The pitch signal `value` moved by `octave` whole octaves, on the note, so a
/// slide or a vibrato in `value` still follows. At 0 it is `value`, bit for bit.
#[inline]
fn shifted(value: f32, octave: f32) -> f32 {
    value + octave * pitch::PER_OCTAVE
}

/// A note in hertz moved by `octave` whole octaves, from -4 to 4: an exact power
/// of two, so 0 gives `hz` bit for bit, and the same on every machine. The
/// result is held to the notes a pitch can play.
#[inline]
fn hz_shifted(hz: f32, octave: f32) -> f32 {
    const POWERS: [f32; 9] = [0.0625, 0.125, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];
    let step = (octave.clamp(OCTAVE.min, OCTAVE.max) - OCTAVE.min) as usize;
    (hz * POWERS[step]).clamp(LOWEST_HZ, HIGHEST_HZ)
}

/// How long a knob that acts at once takes to arrive, in seconds.
const GLIDE: f32 = 0.02;

/// The longest ring that the face of a bar or a string tells, in seconds. The lowest
/// notes can ring longer.
const LONGEST: f32 = 60.0;

/// A swing this small is no longer seen.
const STILL: f32 = 1e-3;

/// The controls of a module that act at once, each on its way to where its knob is.
/// They glide in the knob's position, as the engine's own glide does, so a knob
/// follows one curve whether or not something moves it too (modulation.md, rule 9).
#[derive(Clone, Copy)]
struct Knobs<const N: usize> {
    /// Which parameters they are.
    indices: [usize; N],
    knobs: [MappedKnob; N],
    /// Their values in the last sample, and whether any was still on its way. Knobs
    /// rest most of the time, and then nothing is worked out.
    held: [f32; N],
    moves: bool,
}

impl<const N: usize> Knobs<N> {
    /// The knobs of `indices` in `params`, at rest on their defaults.
    fn new(params: &[ParamSpec], indices: [usize; N], sample_rate: f32) -> Self {
        Self {
            indices,
            knobs: indices.map(|index| MappedKnob::new(&params[index], sample_rate)),
            held: indices.map(|index| params[index].default),
            moves: true,
        }
    }

    /// Moves each on by one sample, and gives their values in the order of the
    /// indices.
    #[inline]
    fn tick(&mut self) -> [f32; N] {
        if self.moves {
            self.held = self.knobs.each_mut().map(MappedKnob::tick);
            self.moves = self.knobs.iter().any(MappedKnob::moves);
        }
        self.held
    }

    /// The knob of parameter `index`, if it glides.
    fn at(&self, index: usize) -> Option<usize> {
        self.indices.iter().position(|&own| own == index)
    }

    /// Sets parameter `index` to glide to `value`. False if it is none of these.
    fn set(&mut self, index: usize, value: f32) -> bool {
        let Some(k) = self.at(index) else {
            return false;
        };
        self.knobs[k].set_target(value);
        self.moves = true;
        true
    }

    /// The value that parameter `index` is gliding through, or `None` at rest.
    fn gliding(&self, index: usize) -> Option<f32> {
        self.knobs[self.at(index)?].gliding()
    }

    /// Jumps to where every knob is.
    fn settle(&mut self) {
        self.knobs.iter_mut().for_each(MappedKnob::settle);
        self.moves = true;
    }
}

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

#[cfg(test)]
mod tests;
