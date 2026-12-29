//! A single reed on a widening bore. The mouth can release the
//! reed, draw it in towards the lip, or add a hummed note.

use super::breath::{Breath, PHASE, Ramp, SUPPLY, TECHNIQUE, gesture_rate};
use super::{air::Band, cone::Cone, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white, oscillator::sine, phase::Phasor};

/// Tenor saxophone in B flat, sounding A flat 2 to E5.
pub const ENTRY: Entry = Entry {
    id: "tenor-sax",
    name: "Tenor saxophone",
    sketch: true,
    source: "Reed valve, N. H. Fletcher (1999), section 6. Conical reed pressure, J. P. Dalmont, J. Gilbert and J. Kergomard (2000)",
    struck: false,
    pitches: &[103.83, 130.81, 164.81, 220.0, 261.63, 329.63, 440.0, 523.25, 659.26],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 54.0),
        Control::new("opening", "Reed opening", "%", [15.0, 85.0], 50.0),
        Control::new("lip", "Lower the jaw", "%", [0.0, 100.0], 0.0),
        Control::new("subtone", "Subtone", "%", [0.0, 100.0], 0.0),
        Control::new("growl", "Hum into the mouthpiece", "%", [0.0, 100.0], 0.0),
        Control::new("vibrato", "Jaw vibrato", "cent", [0.0, 35.0], 1.7),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Sax::new(rate, Size::Tenor)),
};

/// Soprano saxophone in B flat, sounding A flat 3 to E6.
pub const SOPRANO: Entry = Entry {
    id: "soprano-sax",
    name: "Soprano saxophone",
    pitches: &[207.65, 261.63, 329.63, 440.0, 523.25, 659.26, 880.0, 1046.5, 1318.51],
    make: |rate| Box::new(Sax::new(rate, Size::Soprano)),
    ..ENTRY
};

/// Alto saxophone in E flat, sounding D flat 3 to A5.
pub const ALTO: Entry = Entry {
    id: "alto-sax",
    name: "Alto saxophone",
    pitches: &[138.59, 164.81, 220.0, 261.63, 329.63, 440.0, 523.25, 659.26, 880.0],
    make: |rate| Box::new(Sax::new(rate, Size::Alto)),
    ..ENTRY
};

/// Baritone saxophone in E flat with a low A key, sounding C2 to A4.
pub const BARITONE: Entry = Entry {
    id: "baritone-sax",
    name: "Baritone saxophone",
    pitches: &[65.41, 82.41, 110.0, 146.83, 196.0, 261.63, 329.63, 392.0, 440.0],
    make: |rate| {
        Box::new(Baritone {
            sax: Sax::new(rate, Size::Baritone),
            response: LowRegister::new(rate),
        })
    },
    ..ENTRY
};

/// Length changes the register boundaries, the resonances around
/// the bell and the amount of air the mouthpiece lets through.
#[derive(Clone, Copy)]
enum Size {
    Soprano,
    Alto,
    Tenor,
    Baritone,
}

/// Contributions of the mouthpiece, bore and bell at this pitch.
#[derive(Clone, Copy, Default)]
struct Colour {
    hz: f32,
    tip: f32,
    edge: f32,
    gain: f32,
    body: f32,
    bell: f32,
    direct: f32,
    bend: f32,
    air: f32,
    round: f32,
    leak: f32,
    dip: f32,
}

