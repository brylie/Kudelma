//! Hard sync: a shape whose own phase restarts each time another phase, the
//! master, wraps, with the jump that makes band-limited.
//!
//! A restart can fall anywhere inside a sample, and the wave jumps from
//! wherever it was. So the correction needs two things a plain shape function
//! does not have: where in the sample the edge fell, and how big the jump is.
//! [`edge_fraction`] finds the first from the master's phase, and [`Synced`]
//! works out the second from its own phase.
//!
//! The corrections are the polynomial ones of [`crate::oscillator`]: a step
//! correction (as [`crate::oscillator::poly_blep`]) scaled by the jump, and a
//! ramp correction (as [`crate::oscillator::poly_blamp`]) scaled by the change
//! of slope, for a sine or a triangle cut part way. Each covers the sample
//! before the edge and the sample after it. The sample before has already
//! been played when the edge is found, so [`Synced::tick`] returns its part
//! apart, as [`Tick::before`]: a caller that delays its output by one sample
//! adds it, and one that does not leaves it out and keeps the part after the
//! edge only.
//!
//! Sources: V. Välimäki, J. Pekonen, and J. Nam, "Perceptually informed
//! synthesis of bandlimited classical waveforms using integrated polynomial
//! interpolation", J. Acoust. Soc. Am. 131(1), 2012, pages 974 to 986 (each
//! discontinuity corrected by its height, at its fraction of a sample); E.
//! Brandt, "Hard Sync Without Aliasing", ICMC 2001, pages 365 to 368 (at a
//! sync, a band-limited step in place of the plain jump, placed by the
//! fraction past the last sample). The ramp correction and
//! the bookkeeping of edges that the restart cuts off are from first
//! principles. See `docs/learn/phase-and-cycles.md`.
//!
//! ```
//! use loom_dsp::hard_sync::{Shape, Synced, edge_fraction};
//! use loom_dsp::phase::Phasor;
//!
//! let (master_step, own_step) = (Phasor::step_for(220.0, 48_000.0), Phasor::step_for(594.0, 48_000.0));
//! let (mut master, mut slave) = (Phasor::new(), Synced::new());
//! let mut previous = master.tick(master_step);
//! slave.tick(&Shape::Saw, own_step, None);
//! for _ in 0..1_000 {
//!     let now = master.tick(master_step);
//!     // A caller finds the wrap with loom-core's `WrapDetector`.
//!     let edge = ((now - previous).abs() > 0.5).then(|| edge_fraction(previous, now));
//!     let tick = slave.tick(&Shape::Saw, own_step, edge);
//!     assert!(tick.value.abs() <= 2.0);
//!     previous = now;
//! }
//! ```

use crate::phase::shortest_step;
use std::f64::consts::TAU;

/// A wave a [`Synced`] can play: any wave read from a phase. The four basic
/// shapes are [`Shape`]; a wavetable or a phase-modulated sine is another.
/// Each method is called per sample with no allocation, and [`Synced::tick`]
/// is generic over the wave, so the calls are static.
pub trait Wave {
    /// The wave at `t`, from 0 up to but not including 1, with no band limit.
    /// At a jump it is the value after it, read forward.
    fn value(&self, t: f64) -> f64;

    /// The wave's slope at `t`, per cycle. A wave that cannot say gives 0,
    /// and then a restart is corrected for its jump only.
    fn slope(&self, t: f64) -> f64;

    /// The wave's own jumps and corners, which a moving phase meets inside a
    /// cycle. A wave with none, such as a sine or a smooth table, gives an
    /// empty list: then only the restart is corrected.
    #[inline]
    fn features(&self) -> Features {
        Features::new()
    }

    /// Keeps a finished sample inside the wave's range. A pulse whose two
    /// edges fall in one sample can sum past 1; most waves leave the sample
    /// as it is.
    #[inline]
    fn limit(&self, y: f64) -> f64 {
        y
    }
}

/// The shapes of [`crate::oscillator`], as a [`Wave`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A sine, as [`crate::oscillator::sine`].
    Sine,
    /// A rising saw, as [`crate::oscillator::saw`]: -1 at phase 0, near 1 at
    /// the end of the cycle.
    Saw,
    /// A triangle lined up with the sine, as [`crate::oscillator::triangle`].
    Triangle,
    /// A pulse, as [`crate::oscillator::pulse`]: 1 up to `width`, then -1.
    /// `width` must be above 0 and below 1.
    Pulse {
        /// Where the pulse falls, from 0 to 1.
        width: f32,
    },
}

