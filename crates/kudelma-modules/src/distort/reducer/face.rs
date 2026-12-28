//! The Bit Reducer's face (module-faces.md, The Waveform face): the
//! first half of a sine, held and rounded, over the plain sine. It is drawn
//! coarser than it sounds, so the steps show, and its note says so.

use super::{REDUCER, Reducer};
use core::f32::consts::PI;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, Handle, PanelRead, WaveCycle, WaveformDraw};
use kudelma_dsp::random::Rng;
use kudelma_dsp::reduce::step_size;

/// The holds drawn across the half wave at the lowest and the highest rate.
const HOLDS: [f32; 2] = [2.0, 6.0];
/// Where on the plot the sine is at its top.
const TOP: f32 = 0.5;
/// The most bits drawn to scale. A step of more bits is drawn larger than
/// it is.
const TRUE_BITS: f32 = 2.0;
/// The bits drawn for the most the knob has. Past this a step is thinner
/// than the line.
const MOST_DRAWN: f32 = 5.0;
/// The furthest Jitter moves a hold's start, as a share of a hold: under a
/// half, so two starts never cross.
const JITTER_REACH: f32 = 0.45;
/// How long a softened step takes to settle with Smooth on, as a share of a
/// hold.
const SMOOTH_REACH: f32 = 0.2;
/// The seed of the drawn holds' uneven lengths. A picture only: the module's
/// own stream differs in each voice.
const DRAWN_SEED: u32 = 0x51DE_CA57;

/// The face: the stepped wave, the plain sine under it, and one handle on
/// the step up to the top, sideways for Rate and up for Bits.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Waveform,
    handles: &[Handle::both("rate", "bits")],
    reads: &[],
    mode: None,
    draws: FaceDraw::Waveform(WaveformDraw {
        wave: WaveCycle::Params(|params, _, t| stepped(params, t)),
        handle: corner,
        start: from_zero,
        range: [-0.15, 1.15],
        phase: None,
        out: None,
        notes: None,
        row: |_| true,
        words: Some(words),
        words_left: true,
        under: Some(plain),
        note: Some("The steps are drawn coarser than they sound at high Bits, so you can see them."),
        place: None,
        said: &["jitter", "mix"],
        copies: None,
        capture: None,
        stack: None,
    }),
};

/// The parameter `index` at `params`, or its default.
fn at(params: &[f32], index: usize) -> f32 {
    params.get(index).copied().unwrap_or(REDUCER.params[index].default)
}

/// How many bits the picture draws for `bits`: its own number up to 2, and
/// from there evenly over each doubling to 5 at the most, so the steps
/// shrink over the whole knob.
fn drawn_bits(bits: f32) -> f32 {
    if bits <= TRUE_BITS {
        return bits;
    }
    let most = REDUCER.params[Reducer::BITS].max;
    let place = (bits / TRUE_BITS).ln() / (most / TRUE_BITS).ln();
    TRUE_BITS + (MOST_DRAWN - TRUE_BITS) * place.min(1.0)
}

/// The settings as the picture draws them.
struct Drawn {
    /// A hold's length, as a share of the plot.
    hold: f32,
    /// The heights of one step at the whole numbers of drawn bits below and
    /// above the knob's.
    steps: [f32; 2],
    /// How far the knob is from the first of them to the second, from 0 to 1.
    turned: f32,
    /// How uneven the holds are, from 0 to 1.
    jitter: f32,
    /// Whether the steps are softened.
    smooth: bool,
}

impl Drawn {
    /// The picture's settings at `params`.
    fn new(params: &[f32]) -> Self {
        let spec = &REDUCER.params[Reducer::RATE];
        // The rate's place on its knob, which is logarithmic.
        let place = (at(params, Reducer::RATE) / spec.min).ln() / (spec.max / spec.min).ln();
        let holds = HOLDS[0] + (HOLDS[1] - HOLDS[0]) * place.clamp(0.0, 1.0);
        let bits = drawn_bits(at(params, Reducer::BITS));
        let whole = bits.floor();
        Self {
            hold: 1.0 / holds,
            steps: [step_size(whole), step_size(whole + 1.0)],
            turned: bits - whole,
            jitter: at(params, Reducer::JITTER).clamp(0.0, 1.0),
            smooth: at(params, Reducer::SMOOTH) >= 0.5,
        }
    }

