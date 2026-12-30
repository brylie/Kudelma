//! The Oscillator's unison: how many copies of its wave play, and how they
//! move against each other (`docs/design/oscillators.md`, Unison). The
//! algorithm is [`kudelma_dsp::unison`]; this adds the parameters, the seed,
//! and the step of whichever phase the copies read.

use super::stream_channel;
use crate::own_phase::{PhaseIn, PitchedPhase};
use kudelma_core::{CopiesNow, Param, ParamOptions, ParamSpec, PortIo, ProcessContext, param_index};
use kudelma_dsp::unison::{Copies, DRIFT_SPEEDS, MOST_COPIES, MOST_DETUNE, Settings, Unison};
use kudelma_rt::Smoothed;

/// How long a jump of `unison` takes to settle, in seconds.
const UNISON_GLIDE: f32 = 0.02;

/// `unison`: how many copies of the wave play.
pub(super) const UNISON_PARAM: ParamSpec = ParamSpec {
    name: "unison",
    label: "Unison",
    description: "How many copies of the wave play, each a little out of tune. 1 is the plain wave. Between two whole numbers, one copy is part way in, so a slow move opens the sound smoothly.",
    min: 1.0,
    max: MOST_COPIES as f32,
    default: 1.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.smooth(UNISON_GLIDE)
.key_step(1.0)
.counts_part_way();

/// `detune`: how far the outer copies stand from the pitch.
pub(super) const DETUNE_PARAM: ParamSpec = ParamSpec {
    name: "detune",
    label: "Detune",
    description: "How far the outer copies are from the pitch, above and below. The others stand evenly between.",
    min: 0.0,
    max: MOST_DETUNE as f32,
    default: Settings::DEFAULT.detune as f32,
    unit: "cents",
    options: ParamOptions::DEFAULT,
}
.shown_above_min("unison");

/// How long a jump of `stereo` takes to settle, in seconds.
const STEREO_GLIDE: f32 = 0.005;

/// `stereo`: how far the copies stand apart between left and right.
pub(super) const STEREO_PARAM: ParamSpec = ParamSpec {
    name: "stereo",
    label: "Stereo",
    description: "Spreads the copies between left and right, in the order of their pitches. Every second voice goes the other way round, so the sound stays in the middle. At 0 the sound is mono. Above 0 the modules after it play both sides, and take about twice the work.",
    min: 0.0,
    max: 1.0,
    default: Settings::DEFAULT.stereo,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.smooth(STEREO_GLIDE)
.percent()
.shown_above_min("unison");

/// `drift`: how far each copy wanders on its own.
pub(super) const DRIFT_PARAM: ParamSpec = ParamSpec {
    name: "drift",
    label: "Drift",
    description: "How far each copy's pitch wanders on its own, so the copies never settle into one beat. Drift speed sets how fast.",
    min: 0.0,
    max: 1.0,
    default: Settings::DEFAULT.drift as f32,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.percent()
.shown_above_min("unison");

/// `drift_speed`: how fast each copy wanders.
pub(super) const DRIFT_SPEED_PARAM: ParamSpec = ParamSpec {
    name: "drift_speed",
    label: "Drift speed",
    description: "How fast each copy wanders. Slow is a calm sway, and fast is a flutter. A copy with far to go takes longer, not faster.",
    min: DRIFT_SPEEDS[0] as f32,
    max: DRIFT_SPEEDS[1] as f32,
    default: Settings::DEFAULT.drift_speed as f32,
    unit: "cents/s",
    options: ParamOptions::DEFAULT,
}
.logarithmic()
.shown_above_min("unison");

/// `seed`: where the copies start, and how they wander.
pub(super) const SEED_PARAM: ParamSpec = ParamSpec {
    name: "seed",
    label: "Seed",
    description: "Picks where the copies start and how they drift. The same seed plays the same way. A new one takes effect on the drift at once, and on where the copies start the next time the patch does.",
    min: 1.0,
    max: 65_535.0,
    default: 1.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.shown_above_min("unison");

/// The Oscillator's streams: one lane, the word its copies start from.
pub(crate) const STREAMS: crate::rand::Streams = crate::rand::Streams::of(&super::OSCILLATOR, 1);

const UNISON: usize = param_index!(super::OSCILLATOR, "unison");
const DETUNE: usize = param_index!(super::OSCILLATOR, "detune");
const STEREO: usize = param_index!(super::OSCILLATOR, "stereo");
const DRIFT: usize = param_index!(super::OSCILLATOR, "drift");
const DRIFT_SPEED: usize = param_index!(super::OSCILLATOR, "drift_speed");
const SEED: usize = param_index!(super::OSCILLATOR, "seed");

/// The unison parameters of one call.
#[derive(Clone, Copy)]
pub(super) struct CopiesIn<'a> {
    count: Param<'a>,
    detune: Param<'a>,
    stereo: Param<'a>,
    drift: Param<'a>,
    drift_speed: Param<'a>,
    seed: Param<'a>,
}

impl<'a> CopiesIn<'a> {
    /// Reads them from `io`.
    pub(super) fn read(io: &PortIo<'a>) -> Self {
        Self {
            count: io.param(UNISON),
            detune: io.param(DETUNE),
            stereo: io.param(STEREO),
            drift: io.param(DRIFT),
            drift_speed: io.param(DRIFT_SPEED),
            seed: io.param(SEED),
        }
    }
}

/// The copies one voice of the Oscillator plays.
#[derive(Clone)]
pub(super) struct Copied {
    unison: Unison,
    /// How many copies the knob asks for.
    count: Smoothed,
    /// How far apart the copies stand between the sides.
    stereo: Smoothed,
    /// True while the output has a right side. Until then the copies stand in
    /// the middle, whatever the knob says, so they part from there.
    wide: bool,
    /// The Detune, Drift, and Drift speed knobs. Their steps never click.
    detune: f64,
    drift: f64,
    drift_speed: f64,
    /// The knob's seed. Only `set_param` writes it.
    seed: u32,
    /// The seed the copies run from: the modulated seed while an
    /// assignment is active, otherwise the knob's.
    active: u32,
    /// The stream these copies run, one for each voice.
    channel: usize,
    /// The phase cable's last value, for its step to the next; `None` while
    /// the own phase or the plain wave plays, and after a reset.
    cable: Option<f32>,
}

impl Copied {
    /// One plain copy, on the first stream.
    pub(super) fn new(sample_rate: f32) -> Self {
        let seed = SEED_PARAM.default as u32;
        Self {
            unison: Unison::new(sample_rate, STREAMS.word(seed, 0, 0)),
            count: Smoothed::new(UNISON_PARAM.default, sample_rate, UNISON_GLIDE),
            stereo: Smoothed::new(STEREO_PARAM.default, sample_rate, STEREO_GLIDE),
            wide: false,
            detune: Settings::DEFAULT.detune,
            drift: Settings::DEFAULT.drift,
            drift_speed: Settings::DEFAULT.drift_speed,
            seed,
            active: seed,
            channel: 0,
            cable: None,
        }
    }

    /// Takes the stream of the voice `ctx` is for, and starts again on it
    /// when it is another.
    pub(super) fn listen(&mut self, ctx: &ProcessContext<'_>) {
        let channel = stream_channel(ctx);
        if self.channel != channel {
            self.channel = channel;
            self.restart(self.active);
        }
    }

    /// Says whether the output has a right side in this call (stereo.md, An
    /// output that opens).
    pub(super) fn hear(&mut self, wide: bool) {
        self.wide = wide;
        if !wide {
            let asked = self.stereo.target();
            self.stereo.reset(0.0);
            self.stereo.set_target(asked);
        }
    }

    /// True when the plain wave plays alone for this whole call, so the
    /// module runs its wave as if there were no unison. It says so to the
    /// copies, and those that come later fade in.
    pub(super) fn rests(&mut self, input: &CopiesIn<'_>) -> bool {
        let rests = self.count.target() <= 1.0
            && self.count.gliding().is_none()
            && self.unison.is_plain()
            && (!self.wide || self.stereo.gliding().is_none())
            && !input.count.is_modulated()
            && !input.seed.is_modulated()
            && self.active == self.seed;
        if rests {
            self.unison.rest();
            self.cable = None;
        }
        rests
    }

    /// The copies for frame `i`, then one frame on. They move by the step of
    /// the phase they read: the cable's, or the own phase's, worked out from
    /// `speed`, a copy of that phase.
    #[inline]
    pub(super) fn tick(
        &mut self,
        input: &CopiesIn<'_>,
        i: usize,
        phase_in: &PhaseIn<'_>,
        speed: &PitchedPhase,
    ) -> Copies {
        let seed = input.seed.map_or(i, self.seed, |value| seed_from(value, self.seed));
        if seed != self.active {
            self.active = seed;
            self.unison.reseed(self.word());
        }
        let now = phase_in.cable_at(i);
        // The plain wave keeps no step, so the first copies after it do the
        // same whether this or `rests` played it: a block may begin anywhere.
        let last = core::mem::replace(&mut self.cable, now).filter(|_| !self.unison.is_plain());
        let step = match now {
            Some(now) => last.map_or(0.0, |last| step_between(last, now)),
            None => phase_in.own_step(i, speed),
        };
        let settings = Settings {
            copies: input.count.at_or(i, self.count.tick()),
            detune: input.detune.map_or(i, self.detune, |v| finite_or(v, self.detune)),
            drift: input.drift.map_or(i, self.drift, |v| finite_or(v, self.drift)),
            drift_speed: input
                .drift_speed
                .map_or(i, self.drift_speed, |v| finite_or(v, self.drift_speed)),
            stereo: if self.wide {
                self.facing() * input.stereo.at_or(i, self.stereo.tick())
            } else {
                0.0
            },
        };
        self.unison.tick(settings, step)
    }

    /// Which way the copies stand: 1 with the lowest at the left, on voices 1,
    /// 3, and so on, and -1 with it at the right, on the others. The first copy
    /// of every voice starts at the same place in the wave, so on one note they
    /// add up, and all on one side they would pull the sound there.
    #[inline]
    fn facing(&self) -> f32 {
        // Two streams for each voice.
        if (self.channel / 2).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        }
    }

    /// Sets a knob, if `index` is one of the unison's. Returns false for any
    /// other parameter, for the module to handle.
    pub(super) fn set_param(&mut self, index: usize, value: f32) -> bool {
        match index {
            UNISON => self.count.set_target(within(&UNISON_PARAM, value, self.count.target())),
            STEREO => self
                .stereo
                .set_target(within(&STEREO_PARAM, value, self.stereo.target())),
            DETUNE => self.detune = finite_or(value, self.detune),
            DRIFT => self.drift = finite_or(value, self.drift),
            DRIFT_SPEED => self.drift_speed = finite_or(value, self.drift_speed),
            // `tick` hands the copies a seed only when it changes.
            SEED => self.seed = seed_from(value, self.seed),
            _ => return false,
        }
        true
    }

    /// How many copies play now, and how far apart they stand, while a jump
    /// glides.
    pub(super) fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            UNISON => self.count.gliding(),
            STEREO => self.stereo.gliding(),
            _ => None,
        }
    }

    /// The copies that play now, for the picture: the pitches to a tenth of a
    /// cent and the levels to a hundredth, finer than a pixel, so a picture
    /// that would look the same is not drawn again.
    pub(super) fn now(&self) -> CopiesNow {
        let mut now = CopiesNow::default();
        for (k, copy) in now.copies.iter_mut().enumerate() {
            if let Some((cents, level)) = self.unison.shown(k).filter(|_| !self.unison.is_plain()) {
                copy.cents = (cents * 10.0).round() as f32 / 10.0;
                copy.level = (level * 100.0).ceil() / 100.0;
            }
        }
        now
    }

    /// The copies at their first places, with no glide.
    pub(super) fn reset(&mut self) {
        self.cable = None;
        self.count.reset(self.count.target());
        self.stereo.reset(self.stereo.target());
        self.restart(self.active);
    }

    /// Starts the copies again from `seed` on this voice's stream.
    fn restart(&mut self, seed: u32) {
        self.active = seed;
        self.unison.restart(self.word());
    }

    /// The word the copies run from: of the active seed on this voice's stream.
    fn word(&self) -> u32 {
        STREAMS.word(self.active, self.channel, 0)
    }
}

/// `value` held to the range of `spec`; `last` when it is not a number.
#[inline]
fn within(spec: &ParamSpec, value: f32, last: f32) -> f32 {
    if value.is_finite() {
        value.clamp(spec.min, spec.max)
    } else {
        last
    }
}

/// The seed for `value`, held to the knob's range; `last` when it is not a
/// number.
#[inline]
fn seed_from(value: f32, last: u32) -> u32 {
    if value.is_finite() {
        value.round().clamp(SEED_PARAM.min, SEED_PARAM.max) as u32
    } else {
        last
    }
}

/// `value`, or `last` when it is not a number. The copies hold it to its
/// range themselves.
#[inline]
fn finite_or(value: f32, last: f64) -> f64 {
    if value.is_finite() { f64::from(value) } else { last }
}

/// The shorter way from `last` to `now`, in cycles, from −1/2 to 1/2. 0 when
/// either is not a number.
#[inline]
fn step_between(last: f32, now: f32) -> f64 {
    let d = f64::from(now) - f64::from(last);
    d - d.round()
}
