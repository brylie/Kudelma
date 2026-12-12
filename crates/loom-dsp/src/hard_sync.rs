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
//! slave.tick(Shape::Saw, own_step, None);
//! for _ in 0..1_000 {
//!     let now = master.tick(master_step);
//!     // A caller finds the wrap with loom-core's `WrapDetector`.
//!     let edge = ((now - previous).abs() > 0.5).then(|| edge_fraction(previous, now));
//!     let tick = slave.tick(Shape::Saw, own_step, edge);
//!     assert!(tick.value.abs() <= 2.0);
//!     previous = now;
//! }
//! ```

use crate::phase::shortest_step;
use std::f64::consts::TAU;

/// The shape a [`Synced`] plays.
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

/// A jump or a corner of a shape, as a phase moving forward meets it.
#[derive(Debug, Clone, Copy)]
struct Feature {
    /// Where in the cycle.
    at: f64,
    /// How far the wave jumps.
    jump: f64,
    /// How far the slope changes, per cycle.
    bend: f64,
}

impl Feature {
    const NONE: Self = Self {
        at: 0.0,
        jump: 0.0,
        bend: 0.0,
    };
}

impl Shape {
    /// The shape's jumps and corners, and how many of the two places are used.
    fn features(self) -> ([Feature; 2], usize) {
        match self {
            Self::Sine => ([Feature::NONE; 2], 0),
            Self::Saw => (
                [
                    Feature {
                        at: 0.0,
                        jump: -2.0,
                        bend: 0.0,
                    },
                    Feature::NONE,
                ],
                1,
            ),
            Self::Triangle => (
                [
                    Feature {
                        at: 0.25,
                        jump: 0.0,
                        bend: -8.0,
                    },
                    Feature {
                        at: 0.75,
                        jump: 0.0,
                        bend: 8.0,
                    },
                ],
                2,
            ),
            Self::Pulse { width } => (
                [
                    Feature {
                        at: 0.0,
                        jump: 2.0,
                        bend: 0.0,
                    },
                    Feature {
                        at: f64::from(width),
                        jump: -2.0,
                        bend: 0.0,
                    },
                ],
                2,
            ),
        }
    }

    /// The wave at `t`, from 0 up to but not including 1, with no band limit.
    fn naive(self, t: f64) -> f64 {
        match self {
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

    /// The wave just after a restart, for a phase moving with `step`. A
    /// phase running backward leaves 0 towards the end of the cycle, so it
    /// takes the value there.
    fn restart_value(self, step: f64) -> f64 {
        if step >= 0.0 {
            return self.naive(0.0);
        }
        match self {
            Self::Saw => 1.0,
            Self::Pulse { .. } => -1.0,
            Self::Sine | Self::Triangle => self.naive(0.0),
        }
    }

    /// The wave's slope at `t`, per cycle.
    fn slope(self, t: f64) -> f64 {
        match self {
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

/// A band-limited shape on its own phase, which restarts at a master's wrap.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Synced {
    /// The phase of the last sample, from 0 up to but not including 1.
    phase: f64,
    /// Whether a sample has been made since the reset.
    started: bool,
}

impl Synced {
    /// A shape at phase 0.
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

    /// The phase of the last sample.
    #[inline]
    #[must_use]
    pub fn phase(&self) -> f64 {
        self.phase
    }

    /// The next sample of `shape`, with the own phase moving `step` per
    /// sample, from `-MAX_STEP` to `MAX_STEP` of [`crate::phase`]. `edge` is
    /// `Some(late)` on a sample where the master wrapped, `late` from
    /// [`edge_fraction`]: the phase restarts at the edge and has moved
    /// `late * step` by now. The first sample after a reset is at phase 0 and
    /// takes no edge.
    #[inline]
    pub fn tick(&mut self, shape: Shape, step: f64, edge: Option<f32>) -> Tick {
        debug_assert!(step.abs() < 0.5, "step {step}");
        if let Shape::Pulse { width } = shape {
            debug_assert!(width > 0.0 && width < 1.0, "width {width}");
        }
        let (mut value, mut before) = (0.0, 0.0);
        let t = if !self.started {
            // As the shape functions read it, phase 0 has just wrapped, so a
            // jump at 0 is met at this sample.
            crossings(shape, wrap(-step), step, |y, feature| {
                value += correction(feature, step, 1.0 - y).after;
            });
            0.0
        } else if let Some(late) = edge {
            let late = f64::from(late);
            debug_assert!((0.0..1.0).contains(&late), "late {late}");
            let early = 1.0 - late;
            // The old path, up to the edge: its jumps happened, and the
            // last sample already made the part before each.
            crossings(shape, self.phase, step * early, |y, feature| {
                value += correction(feature, step, 1.0 - y * early).after;
            });
            // The old path past the edge never happened, but the last sample
            // made the part before each of its jumps: take them back.
            let at_edge = wrap(self.phase + step * early);
            crossings(shape, at_edge, step * late, |y, feature| {
                before -= correction(feature, step, late - y * late).before;
            });
            // The restart.
            let jump = shape.restart_value(step) - shape.naive(at_edge);
            let bend = (shape.slope(0.0) - shape.slope(at_edge)) * step;
            let (step_fix, ramp_fix) = (step_edge(jump, late), ramp_edge(bend, late));
            before += step_fix.before + ramp_fix.before;
            value += step_fix.after + ramp_fix.after;
            // The new path, from 0 to now. A backward phase left any jump at
            // 0 in the restart itself, whose value is taken past it.
            crossings_from_restart(shape, step * late, |y, feature| {
                value += correction(feature, step, late * (1.0 - y)).after;
            });
            wrap(step * late)
        } else {
            crossings(shape, self.phase, step, |y, feature| {
                value += correction(feature, step, 1.0 - y).after;
            });
            wrap(self.phase + step)
        };
        // The next sample's jumps, if no restart comes first.
        crossings(shape, t, step, |y, feature| {
            value += correction(feature, step, 1.0 - y).before;
        });
        self.phase = t;
        self.started = true;
        Tick {
            value: (shape.naive(t) + value) as f32,
            before: before as f32,
        }
    }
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

/// Calls `found` for each jump or corner of `shape` that a phase meets going
/// from `from` by `delta` (signed, less than a cycle), with the share of
/// `delta` gone when it meets it, from 0 to 1.
///
/// The wave at a jump takes the value after it, read forward, so a phase
/// moving forward meets a jump when it reaches it, and one moving backward
/// when it leaves it. A forward phase at `from` itself met that jump on the
/// way there; a backward one meets it now, at share 0. This is how the
/// shape functions of [`crate::oscillator`] read a phase that sits on a jump.
fn crossings(shape: Shape, from: f64, delta: f64, mut found: impl FnMut(f64, Feature)) {
    if delta == 0.0 {
        return;
    }
    let (features, count) = shape.features();
    let size = delta.abs();
    for feature in features.iter().take(count) {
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

/// As [`crossings`] from phase 0 just after a restart, which already took
/// the wave past any jump at 0 in either direction.
fn crossings_from_restart(shape: Shape, delta: f64, mut found: impl FnMut(f64, Feature)) {
    crossings(shape, 0.0, delta, |y, feature| {
        if feature.at != 0.0 {
            found(y, feature);
        }
    });
}

#[cfg(test)]
mod tests;
