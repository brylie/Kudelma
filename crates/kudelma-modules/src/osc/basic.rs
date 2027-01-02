//! `core.osc.oscillator`: the four basic waves in one module, chosen by
//! Shape (ADR-0103, `docs/design/oscillators.md`, The Oscillator).

use super::copies::{
    Copied, CopiesIn, DETUNE_PARAM, DRIFT_PARAM, DRIFT_SPEED_PARAM, SEED_PARAM, STEREO_PARAM, UNISON_PARAM,
};
use super::face::{self, NOTE_DISPLAYS};
use super::saw_table;
use crate::own_phase::{
    self, HardSync, OWN_OCTAVE, OWN_TUNE, OwnPhasePorts, PHASE_PORT, PITCH_PORT, PM_PORT, PhaseIn, PitchedPhase,
    SYNC_PORT,
};
use kudelma_core::{
    Channels, FillsRole, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, Param, ParamOptions, ParamSpec,
    PortDefault, PortIo, PortSpec, ProcessContext, SignalType, output_index, param_index, roles,
};
use kudelma_dsp::blend::{Law, MemberFade};
use kudelma_dsp::oscillator::{Basic, Blended, Shaped};
use kudelma_dsp::saw_table::SawTable;
use kudelma_dsp::unison::{Copies, Together};
use kudelma_rt::Smoothed;
use std::sync::Arc;

/// How long a change of shape fades, in seconds.
const SHAPE_FADE: f32 = 0.005;

/// The number of the Pulse in the Shape list, the one shape with a width.
const PULSE_SHAPE: u32 = 3;

/// `shape`: the wave, of four.
const SHAPE_PARAM: ParamSpec = ParamSpec {
    name: "shape",
    label: "Shape",
    description: "The wave: sine, triangle, saw or pulse. A change fades in 5 ms, so it does not click.",
    min: 0.0,
    max: 3.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.choices(&["Sine", "Triangle", "Saw", "Pulse"]);

/// `width`: how long the pulse is high, on the Pulse shape only.
const WIDTH_PARAM: ParamSpec = ParamSpec {
    name: "width",
    label: "Width",
    description: "Share of the cycle the pulse spends high. 50% is a square wave.",
    min: 0.01,
    max: 0.99,
    default: 0.5,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.smooth(0.005)
.percent()
.shown_when("shape", &[PULSE_SHAPE]);

/// `core.osc.oscillator`: a sine, triangle, saw, or pulse at its pitch, or
/// shaped from a phase cable.
pub static OSCILLATOR: ModuleDescriptor = ModuleDescriptor {
    id: "core.osc.oscillator",
    version: 1,
    name: "Oscillator",
    category: "Oscillator",
    family: kudelma_core::Family::Sources,
    description: "A sine, triangle, saw, or pulse wave at the pitch, clean on high notes too. Unison adds copies a little out of tune, Phase drives the wave, Phase mod moves where it is read, and Sync restarts it.",
    inputs: &[PITCH_PORT, PHASE_PORT, PM_PORT, SYNC_PORT],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "The wave, about -1 to 1. A saw and a pulse ripple beside their jumps, up to about 1.2, or 1.4 for a narrow pulse, more under Sync or fast Phase mod.",
        default: PortDefault::Value(0.0),
        range: kudelma_core::PortRange::Signal,
        channels: Channels::StereoWhen(STEREO_PARAM.name),
    }],
    params: &[
        SHAPE_PARAM,
        WIDTH_PARAM,
        OWN_TUNE,
        OWN_OCTAVE,
        UNISON_PARAM,
        DETUNE_PARAM,
        STEREO_PARAM,
        DRIFT_PARAM,
        DRIFT_SPEED_PARAM,
        SEED_PARAM,
    ],
    role: ModuleRole::Dsp(|config| Box::new(Oscillator::new(config))),
    panel: Panel::new(11, 18, &face::OSCILLATOR_WIDGETS),
    displays: NOTE_DISPLAYS,
    data: &[],
    roles: &[FillsRole::of(&roles::SOURCE)],
};

/// A schedule owns its table for its whole lifetime. Neither hard sync
/// nor a live swap needs to clone or drop an owning reference.
struct Oscillator {
    table: Arc<SawTable>,
    voice: Voice,
}

