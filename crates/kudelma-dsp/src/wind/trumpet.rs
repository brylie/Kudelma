//! B flat trumpet. Valves add lengths of pipe, so their combined
//! tuning needs the third slide. Mute colours follow the measurements
//! of M. Bertsch (1995). The lip flow follows Fletcher (1999).
//! The attack and changes of colour follow the measurements in
//! docs/research/2026-12-29-trumpet-pressure.md.

mod player;

#[cfg(test)]
mod tests;

use super::Play;
use super::air::{Band, MovingBand};
use super::breath::Breath;
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample,
};
use player::{Response, Touch};

/// The trumpet bell can be open or fitted with one of two mutes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mute {
    /// Free radiation from the bell.
    #[default]
    Open,
    /// Favour a band around 2 kHz.
    Straight,
    /// Reduce the sound around 2.5 kHz and 5 kHz.
    Cup,
}

impl Mute {
    /// The order on the instrument panel.
    pub const ALL: [Self; 3] = [Self::Open, Self::Straight, Self::Cup];
}

/// Controls of the B flat trumpet. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.
    pub pressure: f32,
    /// Lip slur, -1 to 1.
    pub lip_slur: f32,
    /// First valve travel, 0 to 1. Fully down lowers the open note a tone.
    pub first: f32,
    /// Second valve travel, 0 to 1. Its loop lowers the open note a semitone.
    pub second: f32,
    /// Third valve travel, 0 to 1. Its loop lowers the open note three semitones.
    pub third: f32,
    /// Travel of the third valve slide in millimetres, 0 to 35.
    pub slide: f32,
    /// Colour of the bell. A change takes 20 ms while the note sounds.
    pub mute: Mute,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: DEFAULT_PRESSURE,
            lip_slur: 0.0,
            first: 0.0,
            second: 0.0,
            third: 0.0,
            slide: 0.0,
            mute: Mute::Open,
        }
    }
}

impl Settings {
    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.0).contains(&self.pressure));
        debug_assert!((-1.0..=1.0).contains(&self.lip_slur));
        debug_assert!((0.0..=1.0).contains(&self.first));
        debug_assert!((0.0..=1.0).contains(&self.second));
        debug_assert!((0.0..=1.0).contains(&self.third));
        debug_assert!((0.0..=35.0).contains(&self.slide));
    }
}

/// Reference pressure as a fraction for a player at a given velocity.
const DEFAULT_PRESSURE: f32 = 0.6;

/// Main peak of the bell and mouthpiece at rest, in Hz.
const PEAK: f32 = 1320.0;

/// Width of the main resonance in units of its centre frequency.
const DAMPING: f32 = 1.0 / 1.85;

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
#[derive(Debug, Clone, Copy)]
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
            let [a, b, c, slide] = position;
            self.covered = obstruction(a).max(obstruction(b)).max(obstruction(c));
            self.ratio = 1.0 / length(a, b, c, slide);
        }
    }
}

/// A mute can enter or leave the bell while a note sounds.
#[derive(Debug, Clone, Copy)]
struct Colour {
    depth: f32,
    peak: Band,
    dip: Band,
}

impl Colour {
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
#[derive(Debug, Clone, Copy)]
struct Player {
    response: Response,
    breath: Breath,
    mouth: Embouchure<12>,
    stops: lips::Stops<3>,
    air: lips::Air,
    jet: Band,
    lips: Lips,
    valves: Valves,
    wave: lips::Wavefront,
    bore: MovingBand,
    flare: Band,
    throat: Band,
    straight: Colour,
    cup: Colour,
    ease: f32,
}

impl Player {
    /// The open bell has a broad peak with a narrower centre
    /// near 1.3 kHz. The upper resonance lies near 3.75 kHz.
    fn new(rate: f32) -> Self {
        let bore = MovingBand::new(rate, PEAK);
        let warp = bore.warp(0.0);
        // Keep the open tube at its full length. Start with no
        // pressure, even at rates where the filter gain is large.
        let rest = [1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, warp, 0.0];
        Self {
            stops: lips::Stops::new(rate, 0.009),
            air: lips::Air::new(rate, 0.000023, 56_093),
            jet: Band::new(rate, 2620.0, 1.33),
            mouth: Embouchure::new(rate, 314_159, rest),
            response: Response::new(rate),
            breath: Breath::with_release(rate, 0.012).with_motion(2.0, 0.8),
            valves: Valves::open(),
            lips: Lips::new(rate, 1620.0).with_fall(0.20),
            wave: lips::Wavefront::new(rate, 29e-6),
            bore,
            flare: Band::new(rate, 3750.0, 1.65),
            throat: Band::new(rate, 1305.0, 3.8),
            straight: Colour::new(rate, 2000.0),
            cup: Colour::new(rate, 2500.0),
            ease: 1.0 / (0.020 * rate),
        }
    }

