//! A single reed on a cylinder, as on a clarinet. The pressure across the reed
//! both drives air through it and presses it shut. For the changes in
//! pressure and flow see docs/research/2026-12-29-breath-and-harmonics.md.
//! For the returning waves see docs/research/2026-12-30-held-clarinets.md.

use super::air::{Band, MovingBand};
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE, gesture_rate};
use super::embouchure::Embouchure;
use super::tube::{PERIOD, Tube};
use super::{Steady, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white};

mod player;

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
        Control::new("breath", "Pressure (100 % shuts the reed)", "%", [0.0, 110.0], 50.0),
        Control::new("opening", "Reed opening", "%", [15.0, 90.0], 49.0),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 10.0),
        Control::new("brightness", "Brightness", "%", [0.0, 100.0], 50.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Reed::<false>::new(rate)),
};

/// Bass clarinet, sounding D flat 2 to B flat 4.
pub const BASS: Entry = Entry {
    id: "bass-clarinet",
    name: "Bass clarinet",
    pitches: &[69.30, 82.41, 110.0, 146.83, 220.0, 261.63, 329.63, 466.16],
    make: |rate| Box::new(Reed::<true>::new(rate)),
    ..ENTRY
};

/// Two sizes share the reed law. Their bells and registers differ.
#[derive(Clone, Copy)]
enum Size {
    Standard,
    Bass,
}

/// Read the bore at about 24 kHz. A full bass clarinet section
/// would otherwise exceed the lab's time limit. Interpolate the sound
/// between readings. The air escaping at the gap runs at audio rate.
struct Radiation {
    stride: u8,
    left: u8,
    step: f32,
    scale: f32,
    last: f32,
    slope: f32,
    free: f32,
}

impl Radiation {
    /// Keep a whole number of samples in a step and the inner rate
    /// at or above 22.05 kHz when the audio rate allows. The noise
    /// sent through the slower filter needs less gain per sample.
    fn new(rate: f32) -> Self {
        let stride = (rate / 22050.0).floor().clamp(1.0, 8.0) as u8;
        let step = 1.0 / f32::from(stride);
        Self {
            stride,
            step,
            left: 0,
            scale: step.sqrt(),
            last: 0.0,
            slope: 0.0,
            free: 0.0,
        }
    }

    /// Take one new reading from the bell.
    #[inline]
    fn send(&mut self, sound: f32, free: f32) {
        self.slope = (sound - self.last) * self.step;
        self.free = free;
        self.left = self.stride;
    }

    /// Add fresh air at every sample, also between readings.
    #[inline]
    fn tick(&mut self, wind: f32) -> f32 {
        self.left -= 1;
        self.last += self.slope;
        self.last + self.free * wind
    }
}

/// One reed and its tube.
struct Reed<const BASS: bool> {
    rise: f32,
    // Magnitude of the latest pressure in the bore and its two
    // averages. Read the fast one even between changes of the jaw.
    pressure_wave: f32,
    sense: f32,
    swing: f32,
    relax: f32,
    settled: f32,
    fill: f32,
    bell: Steady,
    breath: Breath,
    bend: f32,
    mouth: Embouchure<18>,
    tube: Tube,
    seed: u32,
    hiss: u32,
    wind: MovingBand,
    output: Radiation,
    vent: f32,
    burst: f32,
    reach: f32,
    upper_bell: f32,
    pulse: Band,
    level: f32,
    steady: Steady,
    high: Steady,
    low: f32,
    loss: f32,
    round: [f32; 2],
    start_loss: f32,
    inner_rate: f32,
    previous: [f32; 2],
}

impl<const BASS: bool> Reed<BASS> {
    /// Each instrument keeps the same size throughout a note.
    const SIZE: Size = if BASS { Size::Bass } else { Size::Standard };
    /// A tube with still air.
    fn new(rate: f32) -> Self {
        let size = Self::SIZE;
        let output = Radiation::new(rate);
        let inner = rate * output.step;
        let (cut, bell, loss) = match size {
            Size::Standard => (0.005, 0.00015, 0.00007),
            Size::Bass => (0.001075, 0.00019, 0.000065),
        };
        let wind = MovingBand::new(inner, if BASS { 2050.0 } else { 3160.0 });
        Self {
            pressure_wave: 0.0,
            sense: per_sample(if BASS { 0.016 } else { 0.010 }, inner),
            swing: 0.0,
            relax: per_sample(if BASS { 0.078 } else { 0.038 }, gesture_rate(inner)),
            settled: 0.0,
            rise: per_sample(0.157, gesture_rate(inner)),
            fill: 0.0,
            bell: Steady::new(0.00152, inner),
            breath: if BASS {
                Breath::with_release(rate, 0.165).with_motion(2.25, 0.63)
            } else {
                Breath::with_release(rate, 0.15)
            },
            bend: 1.0,
            mouth: Embouchure::new(
                inner,
                if BASS { 22_287 } else { 29_179 },
                [
                    0.0,
                    0.8, // dull
                    0.0,
                    0.0,
                    0.0,
                    8.0, // drive
                    0.0,
                    1.0,  // direct
                    0.45, // back
                    0.0,
                    0.0,
                    0.0,
                    wind.warp(0.0), // warp
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0, // contrast
                ],
            ),
            tube: Tube::new(inner),
            seed: 88_172_645,
            hiss: 6_575_177,
            output,
            vent: 0.0,
            burst: 0.0,
            reach: 0.0,
            upper_bell: 0.0,
            pulse: Band::new(inner, 5560.0, 4.52),
            wind,
            level: (rate / 48000.0).sqrt(),
            steady: Steady::new(cut, inner),
            high: Steady::new(bell, inner),
            low: 0.0,
            loss: per_sample(loss, inner),
            round: [0.0; 2],
            start_loss: 1.0 - per_sample(0.00056, inner),
            inner_rate: inner,
            previous: [0.0; 2],
        }
    }

