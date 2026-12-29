//! Tenor trombone. Slide travel adds twice its length of pipe.
//! The F attachment and plunger each move while a note sounds.
//! The lips follow Fletcher (1999), sections 3 and 7.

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
                motion: 0.193 + 0.040 * high,
            };
        }
        *self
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
}

impl Trombone {
    /// Start with the slide in first position and the valve open.
    fn new(rate: f32) -> Self {
        Self {
            stops: lips::Stops::new(rate, 0.012),
            reflections: lips::Return::new(rate, 58.27, 1290.0),
            air: lips::Air::new(rate, 0.000102, 387_651),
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
        }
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
        let age = self.breath.age();
        // The last part of the breath takes the edge off the pulse.
        // Higher notes need less time to fill.
        let [pitch, width, gain, reflect, hiss, bite, speed, target] =
            self.mouth.tick(|focus, tension, opening, grain| {
                let contact = self.stops.contact([trigger]);
                let start = settling(age, 0.035, 0.267);
                let lock = (1.0 - age / 0.16).max(0.0);
                let spent = 1.0 - self.breath.support(1.0);
                let lean = 0.103 * focus - 0.238 * spent * spent;
                let change = lean + 0.054 * opening + 0.029 * grain + 0.010 * tension;
                // Keep the aperture through release. Closing quickly
                // brings up the lowest harmonic as the others fall.
                let released = self.breath.held_pressure - pressure;
                let shape = pressure + 0.86 * released;
                let loud = ((shape + 0.24 * play.velocity - 0.54) * 3.30).clamp(0.0, 1.0);
                let key = normal.clamp(80.0, 525.0);
                let bore = self.bore.at(key);
                let middle = bore.middle;
                let edge = loud * loud * loud;
                let width = 456.0 + 0.32 * key + (424.0 + 277.0 * middle) * loud + (786.0 + 2080.0 * middle) * edge;
                let gain = bore.level * (0.525 + 0.16 * edge + 0.24 * middle * edge) * (1.0 + bore.motion * drift);
                let gain = gain
                    * (1.0 - 0.91 * released)
                    * (1.0 + 0.082 * opening + 0.043 * grain + 0.016 * tension + (0.41 + 0.45 * loud) * lean);
                let high = ((normal - 135.0) / 110.0).clamp(0.0, 1.0);
                let soft = high * (1.0 - play.velocity);
                // At the top the tube fills quickly. Let more through
                // straight away, even on a light tongue.
                let top = ((normal - 370.0) / 140.0).clamp(0.0, 1.0);
                let attack = 1.0
                    - (0.82 - 0.45 * high - 0.282 * soft + (0.127 * high - 0.063) * edge - 0.17 * top) * start
                    + 0.054 * lock;
                let attack = attack * (1.0 - (0.42 + 0.37 * loud) * high * settling(age, 0.031, 0.081));
                let tongue = settling(age, 0.032, 0.145);
                [
                    1.0 + centred(0.00265 * drift + 0.00093 * tension + 0.00105 * opening) + 0.007 * lock * lock,
                    width
                        * (1.0 + change * (0.88 + 0.35 * edge))
                        * (1.0
                            - (0.19 + 0.19 * play.velocity - 0.18 * soft - 0.085 * top) * start
                            - 0.342 * edge * tongue)
                        * (1.0 - 0.36 * covered),
                    gain * attack,
                    0.094 + 0.042 * opening + 0.041 * grain + 0.062 * focus,
                    (1.27 * bore.air
                        + (0.003 - 0.011 * middle) * loud
                        + 0.064 * lock * (1.0 - loud)
                        + 0.066 * covered
                        + 0.09 * contact)
                        * pressure,
                    (0.50 + 0.38 * middle)
                        * (0.32 * loud + 0.78 * edge)
                        * (1.0 + 0.62 * lean)
                        * (1.0 - 0.89 * edge * tongue),
                    self.rise * bore.speed * (1.0 + 0.21 * high + 0.085 * soft + 0.17 * top),
                    (pressure * 2.4).min(1.0) * (1.0 - 0.385 * spent * spent),
                ]
            });
        let extension = length(slide, valve);
        let hz = normal * jump * (pitch - 0.022 * cover * cover) / extension;
        let pulse = self.lips.buzz(hz, pressure, width, 0.0);
        let pulse = self.reflections.ring(pulse, extension, reflect);
        let open = self.bell.tick((1.0 - 0.66 * covered) * pulse + self.air.tick() * hiss) / 0.75;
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
