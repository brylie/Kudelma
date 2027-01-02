//! The breath-driven Acoustic sources. Each module owns its descriptor,
//! controls, panel and instrument. The keyboard, the cycle of air and the
//! voice handover work alike. See docs/design/wind-instruments.md.

use super::{GLIDE, Knobs, LONGEST, OCTAVE, Rest, bounded, shifted, strength};
use crate::osc::stream_channel;
use crate::own_phase::PhaseCable;
use crate::rand::{Streams, seed_from, seed_param};
use kudelma_core::signal::{EdgeDetector, pitch, trigger};
use kudelma_core::{
    BodyShape, BodyWords, Channels, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FaceDraw, FaceKind,
    FaceSpec, Family, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, Param, ParamOptions, ParamSpec,
    PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SignalType, Widget, WindKind, input_index, param_index,
};
use kudelma_dsp::wind::{self, Play, Supply, Technique, breath::Breath};

mod controls;
mod picture;
use controls::*;
use picture::{Action, DISPLAYS, Reading, face};

/// The settings and the signs of movement belong to the instrument.
/// Only the keyboard, seed, breath timing and schedule swap are common.
trait Instrument<const K: usize>: Sized + Send + 'static {
    const DESCRIPTOR: &'static ModuleDescriptor;
    const STREAMS: Streams;
    const LUNGS_IN: usize;
    const OCTAVE: usize;
    const TECHNIQUE: usize;
    const LENGTH: usize;
    const SEED: usize;
    const GLIDING: [usize; K];

    /// Prepare a quiet player at the audio rate.
    fn new(rate: f32) -> Self;
    /// Read the actual air use, including a rest in a held note.
    fn breath(&self) -> &Breath;
    /// Return the instrument to rest.
    fn reset(&mut self);
    /// Pick up an existing stroke at a schedule change.
    fn copy_from(&mut self, other: &Self) -> bool;
    /// One sample with this instrument's controls.
    fn sound(&mut self, values: &[f32], play: &Play) -> f32;
    /// The movement on the face, at the end of one block.
    fn action(&self, values: &[f32]) -> Action;
}

/// Bind the shared controls by name in this particular descriptor. The
/// instrument chooses which of its own knobs move during the note.
macro_rules! player {
    ($module:ident, $streams:ident, [$($glide:ident),+]) => {
        const DESCRIPTOR: &'static ModuleDescriptor = &$module;
        const STREAMS: Streams = $streams;
        const LUNGS_IN: usize = input_index!($module, "lungs");
        const OCTAVE: usize = param_index!($module, "octave");
        const TECHNIQUE: usize = param_index!($module, "technique");
        const LENGTH: usize = param_index!($module, "breath_length");
        const SEED: usize = param_index!($module, "seed");
        const GLIDING: [usize; KNOBS] = [$($glide),+];

        #[inline]
        fn new(rate: f32) -> Self { Self::new(rate) }
        #[inline]
        fn breath(&self) -> &Breath { self.breath() }
        #[inline]
        fn reset(&mut self) { self.reset() }
        #[inline]
        fn copy_from(&mut self, other: &Self) -> bool { self.copy_from(other) }
    };
}

mod alto_sax;
mod baritone_sax;
mod bass_clarinet;
mod bassoon;
mod clarinet;
mod duduk;
mod flute;
mod horn;
mod oboe;
mod ocarina;
mod pan_flute;
mod piccolo;
mod recorder;
mod saxophone;
mod soprano_sax;
mod tenor_sax;
mod trombone;
mod trumpet;
mod tuba;

pub use alto_sax::ALTO_SAX;
pub use baritone_sax::BARITONE_SAX;
pub use bass_clarinet::BASS_CLARINET;
pub use bassoon::BASSOON;
pub use clarinet::CLARINET;
pub use duduk::DUDUK;
pub use flute::FLUTE;
pub use horn::HORN;
pub use oboe::OBOE;
pub use ocarina::OCARINA;
pub use pan_flute::PAN_FLUTE;
pub use piccolo::PICCOLO;
pub use recorder::SOPRANO_RECORDER;
pub use soprano_sax::SOPRANO_SAX;
pub use tenor_sax::TENOR_SAX;
pub use trombone::TROMBONE;
pub use trumpet::TRUMPET;
pub use tuba::TUBA;