    /// One reading of the pressure wave. Only the outgoing
    /// pressure goes round again. The taps colour what leaves.
    #[inline(always)]
    fn return_wave(
        &mut self,
        noise: f32,
        [width, dull, direct, back, pair, contrast, rim, even, load]: [f32; 9],
    ) -> f32 {
        let driving_pressure = (self.breath.pressure - load).max(0.0);
        let hz = self.breath.hz;
        let sounding = hz * self.bend;
        self.tube.sing(sounding, |wave| {
            // A cylinder closed at one end returns an inverted wave after
            // half a period. Mix in a wider reflection to take off the edge.
            let age = PERIOD / 2;
            let smooth = match Self::SIZE {
                Size::Standard => wave.reflected(age),
                Size::Bass => wave.narrow(age),
            };
            let broad = (wave.at(age - 5) + wave.at(age + 5)) * 0.5;
            let arriving = -0.974 * (smooth + (broad - smooth) * dull * 0.4);
            let mouth = driving_pressure * (1.0 + share(noise) * 0.024 * next_white(&mut self.seed));
            let drop = drop_across(mouth - 2.0 * arriving, width);
            // Bore pressure is the sum of the two travelling waves.
            let pressure = mouth - drop;
            self.pressure_wave = pressure.abs();
            let mut radiation = direct * pressure - back * arriving;
            // A symmetric pair reinforces some harmonics and
            // opposes others without adding a shift in pitch.
            // At a sixth of a period it opposes the third. At
            // an eighth it can lift both the third and fifth.
            let pair_at = |center, d| wave.at(center - d) + wave.at(center + d);
            // The difference from the two neighbours gives a
            // factor 1 - cos(2π h d / PERIOD) at harmonic h.
            // Shorter spacing puts the peak higher on the bass.
            let mid = wave.at(PERIOD);
            radiation += rim * (mid - 0.5 * pair_at(PERIOD, if BASS { 3 } else { 5 }));
            // The broad peak above colours several neighbours together.
            // Another pair farther apart gives the third and seventh
            // opposite signs to the fifth. The timing stays symmetric,
            // so this does not change the delay around the bore.
            radiation += contrast * pair_at(PERIOD, if BASS { 14 } else { 12 });
            if BASS {
                // Deep in the bass the even harmonics are weak.
                // Subtract a second pair half a period earlier.
                // The odd harmonics survive that subtraction.
                let far = pair_at(PERIOD, 11);
                if self.reach > 0.0 {
                    let near = 0.62 * pair_at(PERIOD, 9) - 0.38 * pair_at(age, 9);
                    radiation += pair * (far - self.reach * 0.5 * (far + pair_at(age, 11))) + 0.102 * self.reach * near;
                } else {
                    // The shorter path brings the third harmonic
                    // back near the top of the range.
                    radiation += pair * far - 0.375 * self.upper_bell * pair_at(PERIOD, 8);
                }
            } else {
                // Half a period apart, the odd harmonics cancel.
                radiation -= even * (mid + wave.at(age));
                radiation += pair * pair_at(PERIOD, 8);
            }
            (pressure - arriving, radiation)
        })
    }

    /// A first-order all-pass after both paths meet. Keep the
    /// input and output through a slur. At zero the section is a
    /// single sample of delay, the usual case high in the range.
    #[inline]
    fn align(&mut self, input: f32, coefficient: f32) -> f32 {
        let [last, back] = self.previous;
        let output = if coefficient == 0.0 {
            last
        } else {
            flushed(last + coefficient * (input - back))
        };
        self.previous = [input, output];
        output
    }

    /// On the lowest bass notes the third harmonic arrives well
    /// before the ninth. Let a little of the sound out directly.
    /// The rest passes through two low passes that open as the
    /// bore fills. Keep their history warm for the next attack.
    #[inline]
    fn opening(&mut self, input: f32, loss: f32) -> f32 {
        if loss == 0.0 {
            self.round = [input; 2];
            return input;
        }
        let mut tone = input;
        for previous in &mut self.round {
            tone = flushed(tone + loss * (*previous - tone));
            *previous = tone;
        }
        tone + 0.089 * (input - tone)
    }