impl Colour {
    /// Move the weight between peaks as the air column shortens.
    /// These are broad fits to the recordings in the conical reed study.
    fn at(size: Size, hz: f32) -> Self {
        let low = match size {
            Size::Soprano => 207.65,
            Size::Alto => 138.59,
            Size::Tenor => 103.83,
            Size::Baritone => 65.41,
        };
        let key = hz / low;
        let upper = ((key - 2.2) * 0.63).clamp(0.0, 1.0);
        let short = ((key - 4.1) * 0.7).clamp(0.0, 1.0);
        let long = ((1.56 - key) * 4.0).clamp(0.0, 1.0);
        // Times for the missing part of the cone and for the edge of
        // the pulse are in seconds. The modal weights are relative.
        let mut colour = match size {
            Size::Soprano => Self {
                round: (4.5 - 2.0 * (key - 1.0)) * long,
                tip: 0.00072 * (1.0 - 0.65 * upper) + 0.00009 * long,
                edge: 0.00043 - 0.00024 * upper,
                gain: 0.88 - 0.25 * long + 0.78 * upper + 0.68 * short,
                body: 1.15,
                bell: 0.19 + 0.11 * short,
                direct: 0.24,
                air: 0.149,
                leak: 0.026,
                ..Self::default()
            },
            Size::Alto => Self {
                round: 0.6 * long + 1.05 * short,
                tip: 0.00105 * (1.0 - 0.67 * upper) - 0.0004 * long,
                edge: 0.00040 - 0.00014 * upper,
                gain: 1.09 + 0.75 * upper + 0.15 * short + 0.29 * long,
                body: 0.87,
                bell: 0.23 + (0.23 * upper + 0.11 * long),
                direct: 0.45,
                air: 0.158,
                leak: 0.043,
                ..Self::default()
            },
            Size::Tenor => {
                // In the tenor takes, C3 and E4 have a clear fundamental.
                // Near C4 it gives way to the second except under pressure.
                let low = (1.0 - (key - 1.25).abs() * 5.0).max(0.0);
                let middle = (1.0 - (key - 3.13).abs() * 1.14).max(0.0);
                let dip = (1.0 - (key - 2.52).abs() * 2.2).max(0.0);
                Self {
                    round: 1.7 * long + 4.1 * low + 1.7 * middle + 0.86 * short,
                    tip: 0.00112 * (1.0 - 0.70 * upper) + 0.00024 * middle,
                    edge: 0.00067 - 0.00038 * upper,
                    gain: 0.92 + 1.13 * upper - 0.16 * short - 0.70 * middle + 0.29 * dip,
                    body: 1.13,
                    bell: 0.105 + 1.08 * short,
                    direct: 0.20,
                    air: 0.102,
                    leak: 0.021,
                    dip,
                    ..Self::default()
                }
            }
            Size::Baritone => {
                let low_middle = (1.0 - (key - 1.41).abs() * 2.3).max(0.0);
                let tip = 0.000395 - 0.000282 * low_middle + 0.00017 * upper;
                Self {
                    tip,
                    edge: 0.000207,
                    gain: 1.40 + 0.31 * short + 0.067 * low_middle,
                    body: 1.10,
                    bell: 0.055 + 0.345 * low_middle + 0.077 * upper,
                    direct: 0.486 + 0.412 * low_middle,
                    air: 0.14 + 0.36 * (key - 1.0).clamp(0.0, 0.44),
                    leak: 0.005,
                    ..Self::default()
                }
            }
        };
        colour.hz = hz;
        colour.gain = colour.gain * 0.43 / (0.6 + key * 0.38);
        colour.body *= 1.0 - 0.48 * upper;
        colour.direct += 0.12 * upper;
        colour.bend = 0.031 + 0.060 * upper + 0.05 * short;
        colour
    }
}

/// The vibrato of the jaw builds up after the attack.
struct Jaw {
    phase: Phasor,
    step: f64,
}

impl Jaw {
    /// The baritone takes slower updates and interpolates between them.
    fn new(rate: f32) -> Self {
        Self {
            phase: Phasor::new(),
            step: Phasor::step_for(5.2, rate),
        }
    }

    /// Depth in cents. A short note ends before the jaw starts to move.
    #[inline]
    fn tick(&mut self, depth: f32, age: f32) -> f32 {
        sine(self.phase.tick(self.step)) * depth * (age * 3.5 - 0.43).clamp(0.0, 1.0)
    }
}

/// On the baritone the low notes have a strong band near 700 Hz.
/// Its level can change independently of the fundamental.
struct LowRegister {
    radiation: Band,
    cushion: f32,
    lag: f32,
    motion: Ramp<5>,
}

impl LowRegister {
    /// Let the player's lower lip follow a change of pressure in 100 ms.
    fn new(rate: f32) -> Self {
        Self {
            radiation: Band::new(rate, 2560.0, 0.88),
            cushion: 0.0,
            lag: per_sample(0.1, gesture_rate(rate)),
            motion: Ramp::new([0.0, 1.0, 1.0, -0.09, 0.0]),
        }
    }