    /// Set the pulse width, the pressure behind it and the amount
    /// that can escape as air between the lips.
    #[inline]
    fn blow(&mut self, velocity: f32, positions: [f32; 3], drift: f32) -> [f32; 12] {
        let age = self.breath.age();
        let normal = self.breath.hz;
        let pressure = self.breath.pressure;
        let covered = self.valves.covered;
        self.mouth.tick(|focus, tension, opening, grain| {
            let contact = self.stops.contact(positions);
            let spent = 1.0 - self.breath.support(1.0);
            let touch = Touch::new(normal, velocity);
            let Touch {
                quiet, medium, height, ..
            } = touch;

            let low = ((355.0 - normal) * 0.011).clamp(0.0, 1.0);
            // On the higher notes the player keeps the end of the
            // air column and the mouthpiece peak steadier.
            let travel = 1.0 - 0.5 * height * (1.0 - 0.5 * quiet);

            // A movement of the opening changes both the driving
            // pressure above threshold and the shape of the pulse.
            let body = (0.50 - 0.15 * height + 0.21 * (1.0 + medium) * low) * (1.0 + quiet);
            let push = body * (0.017 * (focus + opening) + 0.010 * grain);
            let pressure = pressure + 0.55 * push * (pressure - Lips::THRESHOLD).max(0.0);
            let response = self.response.follow(
                &touch,
                pressure,
                self.lips.energy(),
                self.breath.support(0.08),
                self.straight.depth,
            );
            let loud = player::intensity(pressure, velocity);
            let gentle = quiet * (1.0 - 0.84 * loud);
            // A soft low note has a short slit as the lips meet.
            // Vary the flow there, leaving more of the period alone.
            let closing = 0.45 * gentle * (1.0 - height) * (1.0 + 0.10 * tension - 0.15 * grain);
            let key = normal.clamp(155.0, 1200.0);
            let width = touch.width(key, loud, gentle);

            let gain = touch.gain(key, loud, drift, pressure);

            // A softer lip gives further under a small push. Ease
            // the flow as the narrow throat resonance comes forward.
            let change = (0.035 + 0.02 * quiet - 0.013 * medium) * (spent - 0.22)
                + (0.75 + gentle) * push
                + gentle * (0.008 * opening + 0.016 * grain)
                + (0.023 - 0.014 * gentle) * focus;
            let throat = (0.007 * (focus - drift) + 0.004 * tension + 0.003 * grain) * travel
                - (0.020 - quiet * 0.017) * (spent - 0.24);
            // In the upper register the player can tighten the lip
            // and reduce the flow as the overtones come forward.
            let firm = touch.firmness();
            let flow =
                1.0 - 0.006 * firm * tension + (0.006 * height - 0.015 * firm) * focus + 0.56 * change + 1.15 * push
                    - (1.90 - 1.55 * quiet) * throat
                    + (0.115 * medium - 0.02) * spent;

            // The broad peak moves past the narrower throat. The
            // reflected wave has its own travel time and loss.
            // A short puff moves the peak before the player can
            // correct it. On a low, well supported note more of
            // that movement reaches the outgoing wave. Less of it
            // returns from the bell. A half valve obstructs both.
            let free = (1.0 - height) * (1.0 - quiet) * (1.0 - covered);
            let quick = body * free * (0.017 * opening + 0.010 * grain);
            let back = (0.014 * opening + 0.029 * grain) * (1.0 - 0.55 * free);
            let reflect = 0.092 + (back + 0.017 * focus - 0.030 * drift) * (travel + 0.44 * gentle);
            let projection = response.shift
                + (0.0016 * tension + 0.010 * focus - 0.004 * drift) * travel
                + 0.006 * (spent - 0.22)
                + 0.057 * height * (1.0 - quiet)
                + 0.010 * quiet
                + 0.35 * quick
                - (0.45 - 0.62 * quiet) * height * push
                + gentle * (1.0 - height) * (0.033 + 1.1 * push + 0.009 * tension);
            let warp = self.bore.warp(projection);
            let edge = (0.024
                + 0.064 * loud * loud
                + 0.008 * grain
                + (0.010 - 0.007 * firm) * tension
                + (2.1 - 0.7 * gentle) * push
                + 1.05 * medium * quick)
                * (1.0 - 0.78 * response.start);

            // Only the pitch lock and the tongue's puff follow the key.
            let lock = (1.0 - age / 0.14).max(0.0);
            let puff = (0.086 + 0.058 * medium + 0.12 * gentle) * settling(age, 0.021, 0.067);
            // A wider opening brightens a swell and usually eases
            // the pitch down a little. Tension can change separately.
            [
                (1.0 + centred(
                    (0.00114 - 0.00038 * quiet) * drift
                        - (0.00076 + 0.00012 * quiet - 0.00025 * height) * tension
                        - (0.00117 - (0.00078 + 0.00113 * loud) * height) * opening
                        - (0.00026 - 0.00017 * height) * grain
                        - 0.0013 * focus,
                ) + 0.021 * covered * drift
                    - 0.022 * lock * lock)
                    * self.valves.ratio,
                width
                    * (1.0 + change * (1.0 - 0.95 * quiet * (1.0 - height)) - response.round)
                    * (1.0 - 0.48 * covered),
                gain * response.level * flow * (1.0 - 0.141 * gentle),
                reflect,
                (0.0095 + 0.010 * loud + 0.006 * quiet + 0.090 * covered + 0.036 * lock + puff + 0.092 * contact)
                    * pressure,
                edge,
                loud,
                // A small change at the lips moves the effective
                // end of the reflected wave against the locked note.
                (1.0 + (0.0024 * focus - 0.0017 * opening + 0.00085 * tension + 0.0032 * drift) * travel
                    + 0.0031 * (spent - 0.25))
                    / self.valves.ratio,
                gentle * 0.133 + throat,
                closing,
                warp,
                lips::drive(pressure),
            ]
        })
    }

