//! An air jet and a pipe open at both ends. See Fletcher (1999),
//! section 8, for the edge and the importance of the jet's travel time.
//! We choose the returning part that can drive the edge in phase at
//! either speed. This is a reduced model of the two registers.

use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE, gesture_rate};
use super::embouchure::{Embouchure, centred, settling};
use super::jet::{Radiation, split};
use super::tube::{Tube, Wave};
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{noise::next_white, oscillator::sine, phase::Phasor};
use std::f32::consts::SQRT_2;

/// Thirty-two steps cover the first sixteen partials before sampling
/// at the output rate. The reflection falls to zero at the last one.
const PERIOD: usize = 32;

/// Concert flute, with the lips free to move across the mouth hole.
pub const ENTRY: Entry = Entry {
    id: "flute",
    name: "Flute",
    sketch: true,
    source: concat!(
        "Air jet and edge, N. H. Fletcher (1999), section 8. Vibrato, Fletcher (1975), section V. ",
        "Jet offset, Fletcher and L. M. Douglas (1980), equations 2 and 4. ",
        "Travelling waves, M. E. McIntyre, R. T. Schumacher and J. Woodhouse (1983), section I",
    ),
    struck: false,
    pitches: &[
        246.94,
        261.63,
        329.63,
        440.0,
        523.25,
        659.26,
        880.0,
        1046.5,
        1318.51,
        1760.0,
        2093.0,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("angle", "Jet angle", "%", [0.0, 100.0], 50.0),
        Control::new("aperture", "Lip opening", "%", [0.0, 100.0], 50.0),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 20.0),
        Control::new("vibrato", "Breath vibrato", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Flute::new(rate)),
};

/// A returning pulse with less energy in the upper harmonics.
#[inline]
fn returning(wave: &Wave, age: usize) -> f32 {
    let pair = |i| wave.at(age - i) + wave.at(age + i);
    let near = 0.5 * wave.at(age) + 0.25 * pair(1);
    0.66 * near + 0.085 * (pair(3) + pair(4))
}

/// At this spacing the sum of the two pressures is sqrt(2) times
/// the fundamental. Subtract it to colour the upper partials alone.
#[inline]
fn edge(wave: &Wave) -> f32 {
    SQRT_2 * wave.at(PERIOD) - wave.at(PERIOD - PERIOD / 8) - wave.at(PERIOD + PERIOD / 8)
}

/// The wider pair sits three sixteenths of a turn from the centre.
/// Its sum at the fundamental is 2 cos(3π/8). The two spacings give
/// opposite signs at the fifth harmonic, so a change of jet width
/// can take energy from the fifth while leaving the third strong.
#[inline]
fn wide_edge(wave: &Wave) -> f32 {
    const SPREAD: usize = PERIOD * 3 / 16;
    0.765_366_85 * wave.at(PERIOD) - wave.at(PERIOD - SPREAD) - wave.at(PERIOD + SPREAD)
}

/// The unfiltered odd wave a quarter turn apart. Subtract the
/// fundamental with the same eighth-turn spacing as at the edge.
/// The difference of squares now doubles the third to the sixth
/// without adding a constant pressure. Keep this out of the loop.
#[inline]
fn sixth(wave: &Wave, side: f32) -> f32 {
    const SPREAD: usize = PERIOD / 8;
    let odd = |age| (wave.at(age) - wave.at(age - PERIOD / 2)) * 0.5;
    let a = odd(PERIOD + SPREAD);
    let b = odd(PERIOD - SPREAD);
    let third = odd(PERIOD) - (a + b) * (SQRT_2 * 0.5);
    let across = side - (a - b) * (SQRT_2 * 0.5);
    third * third - across * across
}

/// A quarter-turn sum passes the fourth harmonic and its multiples.
/// The first three cancel. This is most distinct on a loud low C.
#[inline]
fn fourth(wave: &Wave) -> f32 {
    (wave.at(PERIOD) + wave.at(PERIOD / 2) + wave.at(PERIOD / 4) + wave.at(3 * PERIOD / 4)) * 0.25
}