    /// Return pitch change, bell strength, overall level and the share
    /// of the low end, then the amount the player has eased off.
    /// A stronger breath raises the lowest notes.
    /// Further up, the player relaxes the jaw and pitch falls a little.
    #[inline]
    fn tick(&mut self, jaw: &mut Jaw, age: f32, depth: f32, drift: f32, support: f32, colour: &Colour) -> [f32; 5] {
        // The lip follows the quick steering of the reed with a lag.
        // The player also relaxes the jaw as the long note dies away.
        self.motion.tick(|| {
            self.cushion = flushed(self.cushion + self.lag * (drift - self.cushion));
            // As the initial push ends, the high harmonics in the
            // direct sound fade sooner than the body resonance.
            let ease = (0.94 - support).max(0.0);
            let relaxation = ((colour.hz - 73.0) * 0.082).clamp(0.0, 1.0);
            [
                (0.0012 - 0.00305 * relaxation) * (drift - 3.0 * (1.0 - support)) - 0.0005776 * jaw.tick(depth, age),
                (1.0 + 1.5 * (self.cushion - drift) - 0.44 * drift + 0.34 * (1.0 - support) + 0.84 * ease).max(0.0),
                1.0 + colour.air * drift,
                -0.09 + colour.direct * (1.5 * ease - 0.115 * drift),
                ease,
            ]
        })
    }
}

/// A player can hum a second pitch into the mouthpiece. This changes
/// the flow through the reed even when the keys stay still.
struct Sax {
    size: Size,
    breath: Breath,
    cone: Cone,
    colour: Colour,
    body: Band,
    bell: Band,
    jaw: Jaw,
    voice: Phasor,
    voice_step: f64,
    seed: u32,
    wind: f32,
    flow: f32,
    settling: f32,
    rise: f32,
    level: f32,
}

impl Sax {
    /// The baritone spends a breath fastest. The player hums near D3.
    fn new(rate: f32, size: Size) -> Self {
        let (resonance, quality, peak, bell_q, flow) = match size {
            Size::Soprano => (813.0, 2.4, 2280.0, 1.7, 0.8),
            Size::Alto => (425.0, 1.2, 1470.0, 1.7, 1.0),
            Size::Tenor => (457.0, 2.6, 1510.0, 1.7, 1.17),
            Size::Baritone => (285.0, 2.3, 700.0, 5.45, 1.31),
        };
        let (breath, settling) = match size {
            Size::Soprano => (Breath::with_release(rate, 0.080).with_motion(2.25, 0.70), 0.20),
            Size::Alto => (Breath::with_release(rate, 0.095).with_motion(2.25, 0.75), 0.26),
            Size::Tenor => (Breath::with_release(rate, 0.072).with_motion(2.25, 0.60), 0.19),
            Size::Baritone => (Breath::with_release(rate, 0.165).with_motion(3.25, 0.36), 0.3),
        };
        let jaw_rate = if matches!(size, Size::Baritone) {
            gesture_rate(rate)
        } else {
            rate
        };
        Self {
            size,
            breath,
            settling,
            cone: Cone::new(rate),
            colour: Colour::default(),
            body: Band::new(rate, resonance, quality),
            bell: Band::new(rate, peak, bell_q),
            jaw: Jaw::new(jaw_rate),
            voice: Phasor::new(),
            voice_step: Phasor::step_for(143.0, rate),
            seed: 77_145,
            wind: (rate / 48000.0).sqrt(),
            flow,
            rise: per_sample(0.047 * flow, rate),
            level: 0.0,
        }
    }

