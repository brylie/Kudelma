//! A viola: one bowed string on its body, and the arm that draws the bow.
//!
//! - **The string.** Two travelling waves run between the bow and each end (M.
//!   E. McIntyre, R. T. Schumacher, and J. Woodhouse, *JASA* 74(5), 1983; J. O.
//!   Smith, *ICMC*, 1986). The viola has four strings, and a note plays on the
//!   highest one that holds it.
//! - **The friction** between hair and string falls as they slide faster. The
//!   curve is K. Guettler's, "On the creation of the Helmholtz motion in bowed
//!   strings", *Acta Acustica* 88, 2002. The string also twists under the bow,
//!   which takes some of the push and calms the motion (L. Cremer, *Physik der
//!   Geige*, 1981).
//! - **The weight** of the bow is a share of the most the string can bear before
//!   it scratches (J. C. Schelleng, *JASA* 53(1), 1973). That limit goes with
//!   the bow's speed and its place, so the hand follows both by itself.
//! - **The start.** A bow that gathers speed too fast or too slowly for its
//!   weight gives a rough start. Guettler (2002) says how fast is clean, and the
//!   arm moves so.
//! - **The bow has a length.** Drawing it uses it up, and at its end it turns.
//!   How much is used is a phase, from 0 to 1.
//! - **The body** is `wood`, a tone filter after the string.

use super::ring::heard;
use super::string::{Loss, Make, reading_loss, weights};
use super::wood::Wood;
use super::{LOWEST_HZ, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::filter::flushed;
use std::f32::consts::{PI, TAU};

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "viola",
    name: "Viola",
    sketch: true,
    source: "Stick-slip friction between two travelling waves: M. E. McIntyre, R. T. Schumacher, and J. Woodhouse, JASA 74(5), 1983; friction and the start: K. Guettler, Acta Acustica 88, 2002; weight: J. C. Schelleng, JASA 53(1), 1973. The body is a tone filter after the string, as in US 5,157,218 (filed 1990, expired)",
    struck: false,
    pitches: &[130.81, 196.0, 261.63, 293.66, 440.0, 659.26, 880.0],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("speed", "Bow speed (0 is still)", "m/s", [-0.6, 0.6], 0.2),
        Control::new(
            "weight",
            "Bow weight, of the most the string bears",
            "%",
            [8.0, 150.0],
            40.0,
        )
        .ratio(),
        Control::new("place", "Distance from the bridge", "%", [4.0, 25.0], 10.0),
        Control::new("arm", "Place of the arm: moving it bows", "%", [-100.0, 100.0], 0.0),
        Control::choice("bow", "Bow", &["Endless", "Turns at its end"]),
        Control::new("body", "Body", "%", [0.0, 100.0], 80.0),
    ],
    make: |rate| Box::new(Viola::new(rate)),
};

/// The four open strings: pitch in hertz, and wave impedance in kg/s. The
/// impedances are the middle of what K. Guettler lists for viola strings, 2012.
const STRINGS: [(f32, f32); 4] = [(130.81, 0.55), (196.0, 0.37), (293.66, 0.25), (440.0, 0.24)];

/// Friction as a share of the bow's weight: while they stick, at high speed, and
/// the sliding speed, in m/s, at which half of the difference is gone (Guettler,
/// 2002).
const STICKING: f32 = 1.0;
const SLIDING: f32 = 0.5;
const HALVED_AT: f32 = 0.1;

/// How hard the string is to twist beside how hard it is to push aside. Between
/// 2 and 4 on real strings.
const TWIST: f32 = 3.0;

/// How much of a twist comes back from the ends of the string, and how soon, in
/// periods of the note. A twist runs several times as fast as the wave, and dies
/// much sooner. One filter stands for all its ways back.
const UNTWISTS: f32 = 0.95;
const TWIST_PERIODS: f32 = 0.1;

/// How long the bow is, in metres of hair that can be used.
const BOW: f32 = 0.65;

