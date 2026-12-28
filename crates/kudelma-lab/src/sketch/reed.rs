//! A single reed on a cylinder, as on a clarinet. The pressure across the reed
//! both drives air through it and presses it shut.

use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::tube::{PERIOD, Tube};
use super::{Steady, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white};

#[cfg(test)]
mod tests;

/// Clarinet in B flat. The lab uses sounding pitch, D3 to C6.
pub const ENTRY: Entry = Entry {
    id: "reed",
    name: "Clarinet",
    sketch: true,
    source: "Quasi-static reed, N. H. Fletcher (1999), section 6. Reflection in a tube, M. E. McIntyre, R. T. Schumacher and J. Woodhouse (1983), sections I and II",
    struck: false,
    pitches: &[146.83, 196.0, 220.0, 261.63, 329.63, 440.0, 587.33, 880.0, 1046.5],
    tuned: Tuned::Repeats,
    controls: &[
        // 100 % is the pressure that presses the reed shut. A note needs a
        // third of it or a little more.
        Control::new("breath", "Breath (100 % shuts the reed)", "%", [0.0, 110.0], 50.0),
        Control::new("opening", "Reed opening", "%", [15.0, 90.0], 49.0),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 10.0),
        Control::new("brightness", "Brightness", "%", [0.0, 100.0], 50.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
    ],
    make: |rate| Box::new(Reed::new(rate, Size::Standard)),
};

/// Bass clarinet, sounding D flat 2 to B flat 4.
pub const BASS: Entry = Entry {
    id: "bass-clarinet",
    name: "Bass clarinet",
    pitches: &[69.30, 82.41, 110.0, 146.83, 220.0, 261.63, 329.63, 466.16],
    make: |rate| Box::new(Reed::new(rate, Size::Bass)),
    ..ENTRY
};

/// Two sizes share the reed law. Their bells and registers differ.
#[derive(Clone, Copy)]
enum Size {
    Standard,
    Bass,
}

/// The balance of the radiated sound at one fingering. The two
/// sizes have different registers and cuts at the low end.
#[derive(Clone, Copy, Default)]
struct Register {
    hz: f32,
    upper: f32,
    gain: f32,
    edge: f32,
    spread: f32,
    returning: f32,
    pair: f32,
    prompt: f32,
}

impl Register {
    /// Smooth fits to the Iowa notes in the clarinet study, 2026-12-28.
    /// These change with pitch, even during a slur.
    fn at(size: Size, hz: f32) -> Self {
        match size {
            Size::Standard => {
                let upper = ((hz - 365.0) / 80.0).clamp(0.0, 1.0);
                Self {
                    hz,
                    upper,
                    gain: 0.329 * (1.0 + 0.15 * upper),
                    edge: 5.0,
                    spread: 0.56,
                    returning: 0.45 + 0.93 * upper,
                    pair: 0.0,
                    prompt: 1.0,
                }
            }
            Size::Bass => {
                let upper = ((hz - 195.0) / 65.0).clamp(0.0, 1.0);
                let top = ((hz - 390.0) / 65.0).clamp(0.0, 1.0);
                let middle = upper * (1.0 - top);
                let level = 0.145 + 0.171 * (108.0 / hz).min(1.7).powi(2);
                Self {
                    hz,
                    upper,
                    gain: level * (1.0 - 0.48 * upper + 0.38 * top),
                    edge: 9.0,
                    spread: 0.32,
                    returning: 0.65 - 0.10 * middle + 0.59 * top,
                    pair: 0.41 * middle,
                    prompt: ((hz - 120.0) / 110.0).clamp(0.0, 1.0),
                }
            }
        }
    }
}

/// One reed and its tube.
struct Reed {
    size: Size,
    register: Register,
    rise: f32,
    fill: f32,
    bell: Steady,
    breath: Breath,
    tube: Tube,
    seed: u32,
    steady: Steady,
    high: Steady,
    low: f32,
    loss: f32,
}

impl Reed {
    /// A tube with still air.
    fn new(rate: f32, size: Size) -> Self {
        let (cut, bell, loss) = match size {
            Size::Standard => (0.005, 0.00015, 0.00007),
            Size::Bass => (0.00095, 0.00019, 0.000072),
        };
        Self {
            size,
            register: Register::default(),
            rise: per_sample(0.18, rate),
            fill: 0.0,
            bell: Steady::new(0.0013, rate),
            breath: Breath::new(rate),
            tube: Tube::new(rate),
            seed: 88_172_645,
            steady: Steady::new(cut, rate),
            high: Steady::new(bell, rate),
            low: 0.0,
            loss: per_sample(loss, rate),
        }
    }
}

