//! Struck solids that `loom-dsp`'s modal resonator does not have: a tuned bar,
//! a kalimba tine, a church bell, and a singing bowl.

use super::{Modes, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use std::f32::consts::PI;

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "struck-solid",
    name: "Struck solid",
    sketch: true,
    source: "Modal synthesis: N. H. Fletcher and T. D. Rossing, The Physics of Musical Instruments, 2nd ed., 1998; bell ratios from N. H. Fletcher, Rep. Prog. Phys. 62, 1999, section 13",
    struck: true,
    pitches: &[110.0, 220.0, 440.0, 880.0],
    tuned: Tuned::Repeats,
    controls: &[
        Control::choice("body", "Body", &["Tuned bar", "Kalimba", "Bell", "Singing bowl"]),
        Control::new("hardness", "Mallet hardness", "%", [0.0, 100.0], 50.0),
        Control::new("ring", "Ring", "%", [0.0, 100.0], 50.0),
        Control::new("strength", "Strike strength", "%", [0.0, 100.0], 70.0),
    ],
    make: |rate| Box::new(Solid::new(rate)),
};

/// The most modes a solid has.
const MOST: usize = 11;

/// Each body's frequency ratios, the first mode's decay in seconds at a middle
/// ring, and how much faster its high modes die. The decays are chosen by ear.
const BODIES: [(&[f32], f32, f32); 4] = [
    // A bar cut so its second mode is two octaves up.
    (&[1.0, 4.0, 9.2, 16.1, 24.6], 0.6, 0.9),
    // A thin bar held at one end.
    (&[1.0, 6.27, 17.55, 34.4], 0.9, 0.9),
    // The named partials of a tuned bell. Its pitch is the second one.
    (&[0.5, 1.0, 1.2, 1.5, 2.0, 2.5, 2.67, 3.0, 4.0, 5.3, 6.7], 4.0, 0.9),
    // Modes of a rim, each split in two that beat, as no bowl is quite round.
    (
        &[1.0, 1.004, 2.83, 2.837, 5.42, 5.435, 8.6, 8.62, 12.3, 12.33],
        7.0,
        0.7,
    ),
];

/// One solid.
struct Solid {
    rate: f32,
    modes: Modes<MOST>,
    /// The body, pitch, and ring the modes are tuned to.
    made: Option<[f32; 3]>,
    hz: f32,
    /// Samples since the strike.
    age: f32,
}

impl Solid {
    /// A solid at rest.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            modes: Modes::new(rate),
            made: None,
            hz: 220.0,
            age: f32::MAX,
        }
    }

    /// Tunes the modes when the body, pitch, or ring is new.
    fn tune(&mut self, body: f32, ring: f32) {
        let wanted = Some([body, self.hz, ring]);
        if self.made == wanted {
            return;
        }
        self.made = wanted;
        let (ratios, decay, faster) = BODIES[(body as usize).min(BODIES.len() - 1)];
        let ring = decay * (0.15 + 2.0 * share(ring));
        for k in 0..MOST {
            match ratios.get(k) {
                Some(&ratio) => self.modes.set(
                    k,
                    self.hz * ratio,
                    ring / ratio.max(0.5).powf(faster),
                    1.0 / (1.0 + 0.5 * k as f32),
                ),
                None => self.modes.silence(k),
            }
        }
    }
}

impl Instrument for Solid {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [body, hardness, ring, strength] = play.settings();
        if play.strike {
            // A struck body keeps its pitch until the next strike.
            if self.hz != play.hz {
                self.modes.stop();
                self.hz = play.hz;
            }
            self.age = 0.0;
        }
        self.tune(body, ring);
        // A hard mallet touches for a shorter time, which wakes higher modes.
        let touch = self.rate * (0.0045 - 0.0042 * share(hardness));
        let push = if self.age < touch {
            (PI * self.age / touch).sin() / touch
        } else {
            0.0
        };
        self.age += 1.0;
        self.modes.tick(push * (0.2 + share(strength)) * play.velocity) * 0.6
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