/// A jump or a corner of a wave, as a phase moving forward meets it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Feature {
    /// Where in the cycle, from 0 up to but not including 1.
    pub at: f64,
    /// How far the wave jumps, read forward.
    pub jump: f64,
    /// How far the slope changes, per cycle, read forward.
    pub bend: f64,
}

/// The jumps and corners of a wave: at most [`Features::MAX`], kept in place
/// so a list costs no allocation.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Features {
    list: [Feature; Features::MAX],
    len: usize,
}

impl Features {
    /// The most a wave can have.
    pub const MAX: usize = 4;

    /// An empty list.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            list: [Feature {
                at: 0.0,
                jump: 0.0,
                bend: 0.0,
            }; Self::MAX],
            len: 0,
        }
    }

    /// The list with `feature` added. Past [`Features::MAX`] it is left out,
    /// and a debug build stops.
    #[inline]
    #[must_use]
    pub const fn with(mut self, feature: Feature) -> Self {
        debug_assert!(self.len < Self::MAX, "too many features");
        if self.len < Self::MAX {
            self.list[self.len] = feature;
            self.len += 1;
        }
        self
    }

    /// The features, in the order added.
    #[inline]
    #[must_use]
    pub fn as_slice(&self) -> &[Feature] {
        &self.list[..self.len]
    }
}

impl Wave for Shape {
    #[inline]
    fn value(&self, t: f64) -> f64 {
        match *self {
            Self::Sine => (TAU * t).sin(),
            Self::Saw => 2.0 * t - 1.0,
            Self::Triangle => 4.0 * (wrap(t - 0.25) - 0.5).abs() - 1.0,
            Self::Pulse { width } => {
                if t < f64::from(width) {
                    1.0
                } else {
                    -1.0
                }
            }
        }
    }

    #[inline]
    fn slope(&self, t: f64) -> f64 {
        match *self {
            Self::Sine => TAU * (TAU * t).cos(),
            Self::Saw => 2.0,
            Self::Triangle => {
                if (0.25..0.75).contains(&t) {
                    -4.0
                } else {
                    4.0
                }
            }
            Self::Pulse { .. } => 0.0,
        }
    }

    #[inline]
    fn features(&self) -> Features {
        let jump = |at, jump| Feature { at, jump, bend: 0.0 };
        let bend = |at, bend| Feature { at, jump: 0.0, bend };
        match *self {
            Self::Sine => Features::new(),
            Self::Saw => Features::new().with(jump(0.0, -2.0)),
            Self::Triangle => Features::new().with(bend(0.25, -8.0)).with(bend(0.75, 8.0)),
            Self::Pulse { width } => Features::new().with(jump(0.0, 2.0)).with(jump(f64::from(width), -2.0)),
        }
    }

    #[inline]
    fn limit(&self, y: f64) -> f64 {
        match self {
            // As `crate::oscillator::pulse` limits its sum.
            Self::Pulse { .. } => y.clamp(-1.0, 1.0),
            _ => y,
        }
    }
}

/// The correction for one edge, split between the sample before the edge and
/// the sample after it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Edge {
    /// What to add to the sample before the edge.
    pub before: f64,
    /// What to add to the sample after the edge.
    pub after: f64,
}

/// The correction for a jump of `jump` that fell `late` of a sample before
/// the sample after it, `late` from 0 up to but not including 1. Added to the
/// naive wave, it turns the jump into the two-sample polynomial step of
/// [`crate::oscillator::poly_blep`]: at `late` 0 the edge is on a sample, and
/// the sample before gets nothing.
#[inline]
#[must_use]
pub fn step_edge(jump: f64, late: f64) -> Edge {
    debug_assert!((0.0..1.0).contains(&late), "late {late}");
    let early = 1.0 - late;
    Edge {
        before: 0.5 * jump * late * late,
        after: -0.5 * jump * early * early,
    }
}

/// The correction for a change of slope of `bend` per sample, at an edge that
/// fell `late` of a sample before the sample after it. It is the integral of
/// [`step_edge`], as [`crate::oscillator::poly_blamp`] is of
/// [`crate::oscillator::poly_blep`], and it rounds the corner where a restart
/// cuts a sine or a triangle part way up a slope.
#[inline]
#[must_use]
pub fn ramp_edge(bend: f64, late: f64) -> Edge {
    debug_assert!((0.0..1.0).contains(&late), "late {late}");
    let early = 1.0 - late;
    Edge {
        before: bend * late * late * late / 6.0,
        after: bend * early * early * early / 6.0,
    }
}

