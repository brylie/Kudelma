//! Contrabass tuba in C. The fourth valve takes the open note down
//! a fourth. The fifth pairs with it to reach low F in tune.
//! Fletcher (1999), sections 3 and 7. See also Weidner on the tuba.

#[cfg(test)]
mod tests;

use super::air::{Band, MovingBand, Vibration, ease};
use super::breath::Breath;
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample, share,
};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use crate::wind::{PHASE, SUPPLY, TECHNIQUE, stroke};
use kudelma_dsp::filter::flushed;

/// Pressure at the ordinary strength of a note, in percent.
const NORMAL: f32 = 60.0;

/// Centre of the two overlapping peaks of the instrument.
const PEAK: f32 = 454.0;

/// Low C, its pedal and the long combinations of a five-valve tuba.
pub const ENTRY: Entry = Entry {
    id: "tuba",
    name: "Tuba",
    sketch: true,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Pedal notes, J. Wolfe, Brass acoustics. Low fingerings, B. N. Weidner, Brass Techniques and Pedagogy",
    struck: false,
    pitches: &[
        32.70,
        41.20,
        49.0,
        58.27,
        65.41,
        82.41,
        98.0,
        130.81,
        164.81,
        196.0,
        261.63,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], NORMAL),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("first", "First valve", "%", [0.0, 100.0], 0.0),
        Control::new("fourth", "Fourth valve", "%", [0.0, 100.0], 0.0),
        Control::new("fifth", "Long fifth valve", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Tuba::new(rate)),
};

/// A whole step on the longer pipe needs more tubing than on the
/// open instrument. Both loops keep their lengths in any combination.
#[inline]
fn length(first: f32, fourth: f32, fifth: f32) -> f32 {
    const FOURTH: f32 = 1.33484;
    const WHOLE: f32 = 0.122462;
    1.0 + WHOLE * first + (FOURTH - 1.0) * fourth + (FOURTH * WHOLE) * fifth
}

/// Inverse pulse duration at the quiet end, in Hz.
const SOFT_WIDTH: f32 = 310.0;

/// Colour and strength of the selected resonance. A long pipe
/// projects less than a short one at the same air pressure.
#[derive(Clone, Copy, Default)]
struct Bore {
    hz: f32,
    rise: f32,
    slope: f32,
    width: f32,
    reserve: f32,
    deep: f32,
    high: f32,
    rim: f32,
    missing: f32,
    surge: f32,
    support: f32,
    motion: f32,
    gain: f32,
}

impl Bore {
    /// Keep the slowly varying parts of the response between bends.
    #[inline]
    fn at(&mut self, hz: f32) -> &Self {
        if self.hz != hz {
            let key = hz.clamp(32.0, 265.0);
            let high = ((key - 120.0) / 80.0).clamp(0.0, 1.0);
            let low = ((100.0 - key) / 70.0).clamp(0.0, 1.0);
            let pedal = (1.0 - (key - 32.7).max(0.0) / 10.0).max(0.0);
            // The lip model limits inverse duration to 45 times the pitch.
            // Leave room for the opening to move on the pedal.
            // Otherwise a strong player can spend the whole note
            // against that limit. A wider pulse carries more power.
            let slope = 169.0 + 240.0 * high;
            let full = 1610.0_f32 - 1150.0 * high;
            let width = full.min(39.5 * key - SOFT_WIDTH - slope);
            let deep = ((65.0 - key) / 17.0).clamp(0.0, 1.0);
            *self = Self {
                hz,
                rise: 1.0 - 0.58 * low + 0.44 * high,
                slope,
                width,
                reserve: 0.058 * deep + 0.325 * (1.0 - width / full),
                deep,
                high,
                rim: 0.217 + 0.157 * low,
                // The first mode scarcely radiates on pedal C. The
                // first harmonic of a narrow pulse is roughly
                // proportional to the fraction of a cycle it spans.
                missing: -0.46 * pedal * key,
                support: 0.915 * (1.0 - high) + 0.56 * pedal,
                surge: 0.17 + 0.12 * (1.0 - high) - 0.14 * low,
                motion: 0.135 - 0.081 * low,
                // Leave headroom for the returning wave on the pedal.
                gain: (150.0 / key).sqrt() * (1.0 - 0.075 * deep - 0.081 * pedal),
            };
        }
        self
    }
}

/// The note and loss for the current fingering. A held key
/// with a steady lip avoids solving the lengths every frame.
#[derive(Default)]
struct Fingering {
    setting: [f32; 5],
    key: f32,
    shaded: f32,
    extension: f32,
}