/// Balance of the harmonics at a given fingering. Vibrato bends
/// the sounding pitch without moving the fingers.
#[derive(Default)]
struct Colour {
    hz: f32,
    velocity: f32,
    angle: f32,
    second: f32,
    third: f32,
    fourth: f32,
    gain: f32,
    pulse_depth: f32,
    upper: f32,
    middle: f32,
    foot: f32,
}

impl Colour {
    /// A strong low note has a second as loud as the fundamental.
    /// On high A little remains besides those two.
    #[inline]
    fn at(&mut self, hz: f32, velocity: f32, angle: f32) -> &Self {
        if self.hz != hz || self.velocity != velocity || self.angle != angle {
            self.hz = hz;
            self.velocity = velocity;
            self.upper = ((hz - 355.0) / 580.0).clamp(0.0, 1.0);
            self.middle = (1.0 - ((hz - 460.0) / 180.0).abs()).max(0.0);
            self.foot = ((415.0 - hz) / 155.0).clamp(0.0, 1.0);
            self.angle = angle;

            // Fletcher and Douglas (1980), equations 2 and 4. Write
            // t for tanh(offset / jet width). Relative to the first
            // derivative, the next three vary as t, 1 - 3t² and
            // t(2 - 3t²). Fit t = 0.4 at the usual angle. Divide
            // each response by its value there to keep that tone.
            let side = 2.0 * share(angle);
            let square = side * side;
            self.second = side;
            self.third = (25.0 - 12.0 * square) / 13.0;
            self.fourth = side * (50.0 - 12.0 * square) / 38.0;

            // On a strong low note the upper harmonics can add to a
            // tall peak at either end of the turn. Leave room for it.
            let turn = side - 1.0;
            let loss = 0.32 * turn.abs() + 0.21 * turn.max(0.0);
            self.gain = 1.0 - velocity * velocity * (1.0 - self.upper * self.upper) * loss;

            // At medium strength a little pressure already moves
            // the jet a long way. The higher pipe needs less too.
            let drive = velocity - 0.60;
            self.pulse_depth = (0.030 + 0.18 * drive * drive) * (1.0 - 0.62 * self.upper);
        }
        self
    }
}

/// How far the player drives the edge and how the stream moves
/// during this part of the breath. The fingers can stay still.
struct Jet {
    pressure: f32,
    reach: f32,
    spent: f32,
    throat: f32,
    motion: [f32; 4],
    quiet: f32,
    firm: f32,
    strong: f32,
    over: f32,
    progress: f32,
    deflection: f32,
    opening: f32,
}