#[cfg(test)]
pub(crate) use alto_sax::ALTO_SAX_STREAMS;
#[cfg(test)]
pub(crate) use baritone_sax::BARITONE_SAX_STREAMS;
#[cfg(test)]
pub(crate) use bass_clarinet::BASS_CLARINET_STREAMS;
#[cfg(test)]
pub(crate) use bassoon::BASSOON_STREAMS;
#[cfg(test)]
pub(crate) use clarinet::CLARINET_STREAMS;
#[cfg(test)]
pub(crate) use duduk::DUDUK_STREAMS;
#[cfg(test)]
pub(crate) use flute::FLUTE_STREAMS;
#[cfg(test)]
pub(crate) use horn::HORN_STREAMS;
#[cfg(test)]
pub(crate) use oboe::OBOE_STREAMS;
#[cfg(test)]
pub(crate) use ocarina::OCARINA_STREAMS;
#[cfg(test)]
pub(crate) use pan_flute::PAN_FLUTE_STREAMS;
#[cfg(test)]
pub(crate) use piccolo::PICCOLO_STREAMS;
#[cfg(test)]
pub(crate) use recorder::SOPRANO_RECORDER_STREAMS;
#[cfg(test)]
pub(crate) use soprano_sax::SOPRANO_SAX_STREAMS;
#[cfg(test)]
pub(crate) use tenor_sax::TENOR_SAX_STREAMS;
#[cfg(test)]
pub(crate) use trombone::TROMBONE_STREAMS;
#[cfg(test)]
pub(crate) use trumpet::TRUMPET_STREAMS;
#[cfg(test)]
pub(crate) use tuba::TUBA_STREAMS;

/// What the player does between the start of one note and the next.
#[derive(Clone, Copy)]
struct Keyboard {
    gate: EdgeDetector,
    pitch: f32,
    hz: f32,
    gain: f32,
    slew: f32,
    word: u32,
}

impl Keyboard {
    /// Start at full velocity, as on the laboratory keyboard.
    fn new(rate: f32) -> Self {
        Self {
            gate: EdgeDetector::new(),
            pitch: 0.0,
            hz: pitch::to_hz(0.0),
            gain: 1.0,
            slew: wind::per_sample(0.01, rate),
            word: 0,
        }
    }

    /// Keep a bad pitch out of the tube. A held key can slide with
    /// unchanged tonguing. Velocity controls both the tone and the level.
    #[inline]
    fn move_to(&mut self, pitch: f32, velocity: f32) {
        if pitch != self.pitch {
            self.pitch = pitch;
            // Even a finite cable can overflow the conversion to Hz.
            // A very high key plays at the top of the bore. A missing
            // number leaves the previous pitch alone.
            if pitch.is_finite() {
                self.hz = pitch::to_hz(pitch).clamp(wind::LOWEST_HZ, wind::HIGHEST_HZ);
            }
        }
        let target = 0.25 + 0.75 * velocity;
        self.gain += self.slew * (target - self.gain);
    }
}

/// One copy per voice, with P parameters and K gliding knobs.
struct Source<V, const P: usize, const K: usize> {
    instrument: V,
    key: Keyboard,
    targets: [f32; P],
    knobs: Knobs<K>,
    reading: Reading,
    rest: Rest,
}

impl<V: Instrument<K>, const P: usize, const K: usize> Source<V, P, K> {
    /// The instrument and every knob at rest.
    fn create(config: &ModuleConfig) -> Box<dyn Module> {
        let params = V::DESCRIPTOR.params;
        debug_assert_eq!(params.len(), P);
        Box::new(Self {
            instrument: V::new(config.sample_rate),
            key: Keyboard::new(config.sample_rate),
            targets: core::array::from_fn(|i| params[i].default),
            knobs: Knobs::new(params, V::GLIDING, config.sample_rate),
            reading: Reading::default(),
            rest: Rest::new(config.sample_rate),
        })
    }

