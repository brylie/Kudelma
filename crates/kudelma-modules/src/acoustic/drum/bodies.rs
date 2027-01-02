//! Map the controls and a small seeded displacement to physical strokes.

use super::*;
use cymbals::Instrument as Metal;
use skins::Instrument as Skin;

/// One membrane. The low head follows the interval between Tune and Low tune.
#[derive(Clone, Copy)]
pub(super) struct Head {
    skin: skins::Skin,
    kind: Skin,
    rim: Option<skins::Rim>,
    pitch: f32,
    hz: f32,
    damp: f32,
}

impl Head {
    /// Start with the note of a zero pitch cable.
    pub(super) fn new(rate: f32, kind: Skin, rim: bool) -> Self {
        Self {
            skin: skins::Skin::new(rate, 1),
            kind,
            rim: rim.then(|| skins::Rim::new(rate, 1)),
            pitch: 0.0,
            hz: note(0.0, 0.0),
            damp: 0.0,
        }
    }

    /// Place, hardness and damping are chosen together for a hand stroke.
    fn touch(&self, p: &[f32]) -> (f32, f32, f32) {
        match self.kind {
            Skin::Djembe => match p[param_index!(DJEMBE, "stroke")].round() as u32 {
                0 => (0.98, 0.08, 0.0),
                1 => (0.36, 0.48, 0.0),
                _ => (0.12, 0.96, 0.0),
            },
            Skin::Macho | Skin::Hembra => {
                if p[param_index!(BONGO, "stroke")].round() as u32 % 2 == 1 {
                    (0.25, 0.87, 0.85)
                } else {
                    (0.44, 0.66, 0.0)
                }
            }
            Skin::Dayan => {
                if p[param_index!(TABLA, "stroke")].round() == 0.0 {
                    (0.13, 0.9, 0.0)
                } else {
                    (0.55, 0.57, 0.0)
                }
            }
            Skin::Bayan => {
                if p[param_index!(TABLA, "stroke")].round() == 2.0 {
                    (0.63, 0.45, 0.0)
                } else {
                    (0.72, 0.78, 1.0)
                }
            }
            _ if self.rim.is_some() => (
                (1.0 - p[param_index!(RIM, "hoop")]) * 0.14,
                self.kind.hardness_at(p[param_index!(RIM, "hardness")]),
                0.0,
            ),
            _ => (
                self.kind.place_at(p[param_index!(KICK, "position")]),
                self.kind.hardness_at(p[param_index!(KICK, "hardness")]),
                0.0,
            ),
        }
    }
}

impl Body for Head {
    fn second(&self, p: &[f32]) -> bool {
        p[param_index!(BONGO, "stroke")].round() >= 2.0
    }

    fn control(&self) -> Option<usize> {
        Some(kudelma_core::input_index!(KICK, "pitch"))
    }
    fn reseed(&mut self, seed: u32) {
        self.skin.reseed(seed);
        if let Some(rim) = &mut self.rim {
            rim.reseed(seed);
        }
    }
    fn attenuate(&mut self, gain: f32) {
        // Rim replaces the stick and its contact on every strike.
        self.skin.attenuate(gain);
    }
    fn silence(&mut self) {
        self.skin.silence();
        if let Some(rim) = &mut self.rim {
            rim.silence();
        }
        self.damp = 0.0;
        self.pitch = 0.0;
        self.hz = note(0.0, 0.0);
    }
    fn play(&mut self, p: &[f32], cable: Option<f32>, hit: Option<Stroke>) -> f32 {
        let octave = p[param_index!(KICK, "octave")].round();
        let hz = if let Some(value) = cable {
            let pitch = shifted(value, octave);
            if pitch != self.pitch {
                self.pitch = pitch;
                self.hz = note(pitch, self.hz)
            }
            self.hz
        } else {
            hz_shifted(p[TUNE], octave)
        };
        let hz = if matches!(self.kind, Skin::Hembra | Skin::Bayan) {
            let low = p[param_index!(BONGO, "low_tune")];
            if cable.is_some() {
                (hz * (low / p[TUNE])).clamp(8.0, 20000.0)
            } else {
                hz_shifted(low, octave)
            }
        } else {
            hz
        };
        let mut settings = skins::Settings::usual(self.kind, hz);
        if let Some(h) = hit {
            let (place, hard, damp) = self.touch(p);
            self.damp = damp;
            settings.place = (place + (h.place - 0.5)).clamp(0.0, 1.0);
            settings.hardness = (hard + (h.hardness - 0.5)).clamp(0.0, 1.0);
        }
        settings.drop = p[param_index!(KICK, "sweep")];
        settings.ring = p[param_index!(KICK, "ring")];
        settings.damp = self.damp.max(p[param_index!(KICK, "damp")]);
        if let Some(rim) = &mut self.rim {
            settings.snares = 0.0;
            if let Some(h) = hit {
                rim.strike(
                    h.velocity,
                    (p[param_index!(RIM, "hardness")] + h.hardness - 0.5).clamp(0.0, 1.0),
                    p[param_index!(RIM, "hoop")],
                );
            }
            return 0.52 * self.skin.tick(&settings, hit.map(|h| h.velocity)) + rim.tick();
        } else if self.kind == Skin::SnareDrum {
            settings.snares = p[param_index!(SNARE, "noise")];
            settings.tension = p[param_index!(SNARE, "tension")];
        }
        self.skin.tick(&settings, hit.map(|h| h.velocity))
    }
}

