//! A shaker: many small beads, each hit a tiny burst, with the shell's ring.
//! The beads are counted by chance, not followed one by one.

use super::{Gesture, Modes, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::noise::next_white;

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "shaker",
    name: "Shaker",
    sketch: true,
    source: "Statistical collisions: P. R. Cook, Physically Informed Sonic Modeling, Computer Music Journal 21(3), 1997",
    struck: true,
    pitches: &[],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("beads", "Number of beads", "%", [0.0, 100.0], 50.0),
        Control::new("shell-hz", "Shell pitch", "Hz", [1000.0, 6000.0], 4100.0).ratio(),
        Control::new("settling", "Settling time", "s", [0.15, 2.5], 0.4).ratio(),
        Control::new("shell", "Shell", "%", [0.0, 100.0], 70.0),
    ],
    make: |rate| Box::new(Shaker::new(rate)),
};

/// How many modes the shell has.
const MODES: usize = 4;

/// One shaker.
struct Shaker {
    rate: f32,
    hand: Gesture,
    shell: Modes<MODES>,
    made: f32,
    /// How much the beads still move.
    energy: f32,
    /// The bursts of the beads that hit now.
    hits: f32,
    fade: f32,
    push: f32,
    seed: u32,
}

impl Shaker {
    /// A shaker at rest.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            hand: Gesture::new(rate),
            shell: Modes::new(rate),
            made: 0.0,
            energy: 0.0,
            hits: 0.0,
            fade: per_sample(0.0004, rate),
            push: 7.2 / rate,
            seed: 88_172_645,
        }
    }
}

impl Instrument for Shaker {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        self.hand.tick(play);
        let [beads, shell_hz, settling, shell] = play.settings();
        if self.made != shell_hz {
            self.made = shell_hz;
            for k in 0..MODES {
                self.shell.set(k, shell_hz * (1.0 + 0.43 * k as f32), 0.005, 0.5);
            }
        }
        let beads = share(beads);
        if play.strike {
            self.energy += 0.8 * play.velocity;
        }
        self.energy += self.push * self.hand.level * beads;
        // 6.9 time constants are 60 dB.
        self.energy -= self.energy * 6.9 / (settling * self.rate);
        self.energy = self.energy.min(1.5);
        if next_white(&mut self.seed) * 0.5 + 0.5 < 0.002 + 0.06 * beads {
            self.hits += self.energy;
        }
        self.hits -= self.fade * self.hits;
        let burst = next_white(&mut self.seed) * self.hits;
        let shell = share(shell);
        burst * (1.0 - shell) * 0.12 + self.shell.tick(burst) * shell * 0.12
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