impl Fingering {
    /// Move the lip first. For an upward slur the player can
    /// start at the pedal. A downward slur can land on it.
    #[inline]
    fn set(&mut self, lips: &mut Lips, hz: f32, lip: f32, valves: [f32; 3], strike: bool) {
        let [first, fourth, fifth] = valves;
        let setting = [hz, lip, first, fourth, fifth];
        if !strike && self.setting == setting {
            return;
        }
        // A slur may reverse before it settles. A zero frequency
        // cannot match the next note, so the glide keeps moving.
        self.setting = [0.0; 5];
        let partial = (hz / 32.703).max(if lip > 0.0 { 1.0 } else { 2.0 });
        let jump = lips.slur(share(lip), partial, strike);
        let (a, b, c) = (share(first), share(fourth), share(fifth));
        let cover = (a * (1.0 - a)).max(b * (1.0 - b)).max(c * (1.0 - c));
        self.shaded = 4.0 * cover;
        self.extension = length(a, b, c);
        let key = hz * jump / self.extension;
        if lips.slur_has_settled() {
            self.setting = setting;
        }
        self.key = key;
    }
}

/// A long, wide bore. A pair of broad resonances takes much of
/// the first harmonic out of a low pedal note.
struct Tuba {
    vibration: Vibration,
    breath: Breath,
    mouth: Embouchure<10>,
    reflections: lips::Return,
    stops: lips::Stops<3>,
    air: lips::Air,
    lips: Lips,
    valves: Fingering,
    shape: Bore,
    bore: Band,
    bell: MovingBand,
    level: f32,
    rise: f32,
}

impl Tuba {
    /// Start with the bore at rest. The long tube fills slowly.
    fn new(rate: f32) -> Self {
        let bell = MovingBand::new(rate, PEAK);
        Self {
            stops: lips::Stops::new(rate, 0.014),
            vibration: Vibration::new(rate, 0.016, 0.078),
            reflections: lips::Return::new(rate, 32.703, 960.0),
            air: lips::Air::new(rate, 0.000017, 997_817),
            mouth: Embouchure::new(
                rate,
                912_311,
                [1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, bell.warp(0.0)],
            ),
            breath: Breath::with_release(rate, 0.166).with_motion(3.25, 0.9),
            lips: Lips::new(rate, 720.0).with_fall(0.10),
            valves: Fingering::default(),
            shape: Bore::default(),
            bore: Band::new(rate, PEAK, 0.60),
            bell,
            level: 0.0,
            rise: per_sample(0.050, rate),
        }
    }