/// The pressure drop across a reed with the opening `zeta`, when the drop with
/// no flow would be `open`. All pressures are shares of the one that shuts the
/// reed. The flow is `zeta (1 - drop) sqrt(drop)` (Fletcher, eq. 6.3), found
/// with two Newton steps on the square root of the drop. The first guess
/// solves the quadratic with the gap held still. Start at the no-flow
/// pressure for forward flow and halfway there for reverse flow.
#[inline]
fn drop_across(open: f32, zeta: f32) -> f32 {
    let (way, size) = (open.signum(), open.abs());
    if open >= 1.0 {
        return open;
    }
    let guess = open - 0.5 * open.min(0.0);
    let half = zeta * (1.0 - guess) * 0.5;
    let mut y = (size + half * half).sqrt() - half;
    for _ in 0..2 {
        let off = y * y + zeta * y * (1.0 - way * y * y) - size;
        let slope = (2.0 * y + zeta * (1.0 - 3.0 * way * y * y)).max(0.05);
        y = (y - off / slope).max(0.0);
    }
    way * y * y
}

impl Instrument for Reed {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, opening, noise, brightness, technique, supply, phase] = play.settings();
        let gap = 0.14 + share(opening) * 0.48;
        // The default gap sets the unit of mean flow. The air supply
        // follows the mean opening, not every vibration of the reed.
        self.breath
            .tick(play, share(breath), gap / 0.3752, [technique, supply, phase]);
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        if hz != self.register.hz {
            self.register = Register::at(self.size, hz);
        }
        let register = self.register;
        // A quiet note loses its upper partials. At the closing pressure
        // the player's lip holds the reed shut.
        let strength = ((pressure - 0.39) * 10.0).clamp(0.0, 1.0);
        let width = gap * ((1.0 - pressure) * 12.0).clamp(0.0, 1.0);
        let dull = 0.89 * (1.0 - strength) + register.spread * register.upper * strength;
        // Iowa's low bass clarinet notes start a little sharp and settle.
        // This curve and the register and bell fits are our own (C1 study).
        let sounding = match self.size {
            Size::Standard => hz,
            Size::Bass => hz * (1.0 + 0.011 * (1.0 - self.breath.age() * 3.0).max(0.0)),
        };
        let signal = self.tube.tick(sounding, |wave| {
            // A cylinder closed at one end returns an inverted wave after
            // half a period. Mix in a wider reflection to take off the edge.
            let age = PERIOD / 2;
            let smooth = match self.size {
                Size::Standard => wave.reflected(age),
                Size::Bass => wave.narrow(age),
            };
            let broad = (wave.at(age - 5) + wave.at(age + 5)) * 0.5;
            let arriving = -0.974 * (smooth + (broad - smooth) * dull * 0.4);
            let mouth = pressure * (1.0 + share(noise) * 0.024 * next_white(&mut self.seed));
            let drop = drop_across(mouth - 2.0 * arriving, width);
            // Bore pressure is the sum of the two travelling waves.
            let pressure = mouth - drop;
            let mut radiation = pressure - register.returning * arriving;
            // Near C4 the bass has a weak third harmonic. A pair a sixth
            // of a period either side of one period adds to the fundamental
            // and opposes the third. Keep it outside the feedback.
            if let Size::Bass = self.size {
                radiation += register.pair * (wave.at(PERIOD - 11) + wave.at(PERIOD + 11));
            }
            (pressure - arriving, radiation)
        });
        // The bell favours higher frequencies up to a cut. Roll the gain
        // back with pitch so the upper register stays at a playing level.
        let body = self.steady.tick(signal) * (pressure * pressure * 6.25).min(1.0);
        let body = match self.size {
            Size::Standard => body,
            Size::Bass => {
                // The bottom of the bass takes longer to speak.
                self.fill = flushed(self.fill + self.rise * ((pressure * 3.0).min(1.0) - self.fill));
                self.bell.tick(body) * (self.fill + (1.0 - self.fill) * register.prompt)
            }
        };
        let bright = self.high.tick(body);
        let blend = body + share(brightness) * (1.55 + register.edge * strength - 1.6 * register.upper) * bright;
        self.low = flushed(self.low + self.loss * (blend - self.low));
        self.low * (register.gain * (1.0 + 0.75 * register.upper))
            / (0.87 + hz * 0.00058 + 1.8 * (pressure - 0.52).max(0.0) + 0.95 * (share(brightness) - 0.5).max(0.0))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