/// The fastest the arm can draw the bow, in m/s.
const FASTEST: f32 = 1.0;

/// How fast the weight comes on and goes off, as time constants in seconds.
const WEIGHT_ON: f32 = 0.004;
const WEIGHT_OFF: f32 = 0.03;

/// Where in the clean range the bow gathers speed: 1 is the least.
const START: f32 = 1.3;

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// The notes whose loudness is worked out ahead: semitones from [`LOWEST_HZ`].
const NOTES: usize = 84;

/// The level a usual note is brought to.
const LOUD: f32 = 0.125;

/// The speed of the wave's fall at the bridge for a usual note: the bow's speed
/// over its place.
const USUAL: f32 = 2.0;

/// Half of a string: the wave that runs from the bow to one end and back.
struct Half {
    line: Box<[f32]>,
    write: usize,
    delay: f32,
    /// What the delay moves by in each sample until the next look.
    step: f32,
    whole: usize,
    weights: [f32; 6],
}

impl Half {
    /// A still half that holds one period of the lowest note.
    fn new(rate: f32) -> Self {
        Self {
            line: vec![0.0; ((1.05 / LOWEST_HZ * rate) as usize + 8).next_power_of_two()].into(),
            write: 0,
            delay: 4.0,
            step: 0.0,
            whole: 4,
            weights: weights(0.0),
        }
    }

    /// Moves to `delay` samples, over the next look or at once.
    fn aim(&mut self, delay: f32, now: bool) {
        let delay = delay.clamp(3.0, self.line.len() as f32 - 4.0);
        if now {
            self.delay = delay;
            self.step = 0.0;
            self.point();
        } else {
            self.step = (delay - self.delay) / LOOK as f32;
            if self.step.abs() < 1e-7 {
                self.step = 0.0;
            }
        }
    }

    /// Works out the weights of the six samples around the delay.
    #[inline]
    fn point(&mut self) {
        self.whole = self.delay as usize;
        self.weights = weights(self.delay - self.whole as f32);
    }

    /// The wave that comes back in this sample.
    #[inline]
    fn read(&mut self) -> f32 {
        if self.step != 0.0 {
            self.delay += self.step;
            self.point();
        }
        let mask = self.line.len() - 1;
        let from = self.write.wrapping_sub(self.whole).wrapping_add(2);
        (0..6)
            .map(|i| self.weights[i] * self.line[from.wrapping_sub(i) & mask])
            .sum()
    }

    /// Sends a wave out.
    #[inline]
    fn write(&mut self, wave: f32) {
        self.line[self.write] = flushed(wave);
        self.write = (self.write + 1) & (self.line.len() - 1);
    }

    /// Adds to the wave that was sent last.
    #[inline]
    fn mend(&mut self, wave: f32) {
        let last = self.write.wrapping_sub(1) & (self.line.len() - 1);
        self.line[last] += wave;
    }
}

/// The arm: how fast the bow moves, how it is weighted, and how much of it is
/// used.
struct Arm {
    rate: f32,
    /// The bow's speed now, in m/s.
    speed: f32,
    /// How much of the weight is on the string, from 0 to 1.
    on: f32,
    /// How much of the bow is used, from 0 to 1.
    used: f32,
    /// Which way a drawn bow goes: 1 or -1.
    way: f32,
    /// Where the arm was, and how fast it moves, smoothed.
    last: Option<f32>,
    moved: f32,
    smooth: f32,
    landing: f32,
    lifting: f32,
}