    /// Let the rim of the pulse move while the pitch stays steady.
    /// The low notes need more time to fill.
    #[inline]
    fn blow(&mut self, velocity: f32, positions: [f32; 3], drift: f32) -> [f32; 10] {
        let age = self.breath.age();
        let pressure = self.breath.pressure;
        let key = self.valves.key;
        let shaded = self.valves.shaded;
        self.mouth.tick(|focus, tension, opening, grain| {
            let contact = self.stops.contact(positions);
            let start = settling(age, 0.065, 0.218);
            let lock = (1.0 - age / 0.29).max(0.0);
            let spent = 1.0 - self.breath.support(1.0);
            let lean = 0.114 * focus - 0.282 * spent * spent;
            let lower = ((88.0 - key) / 46.0).clamp(0.0, 1.0);
            let change = lean + (0.94 + 0.064 * lower) * (0.052 * opening + 0.027 * grain + 0.014 * tension);
            let bore = self.shape.at(key);
            let released = self.breath.held_pressure - pressure;
            let shape = pressure + 0.92 * released;
            let nominal = share(NORMAL) * Breath::strength(velocity);
            let push = shape - nominal;
            let (body, surge) = self.vibration.relative(self.lips.energy(), lips::energy_at(nominal));
            let set = (nominal + 0.24 * velocity - 0.54) * 3.30;
            let loud = ease(set + 1.18 * ease(push, 0.0, 0.25), 0.966, 0.044).max(0.0);
            let cube = loud * loud * loud;
            let edge = cube * cube;
            let width = SOFT_WIDTH + bore.slope * loud + bore.width * edge;
            let filling = (1.0 - body).clamp(0.0, 1.0);
            let fresh = (1.0 - body - surge).clamp(0.0, 1.0);
            let opening_change = 0.095 * push + 0.046 * (body - 1.0) + 0.065 * surge;
            let width = width * (1.0 + opening_change);

            // At moderate pressure, changes in the gap colour the
            // returning wave. At full pressure the bright rim of
            // the pulse moves most. Keep part of the level steady.
            let loose = 4.0 * bore.deep * bore.deep * loud * loud * (1.0 - loud);
            let firm = bore.deep * edge;
            let lift = loose * (0.155 * opening + 0.045 * grain + 0.033 * tension);
            let flare = firm * (0.091 * tension + 0.162 * opening + 0.033 * grain + 0.085 * focus);

            // A forceful attack starts with a wider opening.
            // Keep the weak fundamental on a pedal note.
            let fill = settling(age, 0.015, 0.138);
            let first = if bore.missing == 0.0 { 0.0 } else { bore.missing / width };
            let volume = 0.459 + 0.104 * loud + bore.surge * edge;
            // Near full pressure each pulse gets so short that a
            // harder attack can lose level through the bell. Give
            // low notes a little more support in that last fifth.
            let volume = volume * (1.0 + bore.support * (velocity.max(0.8) - 0.92));
            let wind =
                0.735 + 0.278 * push + 0.17 * (cube - 0.87) * (1.0 - 0.20 * bore.deep) + lower * (0.026 - 0.154 * cube);
            let gain = volume
                * wind
                * bore.gain
                * (1.0 - ((0.33 + 0.15 * lower) * edge + 0.036) * filling)
                * (1.0 + bore.motion * drift)
                * (1.0 - 0.78 * released);
            let level = 1.0 - bore.reserve * edge - 0.216 * flare + 0.40 * lift;
            let attack = (1.0 - (0.42 - 0.228 * loud - 0.32 * ((key - 160.0) / 100.0).clamp(0.0, 1.0)) * start)
                * (1.0
                    + (0.080 + 0.019 * edge + 0.019 * lower) * opening
                    + (0.045 + 0.012 * edge) * grain
                    + 0.016 * tension
                    + (0.55 + 0.21 * loud) * lean);
            // High notes need a narrower pulse sooner to keep
            // the upper ring. Let the bell follow a little later.
            let round = 1.0
                - ((0.425 + 0.07 * lower - 0.28 * bore.high) * edge + 0.092) * filling
                - (0.055 + 0.10 * lower * edge) * fresh;
            let shift = 0.18 * opening_change
                - (0.073 + 0.11 * cube + 0.15 * bore.high * edge + 0.045 * lower * edge) * filling
                - 0.056 * fresh
                + 0.010 * opening
                + 0.009 * grain
                + 0.013 * focus
                + 0.034 * drift
                + edge * (1.0 - 0.80 * lower) * (0.031 * opening + 0.034 * focus + 0.035 * drift);
            let warp = self.bell.warp(shift);
            [
                1.0 + centred(
                    -0.0009 * drift - 0.00088 * tension - 0.00152 * opening - 0.00039 * grain + 0.00065 * focus,
                ) - 0.025 * lock * lock,
                width
                    * round
                    * (1.0 + change + 0.82 * lift - 0.07 * start - 0.31 * edge * fill)
                    * (1.0 - 0.37 * shaded),
                gain * attack * level * (1.0 - (0.168 + 0.167 * edge) * fill),
                0.126 - 0.046 * edge + 0.028 * loose - 0.063 * firm
                    + (1.0 + 0.62 * lower - 0.71 * firm)
                        * (0.032 * opening + 0.026 * grain + 0.047 * focus + 0.033 * drift),
                (0.092 - 0.042 * loud + 0.03 * shaded + 0.15 * contact) * pressure,
                bore.rim * (0.18 * cube + 0.63 * edge) + 0.102 + 0.073 * grain + 0.156 * focus - 0.113 * drift
                    + 0.215 * (0.42 - spent)
                    - 0.12 * fill * edge
                    + 0.125 * firm
                    + flare
                    + 0.57 * opening_change
                    + edge * (1.0 - bore.deep) * (0.024 * grain + 0.038 * opening + 0.059 * focus),
                first,
                self.rise * bore.rise,
                // A wider gap lets the effective reflection point
                // move farther. The long tube magnifies the change.
                1.0 + (1.0 - 0.56 * edge + 0.48 * loose)
                    * (0.0097 * focus - 0.0054 * opening + 0.0040 * drift + 0.0027 * tension + 0.012 * opening_change),
                warp,
            ]
        })
    }
}

impl Instrument for Tuba {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, lip, first, fourth, fifth, technique, supply, phase, seed] = play.settings();
        let play = &stroke(play, technique, supply, phase, seed);
        let mix = self.breath.stream(play);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        let b = share(fourth);
        self.breath.tick(play, share(breath), 1.88 + 0.40 * b);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        self.valves
            .set(&mut self.lips, self.breath.hz, lip, [first, fourth, fifth], play.strike);
        let key = self.valves.key;
        let shaded = self.valves.shaded;
        let [pitch, width, gain, reflect, hiss, rim, first, speed, reach, warp] =
            self.blow(play.velocity, [first, fourth, fifth], drift);
        let pulse = self.lips.buzz(key * pitch, pressure, width, first);
        let pulse = self.reflections.ring(pulse, self.valves.extension * reach, reflect);
        let mode = self.bore.tick((1.0 - 0.73 * shaded) * pulse + self.air.tick() * hiss);
        let bright = self.bell.tick(mode, warp, 1.0 / 0.60, rim) / 0.36;
        let target = (pressure * 2.4).min(1.0) * self.breath.support(0.392);
        self.level = flushed(self.level + speed * (target - self.level));
        bright * gain * self.level
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.reflections.bytes()
    }
}