/// How long before `now` the master wrapped, as a share of a sample, from 0
/// up to but not including 1. Call it on a frame where the master wrapped,
/// which loom-core's `WrapDetector` finds. A rising master wrapped when it
/// passed 1, so the time since is `now / step`; a falling one wrapped when it
/// passed 0, so the time since is `(1 - now) / step`. Both phases must lie
/// from 0 up to but not including 1.
#[inline]
#[must_use]
pub fn edge_fraction(previous: f32, now: f32) -> f32 {
    let step = shortest_step(now, previous);
    if step <= 0.0 {
        return 0.0;
    }
    let rising = now < previous;
    let since = if rising { now } else { 1.0 - now };
    (since / step).clamp(0.0, 1.0f32.next_down())
}

/// One sample of a [`Synced`] shape.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tick {
    /// The sample now, corrected for every edge up to now, and ready for the
    /// edges the next sample brings if no restart comes.
    pub value: f32,
    /// What to add to the sample before this one, already played. It is not
    /// 0 only on a sample with a restart: the part of the restart's
    /// correction that falls before the edge, less the corrections that
    /// sample made for jumps the restart cut off. A caller that plays its
    /// output one sample late adds it; one that does not drops it.
    pub before: f32,
}

/// A band-limited wave read from a phase that restarts at a master's wrap.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Synced {
    /// The phase of the last sample, from 0 up to but not including 1.
    phase: f64,
    /// Whether a sample has been made since the reset.
    started: bool,
}

impl Synced {
    /// A wave at phase 0.
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Back to phase 0, as new.
    #[inline]
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Goes on from a sample some other code read at `phase`, as if this had
    /// made it: a caller that switches to sync mid-note keeps its phase, and
    /// the first restart is band-limited.
    #[inline]
    pub fn resume(&mut self, phase: f64) {
        self.phase = wrap(phase);
        self.started = true;
    }

    /// The phase of the last sample.
    #[inline]
    #[must_use]
    pub fn phase(&self) -> f64 {
        self.phase
    }

    /// The next sample of `wave`, on a phase this keeps, moving `step` per
    /// sample, from `-MAX_STEP` to `MAX_STEP` of [`crate::phase`]. `edge` is
    /// `Some(late)` on a sample where the master wrapped, `late` from
    /// [`edge_fraction`]: the phase restarts at 0 at the edge and has moved
    /// `late * step` by now. The first sample after a reset is at phase 0.
    #[inline]
    pub fn tick<W: Wave>(&mut self, wave: &W, step: f64, edge: Option<f32>) -> Tick {
        let (now, edge) = match edge {
            _ if !self.started => (0.0, None),
            Some(late) => (wrap(f64::from(late) * step), Some(Restart { late, at: 0.0 })),
            None => (wrap(self.phase + step), None),
        };
        self.tick_at(wave, now, step, edge)
    }

    /// The next sample of `wave`, read at `now`, a phase the caller keeps:
    /// an oscillator's own phase with its phase modulation added, say.
    /// `step` is how far that phase moved since the last sample, signed. On
    /// a sample with a restart, `edge` says when it fell and where the phase
    /// landed; the phase moved on from there by `late * step` to `now`. The
    /// first sample after a reset reads `now` as if the phase had come to it
    /// by `step`, as the shape functions of [`crate::oscillator`] read it.
    #[inline]
    pub fn tick_at<W: Wave>(&mut self, wave: &W, now: f64, step: f64, edge: Option<Restart>) -> Tick {
        debug_assert!(step.abs() < 0.5, "step {step}");
        let features = wave.features();
        let features = features.as_slice();
        let now = wrap(now);
        let (mut value, mut before) = (0.0, 0.0);
        if !self.started {
            crossings(features, wrap(now - step), step, |y, feature| {
                value += correction(feature, step, 1.0 - y).after;
            });
        } else if let Some(Restart { late, at: restart }) = edge {
            let late = f64::from(late);
            let restart = wrap(restart);
            debug_assert!((0.0..1.0).contains(&late), "late {late}");
            let early = 1.0 - late;
            // The old path, up to the edge: its jumps happened, and the
            // last sample already made the part before each.
            crossings(features, self.phase, step * early, |y, feature| {
                value += correction(feature, step, 1.0 - y * early).after;
            });
            // The old path past the edge never happened, but the last sample
            // made the part before each of its jumps: take them back.
            let at_edge = wrap(self.phase + step * early);
            crossings(features, at_edge, step * late, |y, feature| {
                before -= correction(feature, step, late - y * late).before;
            });
            // The restart.
            let jump = restart_value(wave, features, restart, step) - wave.value(at_edge);
            let bend = (wave.slope(restart) - wave.slope(at_edge)) * step;
            let (step_fix, ramp_fix) = (step_edge(jump, late), ramp_edge(bend, late));
            before += step_fix.before + ramp_fix.before;
            value += step_fix.after + ramp_fix.after;
            // The new path, from the restart to now. The restart already took
            // the wave past a jump that sits where it lands.
            crossings(features, restart, step * late, |y, feature| {
                if feature.at != restart {
                    value += correction(feature, step, late * (1.0 - y)).after;
                }
            });
        } else {
            crossings(features, self.phase, step, |y, feature| {
                value += correction(feature, step, 1.0 - y).after;
            });
        }
        // The next sample's jumps, if no restart comes first.
        crossings(features, now, step, |y, feature| {
            value += correction(feature, step, 1.0 - y).before;
        });
        self.phase = now;
        self.started = true;
        Tick {
            value: (wave.value(now) + value) as f32,
            before: before as f32,
        }
    }
}