impl Arm {
    /// An arm at rest, with the bow in the air at its start.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            speed: 0.0,
            on: 0.0,
            used: 0.0,
            way: 1.0,
            last: None,
            moved: 0.0,
            smooth: per_sample(0.004, rate),
            landing: per_sample(WEIGHT_ON, rate),
            lifting: per_sample(WEIGHT_OFF, rate),
        }
    }

    /// The bow's speed in the next sample, and the speed it is going to. `drawn`
    /// is the speed asked for while a note is held, `place` where the arm is,
    /// from -1 to 1, and `most` how fast the speed may change, in m/s².
    #[inline]
    fn tick(&mut self, drawn: f32, place: f32, gate: bool, turns: bool, most: f32) -> (f32, f32) {
        let moved = (place - self.last.unwrap_or(place)) * 0.5 * BOW * self.rate;
        self.last = Some(place);
        self.moved += self.smooth * (moved.clamp(-FASTEST, FASTEST) - self.moved);
        let mut drawn = if gate { drawn } else { 0.0 };
        if turns {
            drawn *= self.way;
            // The bow slows down in time to turn at its end.
            let needs = drawn * drawn / (2.0 * most) / BOW;
            if drawn > 0.0 && self.used + needs >= 1.0 || drawn < 0.0 && self.used - needs <= 0.0 {
                self.way = -self.way;
                drawn = -drawn;
            }
        }
        // An arm that moves goes as fast as it likes.
        let wanted = drawn + self.moved;
        let step = most.max(8.0 * self.moved.abs()) / self.rate;
        self.speed += (wanted - self.speed).clamp(-step, step);
        self.used += self.speed / (BOW * self.rate);
        self.used = if turns {
            self.used.clamp(0.0, 1.0)
        } else {
            self.used - self.used.floor()
        };
        let playing = gate || self.moved.abs() > 1e-3;
        let (to, share) = if playing {
            (1.0, self.landing)
        } else {
            (0.0, self.lifting)
        };
        self.on += share * (to - self.on);
        (self.speed, wanted)
    }
}

/// One string with its bow.
struct Viola {
    rate: f32,
    arm: Arm,
    nut: Half,
    bridge: Half,
    loss: Loss,
    keep: f32,
    lost: [f32; 2],
    /// The string's wave impedance.
    heavy: f32,
    /// The pitch now, and how fast it follows the note.
    hz: f32,
    glide: f32,
    /// What the strings are made for: the pitch and the place.
    made: [f32; 2],
    sticking: bool,
    /// How far the string was from letting go, and from being caught, in the
    /// last sample: above 0 is past it.
    near: [f32; 2],
    /// The twist that comes back to the bow from each side, and how fast it follows.
    twist: f32,
    untwist: f32,
    /// The most the speed may change now, in m/s².
    most: f32,
    /// The weight now, in newtons, and its smoothing.
    force: f32,
    even: Box<[f32; NOTES]>,
    level: f32,
    /// How fast the level rises.
    settle: f32,
    wood: Wood,
    wait: u32,
}

/// What a string loses at `hz`.
fn make(hz: f32) -> Make {
    Make {
        hz,
        ring: 1.5,
        middle_ring: 0.5,
        high_ring: 0.08,
        middle_hz: 900.0,
        high_hz: 4000.0,
        stiffness: 0.0,
    }
}

/// The most weight a string of impedance `heavy` bears at a bow's `speed` and
/// `place`, in newtons (Schelleng, with the curve's sliding speed).
fn most_weight(heavy: f32, speed: f32, place: f32) -> f32 {
    2.0 * heavy * (speed + place * HALVED_AT) / ((STICKING - SLIDING) * place)
}

/// The least a bow of weight `force` must gain speed for a clean start, in m/s²
/// (Guettler, 2002).
fn least_start(heavy: f32, hz: f32, force: f32, place: f32) -> f32 {
    let root = (2.0 * STICKING * STICKING - STICKING * SLIDING).sqrt();
    place * (1.0 - place) * force * (3.0 * STICKING - SLIDING - 2.0 * root) * hz / heavy
}