    /// Where hold `index` starts. Hold 0 stands round the sine's top,
    /// whatever the jitter, so a higher rate moves its start right.
    fn start(&self, index: i32) -> f32 {
        let moved = if index == 0 {
            0.0
        } else {
            let draw = Rng::new(DRAWN_SEED.wrapping_add_signed(index.wrapping_mul(7_919))).draw();
            JITTER_REACH * self.jitter * (2.0 * draw - 1.0)
        };
        TOP - 0.5 * self.hold + self.hold * (index as f32 + moved)
    }

    /// The value between `below` and `above`, those at the two whole numbers
    /// of drawn bits, where the knob stands.
    fn between(&self, [below, above]: [f32; 2]) -> f32 {
        below + (above - below) * self.turned
    }

    /// The height of the last step up to the top.
    fn step(&self) -> f32 {
        self.between(self.steps)
    }

    /// The level hold `index` keeps: the sine at the middle of an even hold,
    /// so the steps stand over the wave, rounded to a whole number of steps,
    /// and never under 0. Where the drawn bits are not whole, it is on the way
    /// from its level at the number below to the one at the number above.
    /// *Why:* rounded afresh for every part of a bit, the levels jump up and
    /// down while Bits turns. One more bit halves the step, so each level then
    /// moves half a step at the most, in one direction.
    fn value(&self, index: i32) -> f32 {
        let sine = plain(&[], TOP + self.hold * index as f32);
        self.between(
            self.steps
                .map(|step| (1.0 - ((1.0 - sine) / step).round() * step).max(0.0)),
        )
    }

    /// The hold that runs at `t` across the cycle.
    fn hold_at(&self, t: f32) -> i32 {
        // Jitter moves a start by less than half a hold, so the hold is one
        // of the three round the even one.
        let even = ((t - self.start(0)) / self.hold).floor() as i32;
        (even - 1..=even + 1)
            .rev()
            .find(|&index| self.start(index) <= t)
            .unwrap_or(even - 1)
    }
}

/// The reduced sine at `t` across the face.
fn stepped(params: &[f32], t: f32) -> f32 {
    let drawn = Drawn::new(params);
    let index = drawn.hold_at(t);
    let value = drawn.value(index);
    if !drawn.smooth {
        return value;
    }
    let since = (t - drawn.start(index)) / (SMOOTH_REACH * drawn.hold);
    value + (drawn.value(index - 1) - value) * (-since).exp()
}

/// The sine that goes in, at `t` across the face: half a cycle.
fn plain(_: &[f32], t: f32) -> f32 {
    (PI * t).sin()
}

/// The handle: at the last step up to the top level, one step under it.
/// More bits make the step smaller, so the handle rises.
fn corner(params: &[f32], _handle: usize) -> [f32; 2] {
    let drawn = Drawn::new(params);
    let top = drawn.value(0);
    // The first hold of the top level, going back from the sine's top.
    let first = (-(HOLDS[1] as i32)..0)
        .rev()
        .take_while(|&index| drawn.value(index) >= top - 0.5 * drawn.step())
        .last()
        .unwrap_or(0);
    // At 1 bit, Jitter can move that start off the plot.
    [drawn.start(first).max(0.0), top - drawn.step()]
}

/// The picture starts where the sine does.
fn from_zero(_: &[f32]) -> f32 {
    0.0
}

/// The row under the picture, in the knobs' own words, in the order of the
/// handle's axes: "Rate 8.0 kHz  Bits 8".
fn words(read: &PanelRead<'_>) -> String {
    let bits = at(read.params, Reducer::BITS).round() as u32;
    let hz = at(read.params, Reducer::RATE).round();
    // As the Rate knob says it, "8.0 kHz", so one tile has one format.
    let rate = if hz >= 1_000.0 {
        format!("{:.1} kHz", hz / 1_000.0)
    } else {
        format!("{hz} Hz")
    };
    format!("Rate {rate}  Bits {bits}")
}

#[cfg(test)]
mod tests;
