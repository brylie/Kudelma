//! One struck instrument per module. The family modules share the same
//! resonators and the same drawing of a struck body.

use super::*;
use crate::acoustic::hz_shifted;
use kudelma_core::{input_index, output_index};
use kudelma_dsp::{blend, oscillator::sine, phase::Phasor};

mod panels;
pub use panels::*;

/// The first two controls are common. Only bars have Position.
const TUNE: usize = param_index!(MARIMBA, "tune");
const HARDNESS: usize = param_index!(MARIMBA, "hardness");
const POSITION: usize = param_index!(MARIMBA, "position");
const BEATS: usize = param_index!(TUBULAR_BELLS, "beats");
const MALLET: usize = param_index!(BALAFON, "mallet");
const RATE: usize = param_index!(VIBRAPHONE, "rate");
const DEPTH: usize = param_index!(VIBRAPHONE, "depth");

/// The clapper has no Position control. Resolve the following indices
/// from each panel once, so a missing knob cannot move a neighbour.
struct Controls {
    ring: usize,
    damp: usize,
    level: usize,
    pan: usize,
    let_ring: usize,
    octave: usize,
}

/// One sounding note, including the motor that turns between strikes.
#[derive(Clone)]
struct Solo<const N: usize> {
    descriptor: &'static ModuleDescriptor,
    controls: &'static Controls,
    settings: Settings,
    rate: f32,
    motor: Phasor,
    gate: EdgeDetector,
    knobs: Knobs<N>,
    solid: Solid,
    rest: Rest,
}

impl<const N: usize> Solo<N> {
    /// A silent voice with its tube open.
    fn new(d: &'static ModuleDescriptor, instrument: Instrument, rate: f32, controls: &'static Controls) -> Self {
        Self {
            descriptor: d,
            controls,
            settings: Settings::usual(instrument, d.params[TUNE].default),
            rate,
            motor: Phasor::new(),
            gate: EdgeDetector::new(),
            knobs: Knobs::new(d.params, core::array::from_fn(|i| i), rate),
            solid: Solid::solo(rate),
            rest: Rest::new(rate),
        }
    }

    /// The vane moves without retriggering on a new note. Only the
    /// fundamental couples to the tube in the solid model.
    #[inline]
    fn opening(&mut self, p: &[f32]) -> f32 {
        let phase = self.motor.tick(Phasor::step_for(p[RATE], self.rate));
        if p[DEPTH] == 0.0 {
            return 1.0;
        }
        1.0 - p[DEPTH] * (0.5 - 0.5 * sine(phase + 0.25))
    }
}

impl<const N: usize> Module for Solo<N> {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(old) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        if old.settings.instrument != self.settings.instrument {
            return false;
        }
        self.clone_from(old);
        true
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if let Some(spec) = self.descriptor.params.get(index) {
            self.knobs.set(index, bounded(spec, value));
            self.rest.wake();
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        self.knobs.gliding(index)
    }

    fn reset(&mut self) {
        self.motor = Phasor::new();
        self.gate.reset();
        self.knobs.settle();
        self.solid.reset();
        self.rest.wake();
        self.settings = Settings::usual(self.settings.instrument, self.knobs.knobs[TUNE].value());
    }

    fn displays(&self, values: &mut [f32]) {
        if let [swing, rings] = values {
            *swing = (2.0 * self.solid.swing()).min(1.0);
            *rings = self.solid.rings(&self.settings).min(LONGEST);
        }
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let d = self.descriptor;
        let params = self.knobs.indices.map(|j| io.param(j));
        let pitched = !io.uses_default(input_index!(MARIMBA, "pitch"));
        let pitch = io.stereo_input(input_index!(MARIMBA, "pitch"))[0];
        let gate = io.stereo_input(input_index!(MARIMBA, "gate"))[0];
        let velocity = io.stereo_input(input_index!(MARIMBA, "velocity"))[0];
        let [left, right] = io.stereo_output(output_index!(MARIMBA, "out"));
        // The motor turns on with no note, and the next one meets it where it is.
        let turns = self.settings.instrument == Instrument::Vibraphone;
        for i in 0..left.len() {
            if self.rest.is_on() {
                if !turns && self.gate.stays_low(&[gate[i]]) {
                    left[i] = 0.0;
                    right[i] = 0.0;
                    continue;
                }
                self.rest.wake();
            }
            let mut p = self.knobs.tick();
            for (j, v) in p.iter_mut().enumerate() {
                *v = params[j].map_or(i, *v, |x| bounded(&d.params[j], x));
            }
            let strike = (self.gate.rising(gate[i]) && strength(velocity[i]) > 0.0).then(|| {
                let octave = p[self.controls.octave].round();
                self.settings.hz = if pitched {
                    note(shifted(pitch[i], octave), self.settings.hz)
                } else {
                    hz_shifted(p[TUNE], octave)
                };
                self.settings.hardness = if self.settings.instrument == Instrument::Balafon {
                    kudelma_dsp::solids::balafon_hardness(p[MALLET], p[HARDNESS])
                } else {
                    p[HARDNESS]
                };
                if self.settings.instrument.has_place() {
                    self.settings.place = p[POSITION];
                }
                strength(velocity[i])
            });
            self.settings.ring = p[self.controls.ring];
            self.settings.damp = p[self.controls.damp];
            match self.settings.instrument {
                Instrument::Vibraphone => self.settings.resonator = self.opening(&p),
                Instrument::TubularBells => self.settings.beats = p[BEATS],
                _ => {}
            }
            let free = p[self.controls.let_ring] >= 0.5 || self.gate.is_high();
            let sound = self.solid.tick(&self.settings, strike, free);
            self.rest.hear(sound, self.gate.is_high());
            let y = sound * p[self.controls.level];
            let (l, r) = blend::pan(p[self.controls.pan]);
            left[i] = l.max(0.0) * y;
            right[i] = r * y;
        }
    }
}

#[cfg(test)]
mod tests;