impl Viola {
    /// A still viola.
    fn new(rate: f32) -> Self {
        let (loss, keep) = make(220.0).losses(rate, &|_| 0.0);
        let wood = Wood::new(rate);
        let mut loud = [0.0; NOTES];
        for (k, loud) in loud.iter_mut().enumerate() {
            *loud = loudness(LOWEST_HZ * (k as f32 / 12.0).exp2());
        }
        let even = std::array::from_fn(|k| {
            let (below, above) = (loud[k.saturating_sub(1)], loud[(k + 1).min(NOTES - 1)]);
            LOUD / (0.25 * below + 0.5 * loud[k] + 0.25 * above)
        });
        Self {
            rate,
            arm: Arm::new(rate),
            nut: Half::new(rate),
            bridge: Half::new(rate),
            loss,
            keep,
            lost: [0.0; 2],
            heavy: STRINGS[0].1,
            hz: 0.0,
            glide: 1.0 - (-(LOOK as f32) / (0.005 * rate)).exp(),
            made: [0.0; 2],
            sticking: true,
            near: [0.0; 2],
            twist: 0.0,
            untwist: 0.0,
            most: 1.0,
            force: 0.0,
            even: Box::new(even),
            level: 0.0,
            settle: 1.0 - (-(LOOK as f32) / (0.03 * rate)).exp(),
            wood,
            wait: 0,
        }
    }

    /// Follows the note, the place, and the weight, once in a while.
    fn look(&mut self, hz: f32, speed: f32, weight: f32, place: f32, playing: bool) {
        let new = self.hz == 0.0;
        self.hz = if new { hz } else { self.hz + self.glide * (hz - self.hz) };
        if (self.hz / hz - 1.0).abs() < 1e-5 {
            self.hz = hz;
        }
        let hz = self.hz;
        let string = STRINGS.iter().rev().find(|string| string.0 <= hz * 1.001);
        self.heavy = string.unwrap_or(&STRINGS[0]).1;
        if self.made != [hz, place] {
            self.made = [hz, place];
            self.untwist = per_sample(TWIST_PERIODS / hz, self.rate);
            let period = self.rate / hz;
            let split = |loss: &Loss| {
                let late = loss.does(TAU * hz / self.rate).1;
                let near = (period * place - late).max(3.0);
                (near, period - late - near)
            };
            let (near, far) = split(&self.loss);
            let (near, far) = (weights(near.fract()), weights(far.fract()));
            (self.loss, self.keep) =
                make(hz).losses(self.rate, &|turn| reading_loss(&near, turn) + reading_loss(&far, turn));
            let (near, far) = split(&self.loss);
            self.bridge.aim(near, new);
            self.nut.aim(far, new);
        } else {
            (self.bridge.step, self.nut.step) = (0.0, 0.0);
        }
        let speed = speed.abs();
        self.force = weight * most_weight(self.heavy, speed, place);
        self.most = (START * least_start(self.heavy, hz, self.force, place)).max(0.5);
        if !playing {
            // A string that rings on after the bow keeps its level.
            return;
        }
        // Half of the loudness that a faster or nearer bow gives is evened out.
        let semitone = (12.0 * (hz / LOWEST_HZ).log2()).clamp(0.0, NOTES as f32 - 1.001);
        let below = semitone as usize;
        let way = semitone - below as f32;
        let even = self.even[below] + way * (self.even[below + 1] - self.even[below]);
        let fall = (speed / place / USUAL).max(0.2);
        // A string pressed past what it bears growls, and is louder for it.
        let level = even / (USUAL * (fall * weight.max(1.0)).sqrt());
        // It falls at once, so a sudden stroke is never too loud.
        let share = if new || level < self.level { 1.0 } else { self.settle };
        self.level += share * (level - self.level);
    }

