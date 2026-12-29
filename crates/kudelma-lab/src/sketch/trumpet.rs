//! B flat trumpet. Valves add lengths of pipe, so their combined
//! tuning needs the third slide. Mute colours follow the measurements
//! of M. Bertsch (1995). The lip flow follows Fletcher (1999).

#[cfg(test)]
mod tests;

use super::air::Band;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::{Kept, lips::Lips, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white};

/// A player can add any of the three valve loops to a sounding key.
pub const ENTRY: Entry = Entry {
    id: "trumpet",
    name: "Trumpet",
    sketch: true,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Tube lengths, J. Wolfe, Brass acoustics. Mutes, M. Bertsch (1995)",
    struck: false,
    pitches: &[
        164.81,
        220.0,
        261.63,
        329.63,
        440.0,
        523.25,
        659.26,
        880.0,
        1046.5,
        1174.66,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("first", "First valve", "%", [0.0, 100.0], 0.0),
        Control::new("second", "Second valve", "%", [0.0, 100.0], 0.0),
        Control::new("third", "Third valve", "%", [0.0, 100.0], 0.0),
        Control::new("slide", "Third valve slide", "mm", [0.0, 35.0], 0.0),
        Control::choice("mute", "Mute", &["Open", "Straight", "Cup"]),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Trumpet::new(rate)),
};

/// A fully pressed valve adds its entire loop. Let the third slide
/// add twice the distance the finger moves, one length on each side.
/// The three fractions are 2^(n/12) - 1 for two, one and three
/// semitones. The open B flat trumpet has about 1480 mm of pipe.
#[inline]
fn length(first: f32, second: f32, third: f32, slide: f32) -> f32 {
    1.0 + 0.122462 * first + 0.059463 * second + (0.189207 + slide / 740.0) * third
}

/// The travelling piston partly covers both routes. A half valve
/// passes more air and less of the ringing note.
#[inline]
fn obstruction(position: f32) -> f32 {
    4.0 * position * (1.0 - position)
}

/// A held fingering keeps its pipe length and its air loss.
struct Valves {
    position: [f32; 4],
    covered: f32,
    ratio: f32,
}

impl Valves {
    /// All three valves are up. The slide does not affect the note.
    fn open() -> Self {
        Self {
            position: [0.0; 4],
            covered: 0.0,
            ratio: 1.0,
        }
    }

    /// The most obstructed piston sets the loss. Two added lengths
    /// of tube go in series, so add them before finding the pitch.
    #[inline]
    fn set(&mut self, position: [f32; 4]) {
        if self.position != position {
            self.position = position;
            let [first, second, third, slide] = position;
            let (a, b, c) = (share(first), share(second), share(third));
            self.covered = obstruction(a).max(obstruction(b)).max(obstruction(c));
            self.ratio = 1.0 / length(a, b, c, slide);
        }
    }
}

/// A mute can enter or leave the bell while a note sounds.
struct Mute {
    depth: f32,
    peak: Band,
    dip: Band,
}

impl Mute {
    /// Two regions of the spectrum where this mute acts.
    fn new(rate: f32, hz: f32) -> Self {
        Self {
            depth: 0.0,
            peak: Band::new(rate, hz, 1.2),
            dip: Band::new(rate, 2.0 * hz, 1.2),
        }
    }

    /// Keep a short fade across changes. Rest the filters when
    /// the player has taken the mute away.
    #[inline(always)]
    fn change(&mut self, in_use: bool, ease: f32) -> bool {
        if in_use {
            self.depth = (self.depth + ease).min(1.0);
        } else {
            self.depth = (self.depth - ease).max(0.0);
        }
        self.depth > 0.0
    }

    /// A straight mute favours 2 kHz. A cup has two dips instead.
    /// Both take out more sound on loud notes.
    #[inline(always)]
    fn response(&mut self, input: f32, straight: bool, loud: f32) -> f32 {
        let signal = if straight {
            (0.15 * input + 0.90 * self.peak.tick(input)) * (0.53 - 0.25 * loud)
        } else {
            (input - 0.64 * self.peak.tick(input)) * (0.65 - 0.30 * loud)
        };
        signal - 0.60 * self.dip.tick(signal)
    }
}

/// A trumpet player with three pistons, a bell and two mutes.
struct Trumpet {
    breath: Breath,
    lips: Lips,
    valves: Valves,
    bore: Band,
    gain: Kept,
    straight: Mute,
    cup: Mute,
    ease: f32,
    level: f32,
    rise: f32,
    wind: f32,
    seed: u32,
}

impl Trumpet {
    /// The open bell brings out the region around 1.3 kHz.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.012).with_motion(2.0, 0.8),
            valves: Valves::open(),
            lips: Lips::new(rate, 1620.0).with_fall(0.20),
            bore: Band::new(rate, 1340.0, 1.85),
            gain: Kept::new(),
            straight: Mute::new(rate, 2000.0),
            cup: Mute::new(rate, 2500.0),
            ease: 1.0 / (0.020 * rate),
            level: 0.0,
            rise: per_sample(0.025, rate),
            wind: (rate / 48000.0).sqrt(),
            seed: 56_093,
        }
    }
}

impl Instrument for Trumpet {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [
            breath,
            lip,
            first,
            second,
            third,
            slide,
            mute,
            technique,
            supply,
            phase,
            seed,
        ] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (56_093 ^ mix).max(1);
        }
        self.valves.set([first, second, third, slide]);
        let covered = self.valves.covered;
        self.breath
            .tick(play, share(breath), 1.05 + 0.42 * covered, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let lip = self.lips.slur(share(lip), (normal / 116.54).max(2.0), play.strike);
        let hz = normal * lip * (1.0 + (0.0012 + 0.021 * covered) * drift) * self.valves.ratio;
        let loud = ((pressure + 0.24 * play.velocity - 0.54) * 3.30).clamp(0.0, 1.0);
        let key = normal.clamp(155.0, 1200.0);
        let width = 818.0 + 0.74 * key + (1012.0 + 0.82 * key) * loud * (1.75 - 0.75 * loud);
        let pulse = self.lips.buzz(hz, pressure, width * (1.0 - 0.48 * covered), 0.0);
        let hiss = next_white(&mut self.seed) * (0.017 + 0.009 * loud + 0.090 * covered) * self.wind * pressure;
        let open = self.bore.tick((1.0 - 0.72 * covered) * pulse + hiss) / 1.85;
        let mut sound = open;
        if self.straight.change(mute == 1.0, self.ease) {
            sound += self.straight.depth * (self.straight.response(open, true, loud) - open);
        }
        if self.cup.change(mute == 2.0, self.ease) {
            sound += self.cup.depth * (self.cup.response(open, false, loud) - open);
        }
        let target = (pressure * 2.3).min(1.0) * self.breath.support(0.08);
        self.level = flushed(self.level + self.rise * (target - self.level));
        let gain = self.gain.of(key, |h| (430.0 / h).sqrt()) * (0.85 + 0.36 * loud) * (1.0 + 0.068 * drift);
        sound * gain * self.level
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
