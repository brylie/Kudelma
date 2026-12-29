//! An air jet and a pipe open at both ends. See Fletcher (1999),
//! section 8, for the edge and the importance of the jet's travel time.
//! We choose the returning part that can drive the edge in phase at
//! either speed. This is a reduced model of the two registers.

use super::breath::{Breath, PHASE, Ramp, SUPPLY, TECHNIQUE, gesture_rate};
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
    pulse: Ramp<1>,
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
            pulse: Ramp::new([0.0]),
            approach: per_sample(0.008, rate),
            mouth: Radiation::new(rate, 0.000085, 0.00007),
        }
    }
}

impl Instrument for Flute {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, angle, aperture, noise, vibrato, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (6_478_334 ^ mix).max(1);
        }
        let lips = 0.6 + 0.8 * share(aperture);
        self.breath.tick(play, share(breath), lips, [technique, supply, phase]);
        let hz = self.breath.hz;
        let sway = self.breath.aim(play);
        // Let the attack speak first. The same small movements of
        // air that remain on a straight note vary the speed and
        // size of the vibrato. A slur carries the pulse across.
        let [pulse] = self.pulse.tick(|| {
            let beat = self.beat.tick(self.step * (1.0 + 0.29 * f64::from(sway)));
            let depth = ((self.breath.age() - 0.08) * 3.2).clamp(0.0, 1.0);
            [sine(beat) * share(vibrato) * depth * (1.0 + 0.48 * sway)]
        });
        let colour = self.colour.at(hz, play.velocity, angle);
        // The pulses reach the jet. The sustained pressure still
        // governs the jump to the octave and the supply of air.
        let pressure = self.breath.pressure * (1.0 + colour.pulse_depth * pulse);
        let strong = ((pressure - 0.49) * 8.0).clamp(0.0, 1.0);
        let over = ((self.breath.held_pressure - 0.73) * 5.5).clamp(0.0, 1.0);
        let offset = 0.08 + 0.54 * strong + 0.60 * (share(angle) - 0.5) + 0.025 * sway;
        let flow = 0.65 * pressure * lips;
        let rest = split(offset);
        let noise = (0.005 + share(noise) * 0.18) * pressure;

        let Colour {
            upper, middle, foot, ..
        } = *colour;
        let even = (strong * 1.60 * (1.0 - upper) + (1.0 - strong) * middle * 0.49 + upper * 0.185) * colour.second;
        // The upper harmonics move more than the fundamental
        // (Fletcher, 1975, table I). The edge cancels the first.
        let rim = (0.58 * strong * (1.0 - upper) - 0.278 * upper) * (1.0 - over) * (1.0 + 0.36 * pulse) * colour.third;
        let fourth_gain = 8.0 * strong * foot * (1.0 - over) * colour.fourth;
        let sounding = hz * (1.0 + 0.0016 * sway + 0.0068 * pulse);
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
            let out = mouth + fourth(wave) * fourth_gain + edge(wave) * rim + (odd * odd - side * side) * even;
            (0.62 * back + emitted, out)
        });

        let lift = (0.78 + 7.0 * strong) * (1.0 - upper);
        let level = 1.0
            + pressure
            + 0.6 * foot * strong
            + strong * 1.75 * (1.0 - upper)
            + 14.0 * (self.breath.held_pressure - 0.60).max(0.0)
            + 4.0 * (lips - 1.0).max(0.0);
        // In Soft the player finds the edge gradually. The oscillation
        // can begin well before all of it radiates through the hole.
        let aim = if self.breath.easing_in() {
            (self.breath.age() / (1.0 - 0.48 * play.velocity)).min(1.0)
        } else {
            1.0
        };
        self.focus += self.approach * (aim - self.focus);
        let caught = 1.0 + 0.165 * sway + pulse * (0.14 * (1.0 - strong) + 0.12 * upper);
        colour.gain
            * caught
            * self.focus
            * self.mouth.tick(sound, lift)
            * 0.18
            * (1.0 + 0.56 * upper)
            * (1.0 + 1.25 * over)
            / level
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