    /// Radiate the tone and return the gain of the air at the gap.
    /// The pitch still drives the separate clock inside the tube.
    #[inline(always)]
    fn radiate(&mut self, play: &Play<'_>, gap: f32, noise: f32, brightness: f32, drift: f32, wind: f32) -> (f32, f32) {
        let [
            width,
            dull,
            tint,
            air,
            bite,
            drive,
            level,
            direct,
            back,
            pair,
            fill,
            speaking,
            warp,
            rim,
            shape,
            load,
            correction,
            contrast,
        ] = self.adjust(play.velocity, gap, noise, share(brightness), drift);
        let turbulence = air * wind;
        // Each size uses one more control of its own. The B flat
        // changes its even harmonics. The bass opens the bell.
        let (even, delay) = if BASS { (0.0, shape) } else { (shape, 0.0) };
        let signal = self.return_wave(noise, [width, dull, direct, back, pair, contrast, rim, even, load]);
        // The bore clock can tick several times or not at all.
        // Follow the latest reading on the regular output clock.
        self.swing = flushed(self.swing + self.sense * (self.pressure_wave - self.swing));
        // The bell favours higher frequencies up to a cut. Roll the gain
        // back with pitch so the upper register stays at a playing level.
        let body = self.steady.tick(signal) * speaking;
        let body = match Self::SIZE {
            Size::Standard => body,
            Size::Bass => self.bell.tick(body),
        };
        let bright = self.high.tick(body);
        let blend = body + tint * bright;
        self.low = flushed(self.low + self.loss * (blend - self.low));
        let (edge, jet) = match Self::SIZE {
            Size::Standard => {
                // The two halves of the motion push different amounts
                // of air. The square supplies even harmonics.
                let reed = (bright * drive).clamp(-1.0, 1.0);
                (bite * reed * reed, 0.0)
            }
            Size::Bass => {
                // Short pulses at the reed excite a second path in
                // the bell. Round their ends to keep the slope smooth.
                let reed = (signal * drive).clamp(-1.0, 1.0) * fill;
                let curved = reed * (1.5 - 0.5 * reed * reed);
                let pulse = -curved * bite;
                // Each opening releases a puff with a pitched part
                // and a little noise. Both excite the high resonance.
                let jet = self
                    .pulse
                    .tick(pulse * self.burst + 0.038 * turbulence * self.output.scale);
                // As the third harmonic comes forward it drives
                // the sixth. A clipped pulse here made the seventh
                // and eighth louder than the sixth.
                let mixed = if self.upper_bell > 0.0 {
                    let lower = (body * drive * 0.41).clamp(-1.0, 1.0) * fill;
                    pulse * (1.0 - 0.77 * self.upper_bell) + lower * lower * 1.07 * bite * self.upper_bell
                } else {
                    pulse
                };
                (mixed, jet)
            }
        };
        // A slow bore clock misses the hiss escaping at the reed.
        // Let it travel straight from the gap to the listener.
        let damping = if BASS { 1.0 / 1.43 } else { 1.0 / 1.39 };
        let gap = self
            .wind
            .tick(turbulence * self.output.scale + edge, warp, damping, 0.0);
        let tone = self.low + jet + gap;
        let free = self.vent * air * level;
        if BASS {
            let tone = self.align(tone, correction);
            (self.opening(tone, delay) * level, free * (1.0 + 1.3 * delay))
        } else {
            (tone * level, free)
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
    let (way, size) = (1.0_f32.copysign(open), open.abs());
    if open >= 1.0 {
        return open;
    }
    let guess = if open < 0.0 { 0.5 * open } else { open };
    let half = zeta * (1.0 - guess) * 0.5;
    let mut y = (size + half * half).sqrt() - half;
    for _ in 0..2 {
        let off = y * y + zeta * y * (1.0 - way * y * y) - size;
        let slope = (2.0 * y + zeta * (1.0 - 3.0 * way * y * y)).max(0.05);
        y = (y - off / slope).max(0.0);
    }
    way * y * y
}

impl<const BASS: bool> Instrument for Reed<BASS> {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, opening, noise, brightness, technique, supply, phase, seed] = play.settings();
        if play.strike {
            let mix = self.breath.stream(play, seed);
            self.mouth.strike(play.hz, mix);
            if let Some(mix) = mix {
                self.seed = (88_172_645 ^ mix).max(1);
                self.hiss = (6_575_177 ^ mix).max(1);
            }
        }
        let gap = 0.14 + share(opening) * 0.48;
        // The default gap sets the unit of mean flow. The air supply
        // follows the mean opening, not every vibration of the reed.
        let flow = match Self::SIZE {
            Size::Standard => 1.0,
            Size::Bass => 1.24,
        };
        self.breath
            .tick(play, share(breath), gap / 0.3752 * flow, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let wind = next_white(&mut self.hiss);
        if self.output.left == 0 {
            let (sound, free) = self.radiate(play, gap, noise, brightness, drift, wind);
            self.output.send(sound, free);
        }
        self.output.tick(wind)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
