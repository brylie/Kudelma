//! A single reed on a widening bore. The mouth can release the
//! reed, draw it in towards the lip, or add a hummed note.
//! The pressure follows Fletcher (1999), section 6 and the pulse
//! on a cone follows Dalmont, Gilbert and Kergomard (2000).

mod player;

use super::Play;
use super::breath::{Breath, gesture_rate};
use super::embouchure::Embouchure;
use super::{
    air::{Band, Vibration, ease},
    cone::Cone,
    per_sample,
};
use crate::filter::svf::{Coefficients, Svf};
use crate::{
    filter::{flushed, prewarp},
    noise::next_white,
    oscillator::sine,
    phase::Phasor,
};
use player::{Gesture, Note};

/// Settings of a conical single reed. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.1. At the normal opening the stationary reed closes at 1.
    pub pressure: f32,
    /// Opening of the reed at rest, 0.15 to 0.85.
    pub reed_opening: f32,
    /// Let the lip fall and lower the pitch, 0 to 1.
    pub jaw_drop: f32,
    /// Cushion the reed and let more air through, 0 to 1.
    pub subtone: f32,
    /// Amount of hum in the mouthpiece, 0 to 1.
    pub growl: f32,
    /// Depth in cents of the deliberate jaw movement, 0 to 35.
    pub jaw_vibrato: f32,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: 0.54,
            reed_opening: 0.5,
            jaw_drop: 0.0,
            subtone: 0.0,
            growl: 0.0,
            jaw_vibrato: 0.0,
        }
    }
}

impl Settings {
    /// Pressure that closes the reed at this opening.
    #[inline]
    pub fn closing(&self) -> f32 {
        1.0 + 0.23 * (self.reed_opening - 0.50)
    }

    /// Fraction of closing pressure at which the reed starts to oscillate.
    #[inline]
    pub fn threshold(&self) -> f32 {
        -self.excess(0.0)
    }

    /// Pressure above the onset of oscillation. The opening is measured
    /// relative to the resting gap of the reference player.
    #[inline]
    fn excess(&self, pressure: f32) -> f32 {
        pressure - 0.30 + 0.05 * (self.reed_opening - 0.50)
    }

    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.1).contains(&self.pressure));
        debug_assert!((0.15..=0.85).contains(&self.reed_opening));
        debug_assert!((0.0..=1.0).contains(&self.jaw_drop));
        debug_assert!((0.0..=1.0).contains(&self.subtone));
        debug_assert!((0.0..=1.0).contains(&self.growl));
        debug_assert!((0.0..=35.0).contains(&self.jaw_vibrato));
    }
}

/// Length changes the register boundaries, the resonances around
/// the bell and the amount of air the mouthpiece lets through.
#[derive(Debug, Clone, Copy)]
enum Size {
    Soprano,
    Alto,
    Tenor,
    Baritone,
}

impl Size {
    /// Relative pitch with the longest tube as the unit.
    fn ratio(self, hz: f32) -> f32 {
        hz / match self {
            Self::Soprano => 207.65,
            Self::Alto => 138.59,
            Self::Tenor => 103.83,
            Self::Baritone => 65.41,
        }
    }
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

    round: f32,
    leak: f32,
    dip: f32,
}