    /// What a bow at speed `bow`, weighted with `force`, adds to the speed of the
    /// string, when the arriving waves alone would move it at `free`. And what
    /// it should have added in the sample before.
    ///
    /// The string lets go, or is caught, between two samples. So the step is
    /// spread over both of them by where it falls, as a band-limited step is (T.
    /// Stilson and J. Smith, *ICMC*, 1996). Without this, high notes were rough.
    #[inline]
    fn under_bow(&mut self, bow: f32, force: f32, free: f32) -> (f32, f32) {
        // Pushing the string moves it aside and twists it.
        let both = self.heavy * TWIST / (1.0 + TWIST);
        // The twist comes back from both sides.
        let skin = free + 2.0 * self.twist;
        let gap = (bow - skin).abs();
        let push = 0.5 * force / both;
        // The sliding speed `s` solves
        // s = gap - push (SLIDING + (STICKING - SLIDING) / (1 + s / HALVED_AT)).
        let rest = gap - push * SLIDING;
        let half = HALVED_AT - rest;
        let inside = half * half - 4.0 * HALVED_AT * (push * (STICKING - SLIDING) - rest);
        let slip = if inside >= 0.0 {
            0.5 * (inside.sqrt() - half)
        } else {
            -1.0
        };
        // Where both would hold, the string goes on as it was.
        let was = self.sticking;
        self.sticking = gap <= push * STICKING && (was || slip <= 0.0);
        let mut given = if self.sticking { gap } else { gap - slip.max(0.0) };
        let near = [gap - push * STICKING, if slip > 0.0 { -inside } else { inside.abs() }];
        let mut before = 0.0;
        if was != self.sticking {
            // How long ago it happened, as a part of a sample, and how high the
            // step is.
            let k = usize::from(!was);
            let ago = (near[k] / (near[k] - self.near[k])).clamp(0.0, 1.0);
            let ago = if ago.is_finite() { ago } else { 0.5 };
            let step = if was { -slip.max(0.0) } else { (-0.5 * half).max(0.0) };
            given -= 0.5 * (1.0 - ago) * (1.0 - ago) * step;
            before = 0.5 * ago * ago * step;
        }
        self.near = near;
        let shares = (bow - skin).signum() * both / self.heavy;
        let given = given * shares;
        let away = self.twist + given / TWIST;
        self.twist += self.untwist * (-UNTWISTS * away - self.twist);
        (given, before * shares)
    }
}

/// How loud a usual note at `hz` is, as the ear hears it: the partials of a saw
/// through the body.
fn loudness(hz: f32) -> f32 {
    let mut sum = 0.0;
    for n in 1..=60 {
        let at = hz * n as f32;
        if at > 14_000.0 {
            break;
        }
        // The corner of the wave is round, so high partials are weaker.
        let height = 2.0 / (n as f32 * PI) / (1.0 + (at / 4000.0).powi(2));
        sum += (height * super::wood::answer(at, share(ENTRY.controls[5].default)) * heard(at)).powi(2);
    }
    (0.5 * sum).sqrt().max(1e-3)
}

impl Instrument for Viola {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [speed, weight, place, arm, turns, body] = play.settings();
        let (place, turns) = (share(place), turns >= 0.5);
        if play.strike && turns && self.arm.on > 0.01 {
            // A new note is a new stroke, the other way.
            self.arm.way = -self.arm.way;
        }
        if self.wait == 0 {
            self.wait = LOOK;
            let playing = play.gate || self.arm.moved.abs() > 1e-3;
            let fastest = if play.gate { speed.abs() } else { 0.0 }.max(self.arm.moved.abs());
            let fastest = fastest.max(self.arm.speed.abs());
            self.look(play.hz.max(LOWEST_HZ * 1.1), fastest, share(weight), place, playing);
        }
        self.wait -= 1;
        let (bow, _) = self.arm.tick(speed, share(arm), play.gate, turns, self.most);
        let from_nut = -self.nut.read();
        let at_bridge = self.bridge.read();
        let from_bridge = -self.loss.tick(at_bridge * self.keep, &mut self.lost);
        let free = from_nut + from_bridge;
        let (adds, before) = self.under_bow(bow, self.force * self.arm.on, free);
        if before != 0.0 {
            self.nut.mend(before);
            self.bridge.mend(before);
        }
        self.nut.write(from_bridge + adds);
        self.bridge.write(from_nut + adds);
        self.wood.mixed(at_bridge * self.level, share(body))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + size_of::<[f32; NOTES]>() + size_of_val(&*self.nut.line) + size_of_val(&*self.bridge.line)
    }
}

#[cfg(test)]
mod tests;