impl Colour {
    /// Split the radiated sound into even and odd contributions.
    /// The second follows the displacement of the stream. At a
    /// strong attack the third can move in the opposite direction.
    #[inline]
    fn response(&self, jet: &Jet, pulse: f32) -> [f32; 5] {
        let Jet {
            motion: [focus, tension, jaw, grain],
            quiet,
            firm,
            strong,
            over,
            progress,
            deflection,
            opening,
            throat,
            ..
        } = *jet;
        let Self {
            upper, middle, foot, ..
        } = *self;
        let even = (1.0 - 0.32 * upper - 0.26 * throat * quiet + 0.09 * firm * middle)
            * (strong * 1.60 * (1.0 - upper)
                + (1.0 - strong)
                    * (middle * 0.49 + 0.05 * foot * quiet + 0.093 * quiet * (1.0 - middle) * (1.0 - foot))
                + upper * 0.185)
            * self.second;
        let even = even * (1.0 - 0.068 * firm * foot + deflection * (1.33 - 0.48 * firm) + 0.32 * opening);

        // Let the two edges mix differently as the lips open.
        let rim = (0.58 * strong * (1.0 - upper) * (0.61 + 0.39 * firm)
            - 0.278 * upper
            - 0.166 * quiet * (foot + 0.64 * middle))
            * (1.0 - over)
            * (1.0 + 0.36 * pulse)
            * self.third;
        let rim = rim * (1.0 + firm * (0.86 + 0.48 * middle) + 0.80 * firm * progress - 2.47 * deflection + opening);
        let rim = rim
            + (1.0 - over)
                * self.third
                * (quiet * (0.079 * jaw - 0.064 * focus + 0.061 * tension + 0.030 * grain) * (1.0 - upper)
                    + 0.031 * upper * (jaw + focus + tension));
        let narrow = rim * (0.13 + 0.419 * foot + 0.091 * tension + 0.091 * jaw + 0.076 * grain);

        // A strong low note excites both of these higher modes.
        // Leave the short pipe room to lose them.
        let sixth_gain = (1.0 - 0.69 * throat)
            * self.second
            * (0.88 + 0.24 * middle)
            * strong
            * (1.0 - over)
            * (1.0 - upper)
            * (1.0 - 0.31 * jaw + 0.175 * focus + 0.109 * grain + 0.51 * progress + 0.135 * tension);
        let fourth_gain = 8.0
            * (0.77 + 0.23 * firm)
            * strong
            * foot
            * (1.0 - over)
            * self.fourth
            * (1.0 + 0.48 * firm - 0.19 * jaw + 0.16 * focus + 0.32 * progress + 0.10 * grain - 0.115 * tension);

        [even, rim, narrow, fourth_gain, sixth_gain]
    }
}

/// What the player supplies at this instant. The pulse follows a
/// deliberate vibrato. The slower sway remains on a straight note.
struct Blow<'a> {
    breath: &'a Breath,
    sway: f32,
    lips: f32,
    noise: f32,
    vibrato: f32,
    pulse: f32,
}

impl Colour {
    /// Set how the wave meets the jet and how it leaves the mouth.
    /// These readings move slowly enough to interpolate between them.
    #[inline]
    fn drive(&self, blow: Blow<'_>, motion: [f32; 4]) -> [f32; 13] {
        let [focus, tension, jaw, grain] = motion;
        let Blow {
            breath, sway, pulse, ..
        } = blow;
        let age = breath.age();
        let upper = self.upper;

        // Separate the speed of the jet, its opening and its
        // distance from the edge. A strong low note leans away
        // from its initial balance as the breath runs down.
        let spent = 1.0 - breath.support(1.0);
        let reach = (1.0 - 0.77 * upper) * (1.0 - 0.48 * share(blow.vibrato));
        let quiet = ((0.60 - self.velocity) * 2.86).clamp(0.0, 1.0);
        let firm = ((self.velocity - 0.72) * 3.58).clamp(0.0, 1.0);
        let moment = 1.0 - settling(age, 0.07, 0.49);
        let progress = moment * 0.52 + spent * 0.93 - 0.59;
        let shift = (0.192 * focus - 0.165 * jaw + 0.081 * tension + 0.054 * grain + 0.069 * sway)
            * (1.0 - 0.45 * share(blow.vibrato));
        let opening = (0.052 * focus + 0.041 * jaw - 0.014 * tension + 0.012 * grain) * reach;
        let pressure = breath.pressure * (1.0 + self.pulse_depth * pulse);
        let strong = ((pressure - 0.49) * 8.0).clamp(0.0, 1.0);
        let over = ((breath.held_pressure - 0.73) * 5.5).clamp(0.0, 1.0);
        let deflection = (0.565 + 0.75 * firm + 0.90 * quiet) * shift - 0.184 * firm * progress;
        let deflection = deflection.clamp(-0.49, 0.49);
        let offset = 0.08
            + 0.54 * strong
            + 0.60 * (share(self.angle) - 0.5)
            + 0.025 * sway
            + reach * (0.30 * deflection - 0.117 * firm);
        let flow = 0.65 * pressure * blow.lips * (1.0 + 0.62 * opening);
        let rest = split(offset);
        let noise = (0.005 + share(blow.noise) * 0.18)
            * pressure
            * (1.0 + 0.14 * grain - 0.097 * focus + 0.53 * settling(age, 0.0, 0.10) + 0.4 * self.foot * quiet);
        let throat = ((self.hz - 433.0) * 0.012).clamp(0.0, 1.0);
        let jet = Jet {
            motion,
            pressure,
            reach,
            spent,
            throat,
            quiet,
            firm,
            strong,
            over,
            progress,
            deflection,
            opening,
        };
        let [even, rim, narrow, fourth_gain, sixth_gain] = self.response(&jet, pulse);

        let pitch =
            1.0 + centred(
                0.00136 * sway
                    + 0.00103 * focus
                    + (0.0004 * jaw + 0.00083 * tension + 0.00036 * grain) * (0.58 + 1.11 * quiet + 0.89 * firm)
                    + 0.00108 * firm * progress,
            ) + 0.0068 * pulse;
        let lift = (0.78 + 7.0 * strong) * (1.0 - upper) * (1.0 - 0.39 * opening + 0.10 * focus);

        let gain = self.strength(&jet, &blow);
        [
            pitch,
            over,
            offset,
            rest,
            flow,
            noise,
            even,
            rim,
            fourth_gain,
            lift,
            gain,
            sixth_gain,
            narrow,
        ]
    }