/// The running state of `core.osc.oscillator`.
#[derive(Clone)]
struct Voice {
    /// Reads every shape from one last phase, so a new shape goes on where
    /// the old one was.
    reader: Shaped,
    phase: PitchedPhase,
    sync: HardSync,
    /// The sync of the right side, while the output has one and syncs.
    right_sync: Option<HardSync>,
    /// The copies Unison plays, and how they stand against each other.
    copies: Copied,
    /// The shape set, a number in the Shape list.
    shape: usize,
    /// The fade between two shapes, by their numbers.
    fade: MemberFade,
    /// Glides on every shape, so it is where it would be when the shape
    /// becomes Pulse.
    width: Smoothed,
}

impl Oscillator {
    const PORTS: OwnPhasePorts = OwnPhasePorts::of(&OSCILLATOR);
    const OUT: usize = output_index!(OSCILLATOR, "out");
    const SHAPE: usize = param_index!(OSCILLATOR, "shape");
    const WIDTH: usize = param_index!(OSCILLATOR, "width");

    /// An Oscillator at its defaults, at phase 0.
    fn new(config: &ModuleConfig) -> Self {
        let rate = config.sample_rate;
        let width = &WIDTH_PARAM;
        let shape = shape_number(SHAPE_PARAM.default);
        Self {
            table: saw_table(),
            voice: Voice {
                reader: Shaped::new(),
                phase: PitchedPhase::new(rate),
                sync: HardSync::new(),
                right_sync: None,
                copies: Copied::new(rate),
                shape,
                fade: MemberFade::new((SHAPE_FADE * rate).round() as u32, shape),
                width: Smoothed::new(width.default, rate, width.options.smooth_seconds),
            },
        }
    }
}

/// The parameters of one call that shape the wave.
#[derive(Clone, Copy)]
struct WaveIn<'a> {
    table: &'a SawTable,
    shape: Param<'a>,
    width: Param<'a>,
    copies: CopiesIn<'a>,
}

/// A side of the output. The left one is also the mono one.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}

impl Voice {
    /// The shapes and gains of frame `i`, called once per frame.
    #[inline]
    fn wave(&mut self, input: &WaveIn<'_>, i: usize) -> Blended {
        let width = limited_width(input.width.at_or(i, self.width.tick()));
        let target = input.shape.map_or(i, self.shape, shape_number);
        Blended::new(self.fade.tick_with(target, Law::Linear), width)
    }

    /// The mono wave, with no sync.
    fn play(&mut self, input: &WaveIn<'_>, phase_in: &PhaseIn<'_>, out: &mut [f32]) {
        let plain = self.copies.rests(&input.copies);
        let settled = !input.shape.is_modulated()
            && !input.width.is_modulated()
            && self.width.gliding().is_none()
            && self.fade.rests_at(self.shape);
        if plain && settled && !out.is_empty() {
            // The wave of the first frame is the wave of them all.
            let wave = self.wave(input, 0);
            // A copy of its own, so the last phase need not go through memory
            // on every frame.
            let mut reader = self.reader;
            for (i, out) in out.iter_mut().enumerate() {
                *out = reader.tick(input.table, &wave, phase_in.at(i, &mut self.phase));
            }
            self.reader = reader;
        } else if plain {
            // One plain wave: no copy costs anything.
            for (i, out) in out.iter_mut().enumerate() {
                let wave = self.wave(input, i);
                *out = self.reader.tick(input.table, &wave, phase_in.at(i, &mut self.phase));
            }
        } else {
            for (i, out) in out.iter_mut().enumerate() {
                let (wave, copies) = (self.wave(input, i), self.copies_at(input, phase_in, i));
                let phase = phase_in.at(i, &mut self.phase);
                *out = self.reader.tick_copies(input.table, &wave, phase, &copies);
            }
        }
        self.sync.rest();
    }

    /// Both sides, with no sync. Each copy is read once.
    fn play_wide(&mut self, input: &WaveIn<'_>, phase_in: &PhaseIn<'_>, left: &mut [f32], right: &mut [f32]) {
        if self.copies.rests(&input.copies) {
            self.play(input, phase_in, left);
            right.copy_from_slice(left);
            return;
        }
        for (i, (left, right)) in left.iter_mut().zip(right).enumerate() {
            let (wave, copies) = (self.wave(input, i), self.copies_at(input, phase_in, i));
            let phase = phase_in.at(i, &mut self.phase);
            [*left, *right] = self.reader.tick_copies_wide(input.table, &wave, phase, &copies);
        }
        self.sync.rest();
    }

    /// The copies of frame `i`. The own phase must not have moved on yet, as
    /// its speed is read from it.
    #[inline]
    fn copies_at(&mut self, input: &WaveIn<'_>, phase_in: &PhaseIn<'_>, i: usize) -> Copies {
        self.copies.tick(&input.copies, i, phase_in, &self.phase)
    }