impl Colour {
    /// Move the weight between peaks as the air column shortens.
    /// These are broad fits to the recordings in the conical reed study.
    fn at(size: Size, hz: f32) -> Self {
        let key = size.ratio(hz);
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
#[derive(Debug, Clone, Copy)]
struct Jaw {
    phase: Phasor,
    step: f64,
}

impl Jaw {
    /// Keep a separate clock for the vibrato the player asks for.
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
#[derive(Debug, Clone, Copy)]
struct LowRegister {
    radiation: Band,
    cushion: f32,
    lag: f32,
}

impl LowRegister {
    /// Centre and sharpness of the peak around the seventh harmonic of G2.
    const PEAK: f32 = 700.0;
    const Q: f32 = 5.45;

    /// Let the player's lower lip follow a change of pressure in 100 ms.
    fn new(rate: f32) -> Self {
        Self {
            radiation: Band::new(rate, 2560.0, 0.88),
            cushion: 0.0,
            lag: per_sample(0.1, gesture_rate(rate)),
        }
    }

    /// Change the direct path and return the change in pitch,
    /// bell strength and the share of the low end.
    #[inline]
    fn tick(&mut self, drift: f32, support: f32, colour: &mut Colour) -> (f32, f32, f32) {
        // The lip follows the quick steering of the reed with a lag.
        // The player also relaxes the jaw as the long note dies away.
        self.cushion = flushed(self.cushion + self.lag * (drift - self.cushion));
        // As the initial push ends, the high harmonics in the
        // direct sound fade sooner than the body resonance.
        let ease = (0.94 - support).max(0.0);
        let relaxation = ((colour.hz - 73.0) * 0.082).clamp(0.0, 1.0);
        let base = -0.09 + colour.direct * (1.5 * ease - 0.115 * drift);
        colour.direct *= 1.0 - 1.7 * ease;
        colour.body *= 1.0 + 0.8 * ease;
        (
            (0.0012 - 0.00305 * relaxation) * (drift - 3.8 * (1.0 - support)),
            (1.0 + 1.5 * (self.cushion - drift) - 0.44 * drift + 0.34 * (1.0 - support) + 0.84 * ease).max(0.0),
            base,
        )
    }
}

/// One sample of the breath, with the current reed and tube settings.
/// The filters continue ringing when the player releases the reed.
struct Excitation {
    drive: f32,
    pressure: f32,
    headroom: f32,
    growl: f32,
    drift: f32,
    shape: [f32; 17],
}

/// A player can hum a second pitch into the mouthpiece. This changes
/// the flow through the reed even when the keys stay still.
#[derive(Debug, Clone, Copy)]
struct Sax {
    size: Size,
    breath: Breath,
    cone: Cone,
    ringing: Vibration,
    mouth: Embouchure<17>,
    rate: f32,
    tract: Svf,
    body: Svf,
    centre: f32,
    damping: f32,
    bell: Svf,
    bell_setting: Coefficients,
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
            Size::Baritone => (285.0, 2.3, LowRegister::PEAK, LowRegister::Q, 1.31),
        };
        let (breath, settling) = match size {
            Size::Soprano => (Breath::with_release(rate, 0.080).with_motion(1.22, 0.7), 0.088),
            Size::Alto => (Breath::with_release(rate, 0.095).with_motion(1.15, 0.59), 0.151),
            Size::Tenor => (Breath::with_release(rate, 0.072).with_motion(1.11, 0.63), 0.076),
            Size::Baritone => (Breath::with_release(rate, 0.165).with_motion(2.29, 0.46), 0.19),
        };
        let salt = match size {
            Size::Soprano => 521_857,
            Size::Alto => 129_155,
            Size::Tenor => 431_093,
            Size::Baritone => 170_393,
        };
        Self {
            size,
            breath,
            settling,
            cone: Cone::new(rate),
            ringing: match size {
                Size::Soprano => Vibration::new(rate, 0.006, 0.042),
                Size::Alto => Vibration::new(rate, 0.009, 0.057),
                Size::Tenor => Vibration::new(rate, 0.012, 0.069),
                Size::Baritone => Vibration::new(rate, 0.015, 0.090),
            },
            mouth: Embouchure::new(
                rate,
                salt,
                [
                    1.0,
                    0.0004,
                    0.00025,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.1,
                    0.,
                    0.,
                    0.05,
                    // Only the baritone moves the bell peak. The other
                    // three keep their fixed coefficients.
                    if matches!(size, Size::Baritone) {
                        prewarp(LowRegister::PEAK, rate)
                    } else {
                        0.0
                    },
                ],
            ),
            rate,
            tract: Svf::new(),
            body: Svf::new(),
            centre: resonance,
            damping: 1.0 / quality,
            bell: Svf::new(),
            bell_setting: Coefficients::new(peak.min(0.45 * rate), 1.0 / bell_q, rate),
            jaw: Jaw::new(gesture_rate(rate)),
            voice: Phasor::new(),
            voice_step: Phasor::step_for(143.0, rate),
            seed: 77_145,
            wind: (rate / 48000.0).sqrt(),
            flow,
            rise: per_sample(0.027 * flow, rate),
            level: 0.0,
        }
    }

    /// Read the player's controls, update the air supply and let
    /// the moving embouchure shape the next pulse.
    // Keep the 17 interpolated values in the caller. Copying them
    // through a separate call costs time on a full chord.
    #[inline(always)]
    fn excite(&mut self, settings: &Settings, play: &Play, response: Option<&mut LowRegister>) -> Excitation {
        settings.check();
        let Settings {
            pressure: breath,
            reed_opening: opening,
            jaw_drop: lip,
            subtone: sub,
            growl,
            jaw_vibrato: vibrato,
        } = *settings;
        let mix = self.breath.stream(play);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.seed = (77_145 ^ mix).max(1);
        }
        let opening = opening - 0.50;
        self.breath.tick(play, breath, self.flow * (1.0 + opening - 0.26 * sub));
        let drift = self.breath.aim(play);
        let closing = settings.closing();
        let pressure = self.breath.pressure / closing;
        let headroom = 1.0 - self.breath.held_pressure / closing;
        // A moving reed admits a little more air above the knee.
        // Keep the fall to zero as the reed closes on the lay.
        let drive = ease(settings.excess(pressure), 0.23, 0.122).min(headroom * 3.64);
        let age = self.breath.age();
        let shape = self.mouth.tick_with_speed(|focus, tension, jaw, grain, focus_speed| {
            let loud = ease(((pressure - 0.41) * 7.0).max(0.0), 0.902, 0.131);
            let normal = 0.54 * Breath::strength(play.velocity);
            let (front, body) = self.ringing.tick(self.cone.energy());
            let note = Note {
                push: (pressure - normal).clamp(-0.15, 0.43),
                load: body - (normal - 0.30),
                filling: (body / drive.max(0.10)).clamp(0.0, 1.0),
                surge: front - body,
                size: self.size,
                rate: self.rate,
                centre: self.centre,
                breath: &self.breath,
                velocity: play.velocity,
                loud,
                opening,
                lip,
                sub,
                drift,
                focus_speed,
            };
            note.shape(
                Gesture {
                    focus,
                    tension,
                    jaw,
                    grain,
                },
                self.jaw.tick(vibrato, age),
                response,
            )
        });
        Excitation {
            drive,
            pressure,
            headroom,
            growl,
            drift,
            shape,
        }
    }