    /// The ear hears the edge and the fundamental together. Allow
    /// for the extra energy in the upper modes on a low, loud note.
    #[inline]
    fn strength(&self, jet: &Jet, blow: &Blow<'_>) -> f32 {
        let Self {
            upper, middle, foot, ..
        } = *self;
        let Jet {
            motion: [focus, tension, jaw, grain],
            quiet,
            firm,
            strong,
            over,
            progress,
            pressure,
            reach,
            spent,
            throat,
            ..
        } = *jet;
        let Blow {
            breath,
            sway,
            lips,
            vibrato,
            pulse,
            ..
        } = *blow;
        let hard = ((breath.held_pressure - 0.64) * 10.0).clamp(0.0, 1.0);
        // Reserve room for a breath pulse. Soft notes thin
        // towards the end of the supply even at zero vibrato.
        let level = 1.0
            + pressure
            + 0.6 * foot * strong
            + strong * 1.75 * (1.0 - upper)
            + 14.0 * (breath.held_pressure - 0.60).max(0.0)
            + 4.0 * (lips - 1.0).max(0.0);
        let caught = 1.0 + (0.126 - 0.021 * quiet) * sway + pulse * (0.14 * (1.0 - strong) + 0.12 * upper);
        let support = 1.0
            + quiet * reach * (0.094 * jaw + 0.031 * tension - 0.75 * spent + 0.077 * focus + 0.04 * grain)
            + 0.023 * focus
            - 0.018 * jaw
            + firm * middle * (0.14 * progress - 0.064 * sway);
        let reserve = 1.0 - (0.12 + 0.051 * foot) * share(vibrato) * firm * (1.0 - upper);
        reserve * self.gain * caught * 0.166 * (1.0 + 0.56 * upper) * (1.0 + 1.25 * over) / level
            * support
            * (1.0
                - 0.265 * firm * (1.0 - 0.77 * upper)
                - 0.141 * hard
                - 0.134 * middle
                - 0.055 * throat * (1.0 - upper))
    }
}

/// The lips move across the mouth hole even during the note.
struct Flute {
    breath: Breath,
    bore: Tube<PERIOD>,
    seed: u32,
    mouth: Radiation,
    colour: Colour,
    focus: f32,
    approach: f32,
    beat: Phasor,
    step: f64,
    lips: Embouchure<13>,
}