/// A restart on one sample of [`Synced::tick_at`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Restart {
    /// How long before the sample the master wrapped, from [`edge_fraction`].
    pub late: f32,
    /// The phase the wave restarted at: 0 for a plain oscillator, or the
    /// phase modulation at the edge for one that has some.
    pub at: f64,
}

/// Plays a [`Synced`] wave one sample late, so both sides of each edge are
/// corrected: each sample is held for one sample and gets the part of the
/// next sample's restart that falls before it ([`Tick::before`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OneLate {
    held: f32,
}

impl OneLate {
    /// Holding `held`, the sample to play next: the last sample a caller
    /// played on another path, so the switch to this one does not jump.
    #[inline]
    #[must_use]
    pub fn holding(held: f32) -> Self {
        Self { held }
    }

    /// The sample to play now: the held one with `tick`'s part before the
    /// edge added and kept in `wave`'s range. Holds `tick`'s own sample.
    #[inline]
    pub fn push<W: Wave>(&mut self, wave: &W, tick: Tick) -> f32 {
        let out = wave.limit(f64::from(self.held) + f64::from(tick.before)) as f32;
        self.held = tick.value;
        out
    }
}

/// The wave just after a restart at `at`, for a phase moving with `step`. A
/// phase running backward leaves `at` towards the end of the cycle, so a jump
/// that sits at `at` has not happened: it takes the value before the jump.
fn restart_value<W: Wave>(wave: &W, features: &[Feature], at: f64, step: f64) -> f64 {
    let value = wave.value(at);
    if step >= 0.0 {
        return value;
    }
    value
        - features
            .iter()
            .filter(|feature| feature.at == at)
            .map(|feature| feature.jump)
            .sum::<f64>()
}

/// `x - floor(x)`, from 0 up to but not including 1, in `f64`.
fn wrap(x: f64) -> f64 {
    let wrapped = x - x.floor();
    if wrapped >= 1.0 { 0.0 } else { wrapped }
}

/// The step and ramp corrections for meeting `feature` with the phase moving
/// `step` per sample, at an edge `late` before the sample after it. A phase
/// running backward meets a jump the other way round; a change of slope per
/// sample has the same sign either way.
fn correction(feature: Feature, step: f64, late: f64) -> Edge {
    let late = late.clamp(0.0, 1.0f64.next_down());
    let jump = if step < 0.0 { -feature.jump } else { feature.jump };
    let (a, b) = (step_edge(jump, late), ramp_edge(feature.bend * step.abs(), late));
    Edge {
        before: a.before + b.before,
        after: a.after + b.after,
    }
}

/// Calls `found` for each of `features` that a phase meets going from `from`
/// by `delta` (signed, less than a cycle), with the share of `delta` gone
/// when it meets it, from 0 to 1.
///
/// The wave at a jump takes the value after it, read forward, so a phase
/// moving forward meets a jump when it reaches it, and one moving backward
/// when it leaves it. A forward phase at `from` itself met that jump on the
/// way there; a backward one meets it now, at share 0. This is how the
/// shape functions of [`crate::oscillator`] read a phase that sits on a jump.
fn crossings(features: &[Feature], from: f64, delta: f64, mut found: impl FnMut(f64, Feature)) {
    if delta == 0.0 {
        return;
    }
    let size = delta.abs();
    for feature in features {
        let (distance, met) = if delta > 0.0 {
            let distance = wrap(feature.at - from);
            (distance, distance > 0.0 && distance <= size)
        } else {
            let distance = wrap(from - feature.at);
            (distance, distance < size)
        };
        if met {
            found(distance / size, *feature);
        }
    }
}

#[cfg(test)]
mod tests;
