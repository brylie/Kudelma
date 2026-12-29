//! Tenor trombone. Slide travel adds twice its length of pipe.
//! The F attachment and plunger each move while a note sounds.
//! The lips follow Fletcher (1999), sections 3 and 7.

use super::air::Band;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::{lips::Lips, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white};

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
                speed: 1.0 + 0.53 * high,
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
    lips: Lips,
    bore: Bore,
    bell: Band,
    closed: f32,
    roll: f32,
    level: f32,
    rise: f32,
    wind: f32,
    body: f32,
    cut: f32,
    seed: u32,
}

impl Trombone {
    /// Start with the slide in first position and the valve open.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.195).with_motion(2.0, 0.75),
            lips: Lips::new(rate, 1160.0).with_fall(0.06),
            bore: Bore::default(),
            bell: Band::new(rate, 756.0, 0.75),
            closed: 0.0,
            roll: per_sample(0.00029, rate),
            level: 0.0,
            rise: per_sample(0.110, rate),
            wind: (rate / 48000.0).sqrt(),
            body: 0.0,
            cut: per_sample(0.000059, rate),
            seed: 387_651,
        }
    }
}

impl Instrument for Trombone {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, slide, lip, trigger, plunger, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (387_651 ^ mix).max(1);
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
        let hz = normal * jump * (1.0 + 0.0012 * drift - 0.022 * cover * cover) / length(slide, valve);
        // The mouth keeps its shape through a release. If the lips
        // close too quickly, the lowest harmonic surges as the
        // higher ones die away.
        let released = self.breath.held_pressure - pressure;
        let shape = pressure + 0.86 * released;
        let loud = ((shape + 0.24 * play.velocity - 0.54) * 3.30).clamp(0.0, 1.0);
        let key = normal.clamp(80.0, 525.0);
        let bore = self.bore.at(key);
        let middle = bore.middle;
        let edge = loud * loud * loud;
        let width = 446.0 + 0.32 * key + (390.0 + 250.0 * middle) * loud + (786.0 + 2080.0 * middle) * edge;
        let pulse = self.lips.buzz(hz, pressure, width * (1.0 - 0.36 * covered), 0.0);
        let hiss = next_white(&mut self.seed)
            * (bore.air + (0.003 - 0.011 * middle) * loud + 0.066 * covered)
            * self.wind
            * pressure;
        let open = self.bell.tick((1.0 - 0.66 * covered) * pulse + hiss) / 0.75;
        self.body = flushed(self.body + self.cut * (open - self.body));
        let bite = (0.50 + 0.36 * middle) * edge;
        let open = open + bite * (open - self.body);
        self.closed = flushed(self.closed + self.roll * (self.body - self.closed));
        let target = (pressure * 2.4).min(1.0) * self.breath.support(0.4);
        self.level = flushed(self.level + self.rise * bore.speed * (target - self.level));
        let gain = bore.level * (0.54 + 0.16 * edge + 0.24 * middle * edge) * (1.0 + bore.motion * drift);
        gain * self.level * (1.0 - 0.91 * released) * ((1.0 - 0.95 * cover) * open + 0.58 * cover * self.closed)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