/// A pair of hats, a crash or a ride.
#[derive(Clone, Copy)]
pub(super) struct Plate {
    plate: cymbals::Cymbal,
    kind: Metal,
    reference: f32,
}

impl Plate {
    /// The reference in hertz scales every partial together.
    pub(super) fn new(rate: f32, kind: Metal, reference: f32) -> Self {
        Self {
            plate: cymbals::Cymbal::new(rate, 1),
            kind,
            reference,
        }
    }
}
impl Body for Plate {
    fn control(&self) -> Option<usize> {
        (self.kind == Metal::HiHat).then_some(kudelma_core::input_index!(HAT, "open"))
    }
    fn reseed(&mut self, seed: u32) {
        self.plate.reseed(seed);
    }
    fn attenuate(&mut self, gain: f32) {
        self.plate.attenuate(gain);
    }
    fn silence(&mut self) {
        self.plate.silence();
    }
    fn play(&mut self, p: &[f32], cable: Option<f32>, hit: Option<Stroke>) -> f32 {
        let mut settings = cymbals::Settings::usual(self.kind);
        settings.tune = p[TUNE] / self.reference;
        settings.place = (p[param_index!(HAT, "position")] + hit.map_or(0.0, |h| h.place - 0.5)).clamp(0.0, 1.0);
        let colour = match self.kind {
            Metal::HiHat => {
                settings.pedal = 1.0 - cable.map_or(p[param_index!(HAT, "open")], strength);
                0.5
            }
            Metal::Crash => p[param_index!(CRASH, "wash")],
            Metal::Ride => p[param_index!(RIDE, "bell")],
        };
        self.plate.tick_with_colour(&settings, hit.map(|h| h.velocity), colour)
    }
}

impl Body for clap::Clap {
    // A new clap replaces every pending contact and both noise levels.
    fn attenuate(&mut self, _gain: f32) {}
    fn reseed(&mut self, seed: u32) {
        self.reseed(seed);
    }
    fn silence(&mut self) {
        self.silence();
    }
    fn play(&mut self, p: &[f32], _: Option<f32>, hit: Option<Stroke>) -> f32 {
        if let Some(h) = hit {
            self.strike(clap::Strike {
                hz: p[TUNE],
                spacing: p[param_index!(CLAP, "spacing")],
                spread: p[param_index!(CLAP, "spread")],
                velocity: h.velocity,
            });
        }
        self.tick()
    }
}

/// A bell, block or pair of sticks. The kit supplies the seeded hand.
#[derive(Clone, Copy)]
pub(super) struct Struck {
    body: percussion::Body,
    voice: percussion::Voice,
}

impl Struck {
    /// One sounding body with its own one-shot envelope.
    pub(super) fn new(rate: f32, voice: percussion::Voice) -> Self {
        Self {
            body: percussion::Body::new(rate),
            voice,
        }
    }
}

impl Body for Struck {
    fn second(&self, p: &[f32]) -> bool {
        p[param_index!(AGOGO, "bell")] >= 0.5
    }
    fn reseed(&mut self, seed: u32) {
        self.body.reseed(seed);
    }
    fn attenuate(&mut self, gain: f32) {
        self.body.attenuate(gain);
    }
    fn silence(&mut self) {
        self.body.silence();
    }
    fn play(&mut self, p: &[f32], _: Option<f32>, hit: Option<Stroke>) -> f32 {
        use percussion::Voice;
        let mute = if self.voice == Voice::Cowbell {
            p[param_index!(COWBELL, "mute")]
        } else {
            0.0
        };
        if let Some(h) = hit {
            let voice = match self.voice {
                Voice::Claves if p[param_index!(CLAVES, "pair")] >= 0.5 => Voice::ClavesII,
                other => other,
            };
            let position = if voice == Voice::Woodblock {
                (p[param_index!(WOODBLOCK, "position")] + h.place - 0.5).clamp(0.0, 1.0)
            } else {
                0.5
            };
            self.body.strike(
                percussion::Strike {
                    voice,
                    hz: p[TUNE],
                    velocity: h.velocity,
                    hardness: (p[param_index!(AGOGO, "hardness")] + h.hardness - 0.5).clamp(0.0, 1.0),
                    position,
                },
                mute,
            );
        }
        self.body.tick(mute)
    }
}