    /// The baritone adds a slow response to pressure and rounds the
    /// upper end of the pulse. Only its players carry those filters.
    #[inline(always)]
    fn play(&mut self, settings: &Settings, play: &Play, mut response: Option<&mut LowRegister>) -> f32 {
        let Excitation {
            drive,
            pressure,
            headroom,
            growl,
            drift,
            shape,
        } = self.excite(settings, play, response.as_deref_mut());
        let hz = self.breath.hz;
        let support = self.breath.support(self.settling);
        let [
            bend,
            tip,
            edge,
            round,
            leak,
            body_gain,
            bell_gain,
            direct_gain,
            base,
            gain,
            second,
            turbulence,
            warp,
            tract_gain,
            slope,
            centre,
            bell_peak,
        ] = shape;
        let wave = self
            .cone
            .speak(hz * bend, drive, tip, edge, 0.0, [round, slope, second]);
        // Give the hum its own pitch. Bring it in gradually so the
        // sidebands do not drown the played pitch halfway up the control.
        let hum = if growl > 0.0 {
            growl.powi(2) * sine(self.voice.tick(self.voice_step * (1.0 + 0.055 * f64::from(drift))))
        } else {
            0.0
        };
        let reed = wave * (1.0 + 0.31 * hum);
        let hiss = next_white(&mut self.seed) * self.wind * pressure * (headroom * 8.0).clamp(0.0, 1.0);
        // The extra air in a subtone comes through the resonances.
        // A small unfiltered share gives the normal attack its air.
        let wind = hiss * leak * turbulence;
        let sound = reed + 1.23 * wind;
        let bore = self.body.tick(sound, Coefficients::from_gain(centre, self.damping));
        self.body.flush();
        let body = bore.band + base * bore.low;
        let setting = if response.is_some() {
            Coefficients::from_gain(bell_peak, 1.0 / LowRegister::Q)
        } else {
            self.bell_setting
        };
        let bell = self.bell.tick(reed + 1.82 * wind, setting).band;
        self.bell.flush();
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
        let colour = self.tract.tick(reed, Coefficients::from_gain(warp, 1.0 / 5.15)).band;
        self.tract.flush();
        // A little air can pass straight through the gap on an
        // open reed. The cushioned subtone favours the bore.
        let stream = match self.size {
            Size::Soprano => 0.141,
            Size::Alto => 0.060,
            Size::Tenor => 0.178,
            Size::Baritone => 0.0,
        };
        let mix = stream * wind + body_gain * body + bell_gain * bell + direct_gain * direct + tract_gain * colour;
        self.level = flushed(self.level + rise * ((pressure * 3.0).min(1.0) * support - self.level));
        mix * gain * self.level
    }
}

/// These three sizes share the reed mechanics. Each fixes its own
/// bore and air supply on construction. Only the baritone needs
/// extra filters for the low register.
macro_rules! saxophone {
    ($size:ident, $description:literal) => {
        #[doc = $description]
        #[derive(Debug, Clone, Copy)]
        pub struct $size {
            sax: Sax,
        }

        impl $size {
            /// Prepare one quiet player at the sample rate in Hz.
            #[inline]
            pub fn new(rate: f32) -> Self {
                Self {
                    sax: Sax::new(rate, Size::$size),
                }
            }

            pipe_state!(sax);

            /// Play one sample with the current jaw, reed and air settings.
            #[inline]
            pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
                self.sax.play(settings, play, None)
            }
        }
    };
}

saxophone!(
    Soprano,
    "A B flat soprano saxophone. The jaw bends the upper notes further."
);
saxophone!(
    Alto,
    "An E flat alto saxophone. Cushioning the reed brings out a subtone."
);
saxophone!(
    Tenor,
    "A B flat tenor saxophone. A growl adds the player's voice to the reed."
);

/// An E flat baritone saxophone with a low A key and a slow lip response.
#[derive(Debug, Clone, Copy)]
pub struct Baritone {
    sax: Sax,
    response: LowRegister,
}

impl Baritone {
    /// Prepare one quiet player at the sample rate in Hz.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            sax: Sax::new(rate, Size::Baritone),
            response: LowRegister::new(rate),
        }
    }

    pipe_state!(sax);

    /// Play one sample, including the low register's moving bell resonance.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
        self.sax.play(settings, play, Some(&mut self.response))
    }
}