impl Flute {
    /// An empty concert flute.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.10).with_motion(3.25, 0.75),
            bore: Tube::new(rate),
            seed: 6_478_334,
            colour: Colour::default(),
            focus: 0.0,
            beat: Phasor::new(),
            step: Phasor::step_for(4.9, gesture_rate(rate)),
            lips: Embouchure::new(
                rate,
                618_161,
                [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ),
            approach: per_sample(0.008, rate),
            mouth: Radiation::new(rate, 0.000085, 0.00007),
        }
    }

    /// The travelling wave drives the edge at each step of the pipe.
    /// Return the radiated sound at the audio sample rate.
    #[inline]
    fn sing(&mut self, hz: f32, drive: [f32; 13]) -> (f32, f32) {
        let [
            pitch,
            over,
            offset,
            rest,
            flow,
            noise,
            even,
            rim,
            fourth_gain,
            lift,
            gain,
            sixth_gain,
            narrow,
        ] = drive;
        let sounding = hz * pitch;
        let sound = self.bore.sing(sounding, |wave| {
            // Two open ends reflect twice in one period. The odd part
            // changes sign at half a period. The octave changes sign
            // in a quarter. The faster jet favours the octave.
            let back = returning(wave, PERIOD);
            let half = returning(wave, PERIOD / 2);
            let odd = (back - half) * 0.5;
            let octave = (back + half - wave.at(PERIOD / 4) - wave.at(PERIOD * 3 / 4)) * 0.25;
            let sway = odd + (octave - odd) * over;
            let wind = next_white(&mut self.seed) * noise;
            let emitted = flow * (split(3.2 * sway + offset + wind) - rest);
            let mouth = 0.5 * back + emitted + wind;

            // Difference of squares a quarter turn apart. A pure
            // fundamental gives its second harmonic with no DC.
            let side = (wave.at(PERIOD / 4) - wave.at(PERIOD * 3 / 4)) * 0.5;
            let out = mouth
                + fourth(wave) * fourth_gain
                + narrow * edge(wave)
                + (rim - narrow) * wide_edge(wave)
                + (odd * odd - side * side) * even
                + sixth(wave, side) * sixth_gain;
            (0.62 * back + emitted, out)
        });

        // In Soft the player finds the edge gradually. The oscillation
        // can begin well before all of it radiates through the hole.

        (self.mouth.tick(sound, lift), gain)
    }
}

impl Instrument for Flute {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, angle, aperture, noise, vibrato, technique, supply, phase, seed] = play.settings();
        let mix = self.breath.stream(play, seed);
        if play.strike {
            self.lips.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.seed = (6_478_334 ^ mix).max(1);
        }
        let lips = 0.6 + 0.8 * share(aperture);
        self.breath.tick(play, share(breath), lips, [technique, supply, phase]);
        let hz = self.breath.hz;
        let sway = self.breath.aim(play);
        // Let the attack speak first. The same small movements of
        // air that remain on a straight note vary the speed and
        // size of the vibrato. A slur carries the pulse across.
        let drive = self.lips.tick(|focus, tension, jaw, grain| {
            let beat = self.beat.tick(self.step * (1.0 + 0.29 * f64::from(sway)));
            let age = self.breath.age();
            let depth = ((age - 0.08) * 3.2).clamp(0.0, 1.0);
            let pulse = sine(beat) * share(vibrato) * depth * (1.0 + 0.48 * sway);
            let colour = self.colour.at(hz, play.velocity, angle);
            let blow = Blow {
                breath: &self.breath,
                sway,
                lips,
                noise,
                vibrato,
                pulse,
            };
            colour.drive(blow, [focus, tension, jaw, grain])
        });
        let (sound, gain) = self.sing(hz, drive);
        let shape = if self.breath.easing_in() {
            (self.breath.age() / (0.78 - 0.34 * play.velocity)).min(1.0)
        } else {
            1.0
        };
        self.focus += self.approach * (shape - self.focus);
        self.focus * sound * gain
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
