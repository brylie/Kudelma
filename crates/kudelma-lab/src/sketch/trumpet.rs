//! B flat trumpet. Valves add lengths of pipe, so their combined
//! tuning needs the third slide. Mute colours follow the measurements
//! of M. Bertsch (1995). The lip flow follows Fletcher (1999).

#[cfg(test)]
mod tests;

use super::air::Band;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample, share,
};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::filter::flushed;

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
        } else if self.depth > 0.0 {
            self.depth = (self.depth - ease).max(0.0);
            if self.depth == 0.0 {
                self.peak.reset();
                self.dip.reset();
            }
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
    mouth: Embouchure<11>,
    reflections: lips::Return,
    stops: lips::Stops<3>,
    air: lips::Air,
    lips: Lips,
    valves: Valves,
    bore: Band,
    flare: Band,
    throat: Band,
    straight: Mute,
    cup: Mute,
    ease: f32,
    level: f32,
    rise: f32,
}

impl Trumpet {
    /// The open bell has a broad peak with a narrower centre
    /// near 1.3 kHz. Its higher edge lies near 2.6 kHz.
    fn new(rate: f32) -> Self {
        Self {
            stops: lips::Stops::new(rate, 0.009),
            reflections: lips::Return::new(rate, 116.54, 1980.0),
            air: lips::Air::new(rate, 0.000059, 56_093),
            mouth: Embouchure::new(rate, 314_159, [1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
            breath: Breath::with_release(rate, 0.012).with_motion(2.0, 0.8),
            valves: Valves::open(),
            lips: Lips::new(rate, 1620.0).with_fall(0.20),
            bore: Band::new(rate, 1340.0, 1.85),
            flare: Band::new(rate, 2560.0, 2.45),
            throat: Band::new(rate, 1305.0, 3.8),
            straight: Mute::new(rate, 2000.0),
            cup: Mute::new(rate, 2500.0),
            ease: 1.0 / (0.020 * rate),
            level: 0.0,
            rise: per_sample(0.025, rate),
        }
    }

    /// Set the pulse width, the pressure behind it and the amount
    /// that can escape as air between the lips.
    #[inline]
    fn blow(&mut self, velocity: f32, positions: [f32; 3], drift: f32) -> [f32; 11] {
        let age = self.breath.age();
        let normal = self.breath.hz;
        let pressure = self.breath.pressure;
        let covered = self.valves.covered;
        self.mouth.tick(|focus, tension, opening, grain| {
            let contact = self.stops.contact(positions);
            let start = settling(age, 0.048, 0.262);
            let lock = (1.0 - age / 0.14).max(0.0);
            let spent = 1.0 - self.breath.support(1.0);
            let quiet = ((0.60 - velocity) / 0.35).clamp(0.0, 1.0);
            // At each strength the player settles into a different
            // balance. On a quiet key the upper edge can grow well
            // into the note, even as the pressure drops.
            let medium = (1.0 - ((velocity - 0.64) / 0.36).abs()).max(0.0);
            let lean = 0.051 * focus + 0.067 * (spent - 0.45) + (0.151 * quiet - 0.042 * medium) * (spent - 0.213);
            let height = ((normal - 355.0) / 475.0).clamp(0.0, 1.0);
            let change = lean + (1.0 - 0.20 * height) * (0.040 * opening + 0.021 * grain + 0.010 * tension);
            // On a high key or into a straight mute a soft attack
            // still needs enough upper harmonics to speak promptly.
            let muted = quiet * self.straight.depth;
            let round = (0.019 + 0.371 * velocity - 0.115 * quiet * height - 0.123 * muted * (1.0 - height)) * start
                + 0.038 * settling(age, 0.11, 0.62);
            let attack = 1.0 - 0.254 * start + 0.141 * lock - 0.048 * settling(age, 0.10, 0.58);
            let loud = ((pressure + 0.24 * velocity - 0.54) * 3.30).clamp(0.0, 1.0);
            let key = normal.clamp(155.0, 1200.0);
            let gentle = quiet * (1.0 - 0.84 * loud);
            let middle = (1.0 - ((key - 595.0) / 250.0).abs()).max(0.0);
            let top = ((key - 802.0) * 0.0048).clamp(0.0, 1.0);
            let change = change + gentle * (0.020 * opening + 0.005 * focus + 0.005 * tension + 0.022 * drift);
            let attack = attack * (1.0 - (0.073 - 0.137 * quiet - 0.095 * muted) * settling(age, 0.075, 0.209));

            // A higher width in Hz gives a narrower pulse in time.
            let width = 818.0 + 0.74 * key + (1012.0 + 0.82 * key) * loud * (1.75 - 0.75 * loud);
            let width = width * (1.0 + 0.068 * loud * loud + 0.199 * height * loud);
            let width = width * (1.0 + gentle * (0.008 - 0.149 * middle + 0.229 * top));
            let gain = (430.0 / key).sqrt() * (0.8 + 0.416 * loud + 0.228 * height) * (1.0 + 0.038 * drift);

            // As the middle resonance comes forward, ease back
            // the driving pressure to keep the level steady.
            let throat = 0.014 * focus - 0.020 * drift - 0.052 * (spent - 0.24);
            let flow = 1.0 + 0.78 * lean + 0.038 * opening + 0.018 * grain + 0.009 * tension - 1.9 * throat;
            let edge =
                (0.039 + 0.084 * loud * loud + 0.033 * grain + 0.022 * focus + 0.081 * drift) * (1.0 - 0.78 * start);
            [
                (1.0 + centred(0.0025 * drift + 0.00071 * tension + 0.00085 * opening) + 0.021 * covered * drift
                    - 0.022 * lock * lock)
                    * self.valves.ratio,
                width * (1.0 + change - round) * (1.0 - 0.48 * covered),
                gain * attack * flow * (1.0 - 0.141 * gentle),
                0.092 + (0.028 * opening + 0.016 * grain + 0.044 * focus - 0.081 * drift) * (1.0 + 0.44 * gentle),
                (0.015 + 0.0045 * loud + 0.090 * covered + (0.078 - 0.014 * gentle) * lock + 0.085 * contact)
                    * pressure,
                edge,
                loud,
                (pressure * 2.3).min(1.0) * self.breath.support(0.08),
                // A small change at the lips moves the effective
                // end of the reflected wave against the locked note.
                (1.0 + 0.0024 * focus - 0.0017 * opening
                    + 0.00075 * tension
                    + 0.0058 * drift
                    + 0.0095 * (spent - 0.25))
                    / self.valves.ratio,
                gentle * 0.133 + throat,
                -0.035 * gentle * ((468.0 - normal) * 0.0045).clamp(0.0, 1.0),
            ]
        })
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
        let mix = self.breath.stream(play, seed);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        self.valves.set([first, second, third, slide]);
        let covered = self.valves.covered;
        self.breath
            .tick(play, share(breath), 1.05 + 0.42 * covered, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let lip = self.lips.slur(share(lip), (normal / 116.54).max(2.0), play.strike);
        let [
            pitch,
            width,
            gain,
            reflect,
            hiss,
            rim,
            loud,
            target,
            reach,
            throat,
            foundation,
        ] = self.blow(play.velocity, [first, second, third], drift);
        let hz = normal * pitch * lip;

        let pulse = self.lips.buzz(hz, pressure, width, foundation);
        let pulse = self.reflections.ring(pulse, reach, reflect);
        let open = self
            .bore
            .with_edge((1.0 - 0.72 * covered) * pulse + self.air.tick() * hiss, rim)
            / 1.85;
        let mut sound = open;
        if self.straight.change(mute == 1.0, self.ease) {
            sound += self.straight.depth * (self.straight.response(open, true, loud) - open);
        }
        if self.cup.change(mute == 2.0, self.ease) {
            sound += self.cup.depth * (self.cup.response(open, false, loud) - open);
        }
        // A mute replaces the open flare as it enters the bell.
        let free = 1.0 - self.straight.depth - self.cup.depth;
        if free > 0.0 {
            // A soft pulse catches the narrow centre of the first
            // resonance. The second keeps the edge of a forceful one.
            sound += free * throat * self.throat.tick(open);
            sound += free * (0.009 + 0.060 * loud + 0.165 * rim) * self.flare.tick(open);
        } else {
            self.flare.reset();
            self.throat.reset();
        }
        self.level = flushed(self.level + self.rise * (target - self.level));
        sound * gain * self.level
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.reflections.bytes()
    }
}
