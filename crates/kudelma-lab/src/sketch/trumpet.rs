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

/// As the lips seal, the first pulse and the rush of air settle
/// at different speeds. A straight mute needs some of the edge
/// sooner on a soft attack or it can miss the first resonance.
struct Attack {
    start: f32,
    lock: f32,
    round: f32,
    level: f32,
    puff: f32,
}

impl Attack {
    /// Give the first rush of air more weight on a soft note.
    /// The pitch settles before the bell has its full brightness.
    fn new(age: f32, velocity: f32, height: f32, mute: f32, quiet: f32, medium: f32, gentle: f32) -> Self {
        let start = settling(age, 0.048, 0.262);
        let lock = (1.0 - age / 0.14).max(0.0);
        let muted = quiet * mute;
        let round = (0.025 + 0.354 * velocity + 0.026 * medium
            - quiet * (0.157 + 0.021 * height)
            - 0.041 * muted * (1.0 - height))
            * start
            + 0.038 * settling(age, 0.11, 0.62);
        let attack = 1.0 - 0.254 * start + 0.141 * lock - 0.048 * settling(age, 0.10, 0.58);
        let level = attack * (1.0 - (0.067 - 0.176 * quiet - 0.024 * muted) * settling(age, 0.075, 0.209));
        let puff = (0.110 + 0.019 * gentle) * settling(age, 0.017, 0.053);
        Self {
            start,
            lock,
            round,
            level,
            puff,
        }
    }
}

/// Width in Hz. A higher value gives a narrower pulse in time.
/// On a soft high note the short pulse can still excite the bell.
fn pulse_width(key: f32, height: f32, loud: f32, gentle: f32) -> f32 {
    let middle = (1.0 - ((key - 595.0) / 250.0).abs()).max(0.0);
    let top = ((key - 802.0) * 0.0048).clamp(0.0, 1.0);
    let width = 818.0 + 0.74 * key + (1012.0 + 0.82 * key) * loud * (1.75 - 0.75 * loud);
    let width = width * (1.0 + 0.068 * loud * loud + 0.237 * height * loud);
    width * (1.0 + gentle * (0.008 - 0.149 * middle + 0.229 * top))
}

/// A trumpet player with three pistons, a bell and two mutes.
struct Trumpet {
    breath: Breath,
    mouth: Embouchure<11>,
    reflections: lips::Return,
    stops: lips::Stops<3>,
    air: lips::Air,
    jet: Band,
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
            air: lips::Air::new(rate, 0.000023, 56_093),
            jet: Band::new(rate, 2800.0, 1.09),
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
            let spent = 1.0 - self.breath.support(1.0);
            let quiet = ((0.60 - velocity) / 0.35).clamp(0.0, 1.0);
            let medium = (1.0 - ((velocity - 0.64) / 0.36).abs()).max(0.0);
            // The upper edge can grow well into a soft note, even
            // as the pressure drops.
            let lean = 0.051 * focus + 0.067 * (spent - 0.45) + (0.151 * quiet - 0.042 * medium) * (spent - 0.213);
            let height = ((normal - 355.0) / 475.0).clamp(0.0, 1.0);
            let length = ((355.0 - normal) * 0.011).clamp(0.0, 1.0);
            let change =
                lean + (0.85 - 0.43 * height + 0.47 * length) * (0.037 * opening + 0.018 * grain + 0.009 * tension);
            let loud = ((pressure + 0.24 * velocity - 0.54) * 3.30).clamp(0.0, 1.0);
            let key = normal.clamp(155.0, 1200.0);
            let gentle = quiet * (1.0 - 0.84 * loud);
            let change = change
                + gentle * (0.023 * opening + 0.011 * focus + 0.008 * tension + 0.035 * drift + 0.043 * height * grain);
            let attack = Attack::new(age, velocity, height, self.straight.depth, quiet, medium, gentle);

            let width = pulse_width(key, height, loud, gentle);
            let gain = (430.0 / key).sqrt() * (0.8 + 0.416 * loud + 0.228 * height) * (1.0 + 0.024 * drift);

            // As the middle resonance comes forward, ease back
            // the driving pressure to keep the level steady.
            let throat = 0.014 * focus - 0.020 * drift - 0.052 * (spent - 0.24);
            let flow = 1.0
                + 0.78 * lean
                + (0.026 - 0.009 * height + quiet * (0.032 * height - 0.005)) * opening
                + (0.022 - 0.009 * height + 0.008 * quiet) * grain
                + (0.008 - 0.006 * quiet - 0.010 * height * loud) * tension
                - 1.9 * throat;
            let edge = (0.039
                + 0.084 * loud * loud
                + (0.020 + 0.009 * length - 0.004 * height) * grain
                + 0.019 * focus
                + 0.058 * drift)
                * (1.0 - 0.78 * attack.start);
            // A wider opening brightens a swell and usually eases
            // the pitch down a little. Tension can change separately.
            [
                (1.0 + centred(
                    -0.00132 * drift
                        - (0.00068 + 0.00016 * quiet - 0.00025 * height) * tension
                        - (0.00148 - (0.00102 + 0.00118 * loud) * height) * opening
                        - (0.00026 - 0.00017 * height) * grain
                        - 0.00082 * focus,
                ) + 0.021 * covered * drift
                    - 0.022 * attack.lock * attack.lock)
                    * self.valves.ratio,
                width * (1.0 + change - attack.round) * (1.0 - 0.48 * covered),
                gain * attack.level * flow * (1.0 - 0.141 * gentle),
                0.092 + (0.035 * opening + 0.023 * grain + 0.045 * focus - 0.081 * drift) * (1.0 + 0.44 * gentle),
                (0.011
                    + 0.007 * loud
                    + 0.004 * quiet
                    + 0.090 * covered
                    + 0.036 * attack.lock
                    + attack.puff
                    + 0.092 * contact)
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
        // Most of the air passes through a resonance near 2.8 kHz.
        // Leave a trace of the direct path for the steady hiss.
        let breath = self.air.tick();
        let rush = self.jet.below(breath) * hiss - 0.0017 * pressure * breath;
        let open = self.bore.with_edge((1.0 - 0.72 * covered) * pulse + rush, rim) / 1.85;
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
