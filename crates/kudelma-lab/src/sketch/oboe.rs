//! Two blades close towards one another at the head of a narrow cone.

use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::{air::Band, cone::Cone};
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{noise::next_white, oscillator::sine, phase::Phasor};

/// Oboe in C, from B flat 3 to A flat 6.
pub const ENTRY: Entry = Entry {
    id: "oboe",
    name: "Oboe",
    sketch: true,
    source: "Blown-closed double reed, N. H. Fletcher (1997, 1999). Conical reed pressure, J. P. Dalmont, J. Gilbert and J. Kergomard (2000)",
    struck: false,
    pitches: &[
        233.08,
        261.63,
        329.63,
        392.0,
        440.0,
        523.25,
        659.26,
        880.0,
        1046.50,
        1318.51,
        1661.22,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 52.0),
        Control::new("gap", "Space between blades", "%", [10.0, 90.0], 50.0),
        Control::new("roll", "Reed under the lips", "%", [0.0, 100.0], 50.0),
        Control::new("vibrato", "Vibrato", "cent", [0.0, 36.0], 1.3),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Oboe::new(rate)),
};

/// Where the radiated sound gathers for this length of tube. The two
/// bands take turns as the strong fifth gives way to the third, then
/// the second. The last octave gives more space to the fundamental.
#[derive(Clone, Copy)]
struct Colour {
    hz: f32,
    cross: f32,
    tip: f32,
    high: f32,
    low: f32,
    middle: f32,
    gain: f32,
}

impl Colour {
    /// Broad regions from the Iowa notes, with a continuous change
    /// between neighbours. The gain allows for how closely a harmonic
    /// can approach one of the two bands on the shorter tube.
    fn at(hz: f32) -> Self {
        let register = ((hz - 340.0) * 0.009).clamp(0.0, 1.0);
        let rise = ((hz - 675.0) * 0.0048).clamp(0.0, 1.0);
        let top = ((hz - 900.0) * 0.005).clamp(0.0, 1.0);
        let high = ((hz - 1310.0) * 0.003).clamp(0.0, 1.0);
        let join = (1.0 - (hz - 1045.0).abs() * 0.0045).max(0.0);
        let broad = register * (1.0 - ((hz - 530.0) * 0.008).clamp(0.0, 1.0));
        Self {
            hz,
            cross: 0.45 * broad + 0.20 * register + 0.58 * rise,
            tip: 0.000443 - register * 0.000111,
            high: 0.15 + 0.10 * register,
            low: 0.94 - 0.70 * register + 0.25 * top,
            middle: 0.59 - 0.32 * top,
            gain: 0.35 * (1.0 + 0.50 * rise + 0.34 * broad + 0.44 * top - 0.51 * high + 0.44 * join)
                / (0.5 + hz * 0.0016),
        }
    }
}

/// A double reed. The player can roll it in or out while the note sounds.
struct Oboe {
    breath: Breath,
    cone: Cone,
    colour: Colour,
    body: Band,
    upper: Band,
    bell: Band,
    seed: u32,
    pulse: Phasor,
    step: f64,
    wind: f32,
    change: f32,
    focus: f32,
}

impl Oboe {
    /// Two neighbouring resonances and a lighter one near 3 kHz.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.085).with_motion(2.0, 0.6),
            cone: Cone::new(rate),
            colour: Colour::at(0.0),
            body: Band::new(rate, 1325.0, 5.6),
            upper: Band::new(rate, 1640.0, 5.25),
            bell: Band::new(rate, 3050.0, 2.1),
            seed: 173_013,
            pulse: Phasor::new(),
            step: Phasor::step_for(5.5, rate),
            focus: 0.0,
            change: per_sample(0.048, rate),
            wind: 0.010 * (rate / 48000.0).sqrt(),
        }
    }
}

impl Instrument for Oboe {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, gap, roll, vibrato, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (173_013 ^ mix).max(1);
        }
        let gap = share(gap) - 0.5;
        let roll = share(roll) - 0.5;
        self.breath
            .tick(play, share(breath), 0.60 + gap * 0.45, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let closing = 1.0 + 0.36 * gap + 0.19 * roll;
        let pressure = self.breath.pressure / closing;
        let headroom = 1.0 - self.breath.held_pressure / closing;
        // Above the onset threshold the reed drives the first mode.
        // Shut both blades and the sound dies away.
        let drive = (pressure - 0.29).min(headroom * 1.6).min(0.29);
        let loud = ((pressure - 0.41) * 9.0).clamp(0.0, 1.0);
        let pulse = self.pulse.tick(self.step);
        // The lips ease off a little as the level rises. Play vibrato
        // after the tongue has left the reed. For a small excursion
        // one cent is close to ln(2) / 1200 of the frequency.
        let tremor = sine(pulse) * (self.breath.age() * 3.5 - 0.5).clamp(0.0, 1.0) * vibrato;
        let hz = self.breath.hz * (1.0 + 0.046 * roll - 0.00185 * drift + 0.0005776 * tremor);
        let edge = 0.00027 - 0.00013 * loud * loud + roll * 0.00012;
        if self.breath.hz != self.colour.hz {
            self.colour = Colour::at(self.breath.hz);
        }
        let colour = self.colour;
        let sound = self.cone.tick(hz, drive, colour.tip - 0.00010 * gap, edge);
        // A shut reed admits no air noise. In the middle, breath
        // changes the time taken to close, and so the upper partials.
        let wind = next_white(&mut self.seed) * self.wind * pressure * (headroom * 8.0).clamp(0.0, 1.0);
        // The blades settle more slowly than the pressure changes.
        // On quiet notes the same small movement matters more.
        let intensity = ((pressure - 0.25) * 6.0).clamp(0.0, 1.0);
        self.focus = kudelma_dsp::filter::flushed(self.focus + self.change * (intensity - self.focus));
        let quiet = ((0.48 - pressure) * 16.0).clamp(0.0, 1.0);
        let middle = (1.0 - colour.cross) * self.body.tick(sound + wind) + colour.cross * self.upper.tick(sound + wind);
        let bright = self.bell.tick(sound + wind);
        (middle * (colour.middle + 0.50 * loud)
            + bright * (colour.high + 0.14 * loud)
            + sound * (colour.low - 0.46 * loud))
            * (1.0 + (0.086 + 0.305 * quiet * quiet - 0.046 * loud - 0.087 * colour.cross) * drift + 0.004 * tremor)
            * self.focus
            * colour.gain
    }
    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