    /// Form one pulse and return its reflection to the lips.
    #[inline]
    fn tick(&mut self, settings: &Settings, play: &Play, reflections: &mut lips::Return) -> f32 {
        settings.check();
        let position = self.lips.position();
        let Settings {
            pressure: breath,
            lip_slur: lip,
            first,
            second,
            third,
            slide,
            mute,
        } = *settings;
        let mix = self.breath.stream(play);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        self.valves.set([first, second, third, slide]);
        let covered = self.valves.covered;
        self.breath.tick(play, breath, 1.05 + 0.42 * covered);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let lip = self.lips.slur(lip, (normal / 116.54).max(2.0), play.strike);
        let [
            pitch,
            width,
            gain,
            reflect,
            hiss,
            rim,
            loud,
            reach,
            throat,
            closing,
            warp,
            effort,
        ] = self.blow(play.velocity, [first, second, third], drift);
        let hz = normal * pitch * lip;

        let (strength, missing) = self.lips.pulse(position, hz, effort, width);
        // The extra constriction reinforces the first harmonic too.
        // Leave a little more room for the rest of the pulse.
        let pulse = strength * (player::constrict(missing, closing) - 0.055 * closing * position);
        let pulse = reflections.ring(pulse, reach, reflect);
        // Steepen only the outward wave, after the return.
        let pulse = self.wave.tick(pulse, pressure * (0.80 + 3.35 * rim));
        // Most air passes through a resonance near 2.6 kHz.
        // Mix in a little direct air. During the puff it cancels
        // some of the upper tail of the low pass.
        let breath = self.air.tick();
        let direct = 0.026 * hiss - (0.00215 + 0.0026 * loud * loud) * pressure;
        let rush = self.jet.below(breath) * hiss + direct * breath;
        let open = self
            .bore
            .tick((1.0 - 0.72 * covered) * pulse + rush, warp, DAMPING, rim)
            * DAMPING;
        // Mutes take out more of a strong note. Following the pulse
        // width here as well can undo a swell high in the register.
        let attenuation = (play.velocity - 0.25).max(0.0) + 0.17 * pressure;
        // Once the change ends, the open bell and the other mute
        // are at rest. Only the inserted mute has work to do.
        if mute == Mute::Straight && self.straight.depth == 1.0 && self.cup.depth == 0.0 {
            return gain * self.straight.response(open, true, attenuation);
        }
        if mute == Mute::Cup && self.cup.depth == 1.0 && self.straight.depth == 0.0 {
            return gain * self.cup.response(open, false, attenuation);
        }
        let mut sound = open;
        if self.straight.change(mute == Mute::Straight, self.ease) {
            sound += self.straight.depth * (self.straight.response(open, true, attenuation) - open);
        }
        if self.cup.change(mute == Mute::Cup, self.ease) {
            sound += self.cup.depth * (self.cup.response(open, false, attenuation) - open);
        }
        // A mute replaces the open flare as it enters the bell.
        let free = 1.0 - self.straight.depth - self.cup.depth;
        if free > 0.0 {
            // A softer lip favours the narrow peak at 1.305 kHz.
            // The higher resonance colours the ring around 3.75 kHz.
            sound += free * throat * self.throat.tick(open);
            sound += free * (1.1 * rim - 0.05 * loud) * self.flare.tick(open);
        } else {
            self.flare.reset();
            self.throat.reset();
        }
        sound * gain
    }
}

/// A single B flat trumpet with a wave returning from its flare.
#[derive(Debug)]
pub struct Trumpet {
    player: Player,
    reflections: lips::Return,
}

impl Trumpet {
    /// Prepare a quiet bore for the sample rate in Hz. Allocates the return line.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            player: Player::new(rate),
            reflections: lips::Return::new(rate, 116.54, 1980.0),
        }
    }

    brass_state!();
}
