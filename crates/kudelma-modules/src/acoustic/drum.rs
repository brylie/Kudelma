//! Separate drum voices (MT-ACOUS-07 and MT-ACOUS-13). Each ringing
//! body has its own one-shot, including the two heads of a pair.

use super::hand::{Hand, Stroke};
use super::{GLIDE, Knobs, OCTAVE, bounded, hz_shifted, note, shifted, strength};
use crate::osc::stream_channel;
use crate::rand::{Streams, seed_from, seed_param};
use kudelma_core::signal::EdgeDetector;
use kudelma_core::{
    Channels, Contour, ContourDraw, ContourPart, ContourStage, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec,
    FaceDraw, FaceKind, FaceSpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec,
    PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SignalType, Widget, output_index, param_index,
};
use kudelma_dsp::{blend, clap, cymbals, envelope, skins};

mod panels;
pub use panels::*;
mod bodies;
use bodies::{Head, Plate};

/// Shared prefix of the controls in every panel.
const TUNE: usize = param_index!(KICK, "tune");
const ATTACK: usize = param_index!(KICK, "attack");
const DECAY: usize = param_index!(KICK, "decay");
const LEVEL: usize = param_index!(KICK, "level");
const PAN: usize = param_index!(KICK, "pan");
const VARIATION: usize = param_index!(KICK, "variation");
const SEED: usize = param_index!(KICK, "seed");
const OUT: usize = output_index!(KICK, "out");

/// One independent resonator or group of hands.
trait Body: Copy + Send + 'static {
    /// An optional switched input in addition to Gate and Velocity.
    fn control(&self) -> Option<usize> {
        None
    }
    /// Start a fresh noise stream while ringing.
    fn reseed(&mut self, seed: u32);
    /// Stop the previous hit completely.
    fn silence(&mut self);
    /// Render a sample, with a new hit only on the rising edge.
    fn play(&mut self, p: &[f32], cable: Option<f32>, hit: Option<Stroke>) -> f32;
}

/// One or two drums sharing the same panel and gate.
#[derive(Clone)]
struct Player<B, const N: usize, const H: usize> {
    streams: &'static Streams,
    ports: [usize; 2],
    bodies: [B; H],
    envelopes: [envelope::Envelope; H],
    hand: Hand,
    gate: EdgeDetector,
    knobs: Knobs<N>,
    seed: u32,
    channel: usize,
    last: usize,
}

impl<B: Body, const N: usize, const H: usize> Player<B, N, H> {
    /// Only the control thread constructs a player.
    fn new(config: &ModuleConfig, streams: &'static Streams, ports: [usize; 2], bodies: [B; H]) -> Self {
        let d = streams.descriptor;
        let seed = seed_from(d.params[SEED].default);
        let mut player = Self {
            streams,
            ports,
            bodies,
            envelopes: core::array::from_fn(|_| envelope::Envelope::new(config.sample_rate)),
            hand: Hand::new(streams.word(seed, 0, 1)),
            gate: EdgeDetector::new(),
            knobs: Knobs::new(d.params, core::array::from_fn(|i| i), config.sample_rate),
            seed,
            channel: 0,
            last: 0,
        };
        player.reseed(seed, 0);
        player
    }

    /// Lane one moves the player's hand. Lane zero supplies the sound.
    fn reseed(&mut self, seed: u32, channel: usize) {
        self.seed = seed;
        self.channel = channel;
        self.hand = Hand::new(self.streams.word(seed, channel, 1));
        for body in &mut self.bodies {
            body.reseed(self.streams.word(seed, channel, 0).max(1));
        }
    }
}

impl<B: Body, const N: usize, const H: usize> Module for Player<B, N, H> {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        if self.streams.descriptor.id != other.streams.descriptor.id {
            return false;
        }
        self.clone_from(other);
        true
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let spec = &self.streams.descriptor.params[index];
        self.knobs.set(index, bounded(spec, value));
        if spec.options.smooth_seconds == 0.0 {
            self.knobs.knobs[index].settle();
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        self.knobs.gliding(index)
    }

    fn reset(&mut self) {
        self.gate.reset();
        self.knobs.settle();
        for body in &mut self.bodies {
            body.silence();
        }
        self.envelopes.iter_mut().for_each(envelope::Envelope::reset);
        self.reseed(seed_from(self.knobs.knobs[SEED].value()), self.channel);
        self.last = 0;
    }

    fn displays(&self, values: &mut [f32]) {
        if let [level, place] = values {
            let env = &self.envelopes[self.last];
            *level = env.level();
            *place = env.place(0.0, 0.0);
        }
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let d = self.streams.descriptor;
        let channel = stream_channel(ctx);
        let [gate, velocity] = self.ports.map(|j| io.stereo_input(j)[0]);
        let cable = self.bodies[0]
            .control()
            .filter(|&j| !io.uses_default(j))
            .map(|j| io.stereo_input(j)[0]);

        let params = self.knobs.indices.map(|j| io.param(j));
        let [left, right] = io.stereo_output(OUT);
        for i in 0..left.len() {
            let mut p = self.knobs.tick();
            for (j, v) in p.iter_mut().enumerate() {
                *v = params[j].map_or(i, *v, |x| bounded(&d.params[j], x));
            }
            let seed = seed_from(p[SEED]);
            if self.seed != seed || self.channel != channel {
                self.reseed(seed, channel)
            }
            let trigger = self.gate.rising(gate[i]) && strength(velocity[i]) > 0.0;
            let hit = trigger.then(|| {
                self.last = if H == 2 && p[param_index!(BONGO, "stroke")].round() >= 2.0 {
                    1
                } else {
                    0
                };
                self.hand.stroke(
                    p[VARIATION],
                    Stroke {
                        velocity: strength(velocity[i]),
                        place: 0.5,
                        hardness: 0.5,
                    },
                )
            });
            let mut sum = 0.0;
            for (j, (body, env)) in self.bodies.iter_mut().zip(&mut self.envelopes).enumerate() {
                let strike = hit.filter(|_| self.last == j);
                let gain = env.tick(
                    strike.is_some(),
                    envelope::Settings {
                        delay: 0.0,
                        attack: p[ATTACK],
                        hold: 0.0,
                        decay: p[DECAY],
                        sustain: 0.0,
                        release: 0.0,
                        mode: envelope::Mode::Ad,
                        looping: false,
                        power: 2.0,
                    },
                );
                if env.ended() {
                    body.silence();
                } else if gain > 0.0 || strike.is_some() {
                    sum += gain * body.play(&p, cable.map(|x| x[i]), strike);
                }
            }
            let (l, r) = blend::pan(p[PAN]);
            left[i] = sum * p[LEVEL] * l.max(0.0);
            right[i] = sum * p[LEVEL] * r;
        }
    }
}

#[cfg(test)]
mod tests;