    /// The baritone adds a slow response to pressure and rounds the
    /// upper end of the pulse. Only its players carry those filters.
    #[inline(always)]
    fn play(&mut self, play: &Play<'_>, mut response: Option<&mut LowRegister>) -> f32 {
        let [
            breath,
            opening,
            lip,
            subtone,
            growl,
            vibrato,
            technique,
            supply,
            phase,
            seed,
        ] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (77_145 ^ mix).max(1);
        }
        let opening = share(opening) - 0.50;
        let sub = share(subtone);
        self.breath.tick(
            play,
            share(breath),
            self.flow * (1.0 + opening - 0.26 * sub),
            [technique, supply, phase],
        );
        let hz = self.breath.hz;
        if self.colour.hz != hz {
            self.colour = Colour::at(self.size, hz);
        }
        let mut c = self.colour;
        let drift = self.breath.aim(play);
        let closing = 1.0 + 0.23 * opening;
        let pressure = self.breath.pressure / closing;
        let headroom = 1.0 - self.breath.held_pressure / closing;
        let drive = (pressure - 0.30 + 0.05 * opening).min(headroom * 1.5).min(0.32);
        let loud = ((pressure - 0.41) * 7.0).clamp(0.0, 1.0);
        // A shorter air column allows a deeper fall. Small vibrato
        // excursions use the slope of 2^(cents/1200) at zero.
        let support = self.breath.support(self.settling);
        let (pitch, flare, level, focus) = if let Some(low) = &mut response {
            let [bend, flare, level, focus, ease] =
                low.tick(&mut self.jaw, self.breath.age(), vibrato, drift, support, &c);
            c.direct *= 1.0 - 1.7 * ease;
            c.body *= 1.0 + 0.8 * ease;
            (hz * (1.0 - share(lip) * c.bend + bend), flare, level, focus)
        } else {
            let jaw = self.jaw.tick(vibrato, self.breath.age());
            let pitch = hz * (1.0 - share(lip) * c.bend - 0.0005776 * jaw + 0.0014 * drift);
            (pitch, 1.0, 1.0 + c.air * drift, 0.0)
        };
        let tip = c.tip * (1.0 + 0.12 * opening + 0.18 * sub - 0.21 * c.dip * (loud - 0.03));
        let edge = c.edge * (1.0 - 0.58 * loud + 0.61 * sub - 0.25 * opening);
        let wave = self.cone.speak(
            pitch,
            drive,
            tip,
            edge,
            0.0,
            c.round + sub * 2.2 + c.dip * (loud * 4.25 - 4.1).max(-1.5),
        );
        // Give the hum its own pitch. Bring it in gradually so the
        // sidebands do not drown the played pitch halfway up the control.
        let hum = if growl > 0.0 {
            share(growl).powi(2) * sine(self.voice.tick(self.voice_step * (1.0 + 0.055 * f64::from(drift))))
        } else {
            0.0
        };
        let reed = wave * (1.0 + 0.31 * hum);
        let hiss = next_white(&mut self.seed) * self.wind * pressure * (headroom * 8.0).clamp(0.0, 1.0);
        // The extra air in a subtone comes through the resonances.
        // Mixing the same noise straight through made it brighter.
        let wind = hiss * (c.leak + 0.045 * sub);
        let sound = reed + 1.23 * wind;
        let body = self.body.with_base(sound, focus);
        let bell = self.bell.tick(reed + 1.82 * wind) * flare;
        // A firm tongue stroke can start even a long tube quickly.
        // Leave the slow rise for the soft technique and at low velocity.
        let rise = if response.is_some() && play.gate && !self.breath.easing_in() {
            (self.rise * (1.0 + 2.0 * play.velocity.powi(2))).min(1.0)
        } else {
            self.rise
        };
        let direct = if let Some(low) = response {
            low.radiation.below(reed + hiss * 0.045)
        } else {
            reed
        };
        let mix = c.body * body
            + (c.bell + c.dip * 0.16 * loud) * bell * (0.6 + 0.73 * loud) * (1.0 - 0.84 * sub)
            + c.direct * direct;
        self.level = flushed(self.level + rise * ((pressure * 3.0).min(1.0) * support - self.level));
        mix * c.gain * self.level * level * (1.0 - 0.62 * sub)
    }
}

impl Instrument for Sax {
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        self.play(play, None)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}

/// The long instrument needs a response of its own on the lowest notes.
struct Baritone {
    sax: Sax,
    response: LowRegister,
}

impl Instrument for Baritone {
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        self.sax.play(play, Some(&mut self.response))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