    /// One side while `sync` has a cable or the synced wave fades out.
    fn play_synced(&mut self, input: &WaveIn<'_>, phase_in: &PhaseIn<'_>, side: Side, out: &mut [f32]) {
        let Self {
            reader,
            phase,
            sync,
            copies,
            shape,
            fade,
            width,
            right_sync: _,
        } = self;
        let mut wave = |i: usize| {
            let width = limited_width(input.width.at_or(i, width.tick()));
            let target = input.shape.map_or(i, *shape, shape_number);
            Blended::new(fade.tick_with(target, Law::Linear), width)
        };
        if copies.rests(&input.copies) {
            return sync.run(phase_in, phase, out, wave, |wave, p| reader.tick(input.table, wave, p));
        }
        // The own phase's speed, from a copy, as `run` holds the phase.
        let speed = phase.clone();
        let together = |i: usize| {
            let copies = copies.tick(&input.copies, i, phase_in, &speed);
            Together {
                wave: wave(i),
                copies: if side == Side::Right {
                    copies.on_the_right()
                } else {
                    copies
                },
            }
        };
        sync.run(phase_in, phase, out, together, |sum: &Together<Blended>, p| {
            reader.tick_copies(input.table, &sum.wave, p, &sum.copies)
        });
    }
}

/// A `shape` value as a number in the list. The engine rounds a modulated
/// value, and this holds any other to the list; NaN gives the first.
#[inline]
pub(super) fn shape_number(value: f32) -> usize {
    (value.round().max(0.0) as usize).min(Basic::ALL.len() - 1)
}

/// A width the pulse can play: both its parts last some of the cycle.
#[inline]
pub(super) fn limited_width(width: f32) -> f32 {
    width.clamp(WIDTH_PARAM.min, WIDTH_PARAM.max)
}

impl Module for Oscillator {
    /// Takes the running state of another instance, a fade included
    /// (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        self.voice.clone_from(&other.voice);
        true
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let voice = &mut self.voice;
        voice.copies.listen(ctx);
        let input = WaveIn {
            table: &self.table,
            shape: io.param(Self::SHAPE),
            width: io.param(Self::WIDTH),
            copies: CopiesIn::read(io),
        };
        let (phase_in, out, right) = own_phase::split_wide(io, Self::PORTS, Self::OUT);
        voice.copies.hear(right.is_some());
        let synced = phase_in.syncing() || voice.sync.fading();
        let Some(right) = right else {
            voice.right_sync = None;
            return if synced {
                voice.play_synced(&input, &phase_in, Side::Left, out);
            } else {
                voice.play(&input, &phase_in, out);
            };
        };
        if synced {
            // The sync filter runs over the sum, so each side has a run of its
            // own, from the same phase. A side that comes in goes on from the
            // left one.
            let mut other = voice.clone();
            if let Some(sync) = voice.right_sync.take() {
                other.sync = sync;
            }
            voice.play_synced(&input, &phase_in, Side::Left, out);
            other.play_synced(&input, &phase_in, Side::Right, right);
            voice.right_sync = Some(other.sync);
        } else {
            voice.right_sync = None;
            voice.play_wide(&input, &phase_in, out, right);
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if Self::PORTS.set_param(&mut self.voice.phase, index, value) || self.voice.copies.set_param(index, value) {
            return;
        }
        match index {
            Self::SHAPE => self.voice.shape = shape_number(value),
            Self::WIDTH => self.voice.width.set_target(value),
            _ => {}
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        if index == Self::WIDTH {
            self.voice.width.gliding()
        } else {
            self.voice.copies.param_glide(index)
        }
    }

    /// Each voice's note, for the face (oscillators.md, Face).
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.voice.phase.pitch();
    }

    /// The copies that play, for the strip.
    fn readout_version(&self) -> u32 {
        self.voice.copies.now().version()
    }

    fn readout(&self, words: &mut [u32]) {
        self.voice.copies.now().write(words);
    }

    fn reset(&mut self) {
        let width = self.voice.width.target();
        self.voice.width.reset(width);
        self.voice.reader.reset(limited_width(width));
        self.voice.fade.reset(self.voice.shape);
        self.voice.phase.reset();
        self.voice.sync.reset();
        self.voice.right_sync = None;
        self.voice.copies.reset();
    }
}

#[cfg(test)]
mod tests;