    /// Keep glides moving under a cable, so removing one continues smoothly.
    #[inline]
    fn controls(&mut self, params: &[Param<'_>; P], i: usize) -> [f32; P] {
        let mut values = self.targets;
        for (index, value) in V::GLIDING.into_iter().zip(self.knobs.tick()) {
            values[index] = value;
        }
        for (index, value) in values.iter_mut().enumerate() {
            *value = params[index].map_or(i, *value, |v| bounded(&V::DESCRIPTOR.params[index], v));
        }
        values
    }
}

impl<V: Instrument<K>, const P: usize, const K: usize> Module for Source<V, P, K> {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        if !self.instrument.copy_from(&other.instrument) {
            return false;
        }
        self.key = other.key;
        self.targets = other.targets;
        self.knobs = other.knobs;
        self.reading = other.reading;
        self.rest = other.rest;
        true
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let spec = &V::DESCRIPTOR.params[index];
        let value = spec.clamp(bounded(spec, value));
        self.targets[index] = value;
        self.rest.wake();
        self.knobs.set(index, value);
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        self.knobs.gliding(index)
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let channel = stream_channel(ctx);
        let params = core::array::from_fn(|index| io.param(index));
        // A knob at rest returns its exact target. With no assignments we
        // can read those targets for the whole block, even in a long chord.
        let settled = !self.knobs.moves && params.iter().all(|p| !p.is_modulated());
        let own = io.uses_default(V::LUNGS_IN);
        let ([pitch, gate, velocity, lungs], [out, breath, turn]) = io.split::<{ INPUTS.len() }, { OUTPUTS.len() }>();
        let leader = PhaseCable::new(own, lungs);
        for i in 0..out.len() {
            if self.rest.is_on() {
                // A cable in Lungs moves Breath also with no note, so the player follows it.
                if own && self.key.gate.stays_low(&[gate[i]]) {
                    out[i] = 0.0;
                    breath[i] = self.instrument.breath().used();
                    turn[i] = trigger(false);
                    continue;
                }
                self.rest.wake();
            }
            let p = if settled {
                self.targets
            } else {
                self.controls(&params, i)
            };
            let velocity = strength(velocity[i]);
            self.key.move_to(shifted(pitch[i], p[V::OCTAVE].round()), velocity);
            let strike = self.key.gate.rising(gate[i]);
            if strike {
                self.key.word = V::STREAMS.word(seed_from(p[V::SEED]), channel, 0);
            }
            let supply = match leader.at(i) {
                Some(phase) => Supply::Follow(f64::from(strength(phase))),
                None if p[V::LENGTH] >= 0.5 => Supply::Endless,
                None => Supply::Turns,
            };
            let play = Play {
                hz: self.key.hz,
                gate: self.key.gate.is_high(),
                strike,
                velocity,
                technique: Technique::ALL[p[V::TECHNIQUE].round() as usize],
                supply,
                seed: self.key.word,
            };
            out[i] = self.key.gain * self.instrument.sound(&p, &play);
            let air = self.instrument.breath();
            breath[i] = air.used();
            turn[i] = trigger(air.turn);
            self.rest.hear(out[i], play.gate);
            if i + 1 == out.len() || self.rest.is_on() {
                self.reading = Reading::at(air, &play, self.instrument.action(&p));
            }
        }
    }

    fn displays(&self, values: &mut [f32]) {
        self.reading.write(values);
    }

    fn reset(&mut self) {
        self.instrument.reset();
        self.key = Keyboard::new(self.instrument.breath().rate());
        self.knobs.settle();
        self.reading = Reading::default();
        self.rest.wake();
    }
}

#[cfg(test)]
mod tests;
