//! Tenor trombone. Slide travel adds twice its length of pipe.
//! The F attachment and plunger each move while a note sounds.
//! The lips follow Fletcher (1999), sections 3 and 7. The change
//! to the outgoing wave follows Hirschberg et al. (1996).

use super::air::Band;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample, share,
};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::filter::flushed;

/// A B flat instrument with an outer slide and an extra length in F.
pub const ENTRY: Entry = Entry {
    id: "trombone",
    name: "Trombone",
    sketch: true,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Tube lengths, J. Wolfe, Brass acoustics. Slide, F attachment and plunger, Brass Techniques and Pedagogy",
    struck: false,
    pitches: &[
        82.41,
        98.0,
        116.54,
        130.81,
        164.81,
        196.0,
        261.63,
        329.63,
        440.0,
        523.25,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("slide", "Slide travel", "mm", [0.0, 620.0], 0.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("trigger", "F trigger", "%", [0.0, 100.0], 0.0),
        Control::new("plunger", "Close the plunger", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Trombone::new(rate)),
};

/// A slide distance in millimetres adds twice that length to a
/// 2960 mm air column. The F loop lowers an open note five semitones.
#[inline]
fn length(slide: f32, trigger: f32) -> f32 {
    1.0 + slide / 1480.0 + 0.33484 * trigger
}

/// Pulse width and projection change most across the low register.
/// A held key uses the same values through a glissando.
#[derive(Clone, Copy, Default)]
struct Bore {
    hz: f32,
    middle: f32,
    level: f32,
    speed: f32,
    air: f32,
    motion: f32,
}

impl Bore {
    /// Low notes fill slowly. A stronger jet of air is audible
    /// above the middle of the range.
    #[inline]
    fn at(&mut self, hz: f32) -> Self {
        if self.hz != hz {
            let high = ((hz - 150.0) / 110.0).clamp(0.0, 1.0);
            *self = Self {
                hz,
                middle: ((hz - 80.0) / 100.0).min(1.0) * ((550.0 - hz) / 250.0).min(1.0),
                level: (218.0 / hz).sqrt(),
                speed: 1.0 + 0.72 * high,
                air: 0.023 + 0.010 * high,
                motion: 0.164 + 0.028 * high,
            };
        }
        *self
    }
}

/// What reaches the bell as the slide player releases the tongue.
/// The width of the pulse and its strength settle at different rates.
struct Attack {
    lock: f32,
    tongue: f32,
    round: f32,
    strength: f32,
    body: f32,
    width: f32,
    lower: f32,
    throat: f32,
    upper: f32,
    speed: f32,
}

impl Bore {
    /// Each register takes a different time to fill. The first
    /// bend and the air around it leave together.
    #[inline]
    fn attack(self, age: f32, velocity: f32, loud: f32, edge: f32, medium: f32) -> Attack {
        let key = self.hz;
        let start = settling(age, 0.035, 0.267);
        let lock = (1.0 - age / 0.16).max(0.0);
        let high = ((key - 135.0) / 110.0).clamp(0.0, 1.0);
        let soft = high * (1.0 - velocity);
        // At the top the tube fills quickly. Let more through
        // straight away, even on a light tongue.
        let top = ((key - 370.0) / 140.0).clamp(0.0, 1.0);
        let attack = 1.0 - (0.82 - 0.45 * high - 0.282 * soft + (0.127 * high - 0.063) * edge - 0.17 * top) * start
            + 0.054 * lock;
        let attack = attack * (1.0 - (0.42 + 0.37 * loud) * high * settling(age, 0.031, 0.081));
        let tongue = settling(age, 0.032, 0.145);
        let upper = ((key - 212.0) / 47.0).clamp(0.0, 1.0);
        let gentle = (1.0 - edge) * (1.0 - 0.40 * high);
        let centre = high * (1.0 - upper);

        // The tongue releases first. The upper partials keep
        // growing as the long air column fills.
        let fill = 0.46 * tongue + 0.54 * settling(age, 0.135, 0.389);
        let spread = 1.0
            - (0.225 + 0.41 * gentle + 0.26 * centre - 0.23 * upper * (1.0 - loud))
                * fill
                * (1.0 - (0.5 - 0.4 * high) * edge);

        // A soft high note needs a prompt start. Lower down,
        // a strong note takes longer to build its full weight.
        let body = 1.0 - (0.2 + 0.13 * medium * centre) * settling(age, 0.17, 0.362)
            + ((0.21 + 0.39 * edge) * (1.0 - high) - 0.11 * high - 0.24 * centre + 0.25 * upper * (1.0 - loud)) * start;
        let lift = (0.20 + 0.106 * medium) * upper * (1.0 - 0.8 * edge) + edge * (0.10 * (1.0 - high) - 0.36 * centre);
        let body = body * (1.0 + lift * settling(age, 0.082, 0.18) * (1.0 - settling(age, 0.024, 0.061)));

        // The bore sets the pulse width after the tongue lifts.
        // On lower notes the change in the upper harmonics comes later.
        let middle = self.middle;
        let width = 456.0 + 0.32 * key + (424.0 + 277.0 * middle) * loud + (786.0 + 2080.0 * middle) * edge;
        let lower = ((139.0 - key) / 42.0).clamp(0.0, 1.0);
        let tip = ((key - 445.0) / 79.0).clamp(0.0, 1.0);
        let throat = upper * ((391.0 - key) / 79.0).clamp(0.0, 1.0);
        let clear = 1.0 - settling(age, 0.135, 0.348);
        let width = width
            * (1.0
                + clear
                    * (edge * (0.004 + 0.322 * lower + 0.143 * throat + 0.339 * tip)
                        + upper * (1.0 - loud) * (0.12 + 0.23 * throat - 0.11 * tip)
                        - 0.179 * medium * (0.98 * lower + upper - throat)))
            * spread
            * (1.0 + medium * (0.073 * upper - 0.115 * middle) - 0.038 * upper * edge);

        Attack {
            lock,
            tongue,
            round: 1.0 - (0.161 + 0.219 * velocity - 0.18 * soft - 0.085 * top) * start - 0.332 * edge * tongue,
            strength: attack,
            body,
            width,
            lower,
            throat,
            upper,
            speed: 1.0 + 0.21 * high + 0.085 * soft + 0.17 * top,
        }
    }
}

/// How the player supports a note once the tongue lets go.
/// The coefficients fit the changes in the Iowa scales. See the
/// held trombone comparison in the moving harmonics study.
struct Support {
    /// How far the lip leans into the pulse.
    lean: f32,
    /// Change in pulse width independent of pressure.
    flex: f32,
    /// Leave room for the high notes to swell.
    room: f32,
    /// Air still driving the pulse.
    drive: f32,
}

/// Lower notes settle early. On higher notes the player can lean
/// into a swell before the air runs low. Its timing follows the
/// breath. A cable driving the breath can shape its own swell.
#[inline]
fn support(normal: f32, velocity: f32, age: f32, spent: f32, intensity: f32, focus: f32) -> Support {
    let high = ((normal - 245.0) / 95.0).clamp(0.0, 1.0);
    let centre = ((normal - 117.0) / 80.0).clamp(0.0, 1.0) * (1.0 - high);
    let rise = 1.0 - settling(age, 0.165, 0.43);
    // Give the tongue time to let go before the lips settle.
    let set = high * rise * settling(age, 0.35, 1.0);
    // Use up the support sooner on a soft, high note. The crest
    // reaches one at two thirds of this part of the breath.
    let phase = (spent * (1.0 + (0.25 + 0.57 * high) * (1.0 - velocity).powi(2))).min(1.0);
    let crest = 6.75 * phase * phase * (1.0 - phase);
    let soft = 1.0 - velocity;
    let push = 1.0 - intensity * intensity;
    let swell = crest * (0.34 * soft + (0.64 * centre + high) * (0.62 + 0.58 * push));
    let effort = phase * phase * (1.0 - (0.33 + 0.272 * velocity * velocity) * high);
    let lean = 0.103 * focus - (0.29 - 0.04 * push) * effort - 0.13 * set + 0.102 * swell;
    // Lip opening can change while the player holds the level.
    // The effect is strongest in the middle register.
    let rest = rise * (0.062 * centre + (0.077 + 0.096 * soft * soft) * high);
    let flex = centre * ((0.096 + 0.061 * push) * crest - (0.23 - 0.13 * velocity * velocity) * effort)
        + high * ((0.030 + 0.038 * soft) * crest - 0.139 * effort)
        - rest;
    Support {
        lean,
        flex,
        room: 1.0 - 0.175 * rise * high,
        drive: 1.0 - (0.235 + 0.135 * centre * velocity) * effort - 0.11 * set + 0.139 * swell + 0.41 * flex,
    }
}

/// A broad bell peak. The plunger keeps the lower partials and
/// lets less of the sharp edge through the narrowing gap.
struct Trombone {
    breath: Breath,
    mouth: Embouchure<8>,
    reflections: lips::Return,
    stops: lips::Stops<1>,
    air: lips::Air,
    lips: Lips,
    bore: Bore,
    bell: Band,
    closed: f32,
    roll: f32,
    level: f32,
    rise: f32,
    body: f32,
    cut: f32,
    steep: f32,
    history: [f32; 4],
}

impl Trombone {
    /// Start with the slide in first position and the valve open.
    fn new(rate: f32) -> Self {
        Self {
            stops: lips::Stops::new(rate, 0.012),
            reflections: lips::Return::new(rate, 58.27, 1290.0),
            air: lips::Air::new(rate, 0.000093, 387_651),
            mouth: Embouchure::new(rate, 871_244, [1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            breath: Breath::with_release(rate, 0.195).with_motion(2.0, 0.75),
            lips: Lips::new(rate, 1160.0).with_fall(0.06),
            bore: Bore::default(),
            bell: Band::new(rate, 756.0, 0.75),
            closed: 0.0,
            roll: per_sample(0.00029, rate),
            level: 0.0,
            rise: per_sample(0.093, rate),
            body: 0.0,
            cut: per_sample(0.000059, rate),
            // The change is proportional to the time derivative of
            // the squared pulse. Scale a 42.5 microsecond coefficient
            // by the sample rate and divide by 12 for the difference.
            steep: 42.5e-6 * rate / 12.0,
            history: [0.0; 4],
        }
    }

    /// The top of a compression wave catches the leading edge.
    /// Our pulse is the loss of flow, so subtract the correction.
    /// Take a centred difference over five samples. Using just the
    /// nearest two neighbours dulled the edge at 44.1 kHz.
    #[inline]
    fn steepen(&mut self, pulse: f32, pressure: f32) -> f32 {
        let [a, b, centre, d] = self.history;
        self.history = [b, centre, d, pulse];
        let slope = 8.0 * (d * d - b * b) - (pulse * pulse - a * a);
        centre - self.steep * pressure * slope
    }

    /// The last part of the breath takes the edge off the pulse.
    /// A lighter tongue and a harder attack both change as the air runs low.
    #[inline]
    fn blow(&mut self, velocity: f32, trigger: f32, covered: f32, drift: f32) -> [f32; 8] {
        let age = self.breath.age();
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        self.mouth.tick(|focus, tension, opening, grain| {
            let contact = self.stops.contact([trigger]);

            let spent = 1.0 - self.breath.support(1.0);
            let intensity = ((velocity - 0.66) * 2.5).clamp(-1.0, 1.0);
            let Support {
                lean,
                flex,
                room,
                drive,
            } = support(normal, velocity, age, spent, intensity, focus);
            let change = 0.79 * lean + flex + 0.052 * opening + 0.023 * grain + 0.010 * tension;
            // Keep the aperture through release. Closing quickly
            // brings up the lowest harmonic as the others fall.
            let released = self.breath.held_pressure - pressure;
            let shape = pressure + 0.86 * released;
            let loud = ((shape + 0.24 * velocity - 0.54) * 3.30).clamp(0.0, 1.0);
            let key = normal.clamp(80.0, 525.0);
            let bore = self.bore.at(key);
            let middle = bore.middle;
            let edge = loud * loud * loud;
            let gain = bore.level * (0.525 + 0.16 * edge + 0.24 * middle * edge) * (1.0 + bore.motion * drift);
            let gain = gain
                * (1.0 - 0.91 * released)
                * (1.0
                    + (0.073 + 0.019 * edge) * opening
                    + 0.044 * grain
                    + 0.013 * tension
                    + (0.41 + 0.45 * loud) * lean);
            let medium = 4.0 * loud * (1.0 - loud);
            let entrance = bore.attack(age, velocity, loud, edge, medium);
            [
                1.0 + centred(
                    0.00115 * drift + (0.00087 - 0.00036 * entrance.upper + 0.00015 * edge) * tension
                        - (0.00143 - 0.00049 * entrance.upper) * opening
                        - (0.00051 - 0.00052 * edge - 0.00045 * entrance.upper) * grain
                        - 0.00087 * focus
                        + 0.0024 * intensity * intensity * (spent - 0.28),
                ) + 0.007 * entrance.lock * entrance.lock,
                entrance.width
                    * (1.0 + change * (0.90 + 0.49 * edge - 0.25 * (entrance.upper - entrance.throat)))
                    * entrance.round
                    * (1.0 - 0.36 * covered),
                gain * entrance.strength * entrance.body * (room - 0.034 * entrance.lower),
                0.094
                    + 0.050 * opening
                    + (0.04 + 0.012 * entrance.upper) * grain
                    + 0.064 * focus
                    + 0.10 * entrance.throat * drift,
                ((0.82 + 0.65 * edge) * bore.air
                    + (0.003 - 0.011 * middle) * loud
                    + 0.165 * entrance.lock * (1.0 - loud) * (1.0 - 0.86 * loud)
                    + 0.080 * edge * settling(age, 0.050, 0.14)
                    + 0.066 * covered
                    + 0.09 * contact)
                    * pressure,
                (0.50 + 0.38 * middle)
                    * (0.36 * loud + 0.93 * edge + 0.162 * medium)
                    * (1.0 + 0.62 * lean)
                    * (1.0 - 0.832 * edge * entrance.tongue),
                self.rise * bore.speed * entrance.speed,
                (pressure * 2.4).min(1.0) * drive,
            ]
        })
    }
}

impl Instrument for Trombone {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, slide, lip, trigger, plunger, technique, supply, phase, seed] = play.settings();
        let mix = self.breath.stream(play, seed);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        let valve = share(trigger);
        let covered = 4.0 * valve * (1.0 - valve);
        let cover = share(plunger);
        self.breath
            .tick(play, share(breath), 1.38 - 0.28 * cover, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let jump = self.lips.slur(share(lip), (normal / 58.27).max(2.0), play.strike);
        let [pitch, width, gain, reflect, hiss, bite, speed, target] =
            self.blow(play.velocity, trigger, covered, drift);
        let extension = length(slide, valve);
        let hz = normal * jump * (pitch - 0.022 * cover * cover) / extension;
        let pulse = self.lips.buzz(hz, pressure, width, 0.0);
        let pulse = self.reflections.ring(pulse, extension, reflect);
        // Change just the outgoing wave. It does not feed back
        // into the return that keeps the lips on their note.
        let steep = self.steepen(pulse, pressure);
        let open = self.bell.tick((1.0 - 0.66 * covered) * steep + self.air.tick() * hiss) / 0.75;
        self.body = flushed(self.body + self.cut * (open - self.body));
        let open = open + bite * (open - self.body);
        self.closed = flushed(self.closed + self.roll * (self.body - self.closed));
        self.level = flushed(self.level + speed * (target - self.level));
        gain * self.level * ((1.0 - 0.95 * cover) * open + 0.58 * cover * self.closed)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.reflections.bytes()
    }
}
