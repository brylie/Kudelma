//! Changing the colour and pitch of a note on a cylindrical reed.
//! Only the interpolation between these readings runs on the bore clock.

use super::{Reed, Size};
use crate::instrument::Play;
use crate::sketch::{breath::Breath, embouchure::settling, share};
use kudelma_dsp::filter::flushed;

/// The balance of the radiated sound at one fingering. The two
/// sizes have different registers and cuts at the low end.
struct Register {
    upper: f32,
    gain: f32,
    edge: f32,
    spread: f32,
    returning: f32,
    pair: f32,
    prompt: f32,
    air: f32,
}

impl Register {
    /// Smooth fits to the Iowa notes in the clarinet study, 2026-12-28.
    /// These change with pitch, even during a slur.
    fn at(size: Size, hz: f32) -> Self {
        match size {
            Size::Standard => {
                let upper = ((hz - 365.0) / 80.0).clamp(0.0, 1.0);
                Self {
                    upper,
                    gain: 0.276 * (1.0 + 0.115 * upper),
                    edge: 5.58 + 0.77 * upper,
                    spread: 0.41,
                    returning: 0.45 + 0.93 * upper,
                    pair: -0.151 * (1.0 - 0.90 * upper),
                    prompt: 1.0,
                    air: 1.45,
                }
            }
            Size::Bass => {
                let upper = ((hz - 195.0) / 65.0).clamp(0.0, 1.0);
                let top = ((hz - 384.0) / 52.0).clamp(0.0, 1.0);
                let middle = upper * (1.0 - top);
                let level = 0.145 + 0.144 * (108.0 / hz).min(1.7).powi(2);
                let gain = level * (1.0 - 0.48 * upper + 0.208 * top);
                Self {
                    upper,
                    gain,
                    // The air heard at the gap depends less on the
                    // length of the bore than the note from the bell.
                    air: (1.2 - 0.16 * upper) / (0.20 + 0.79 * gain + 0.027 * upper),
                    edge: 11.15 + 2.90 * upper + 1.9 * top,
                    spread: 0.30 + 0.05 * top,
                    returning: 0.65 - 0.04 * middle + 0.236 * top,
                    pair: 0.329 * middle - 0.29 * top,
                    prompt: ((hz - 120.0) / 130.0).clamp(0.0, 1.0),
                }
            }
        }
    }
}

/// How far the player is through a note. Strength follows pressure.
/// A firm tongue stroke and a long note have separate effects.
struct Phrase<const BASS: bool> {
    age: f32,
    spent: f32,
    strong: f32,
    shape: f32,
    start: f32,
    strength: f32,
}

impl<const BASS: bool> Phrase<BASS> {
    /// Take one reading at the slower rate of the lips and jaw.
    fn read(breath: &Breath, velocity: f32) -> Self {
        let age = breath.age();
        // A strong clarinet note grows brighter over a breath.
        // On the bass the upper part of the note recedes.
        let spent = 1.0 - breath.support(1.0);
        let strong = ((velocity - 0.64) * 2.8).clamp(0.0, 1.0);
        let shape = if BASS {
            0.39 - spent
        } else {
            (spent - 0.34) * (0.37 + 0.63 * strong)
        };
        let start = settling(age, 0.02, if BASS { 0.19 } else { 0.112 });
        let push = ((breath.pressure - 0.407) * 19.0).clamp(0.0, 1.0);
        let strength = push * push * (3.0 - 2.0 * push);

        Self {
            age,
            spent,
            strong,
            shape,
            start,
            strength,
        }
    }

    /// The player steers pitch independently of the bore's length.
    fn bend(&self, velocity: f32, focus: f32, tension: f32, jaw: f32, grain: f32) -> f32 {
        let Self { age, shape, start, .. } = *self;
        let rest = 1.0 - 0.65 * start;
        let fit = 0.00105 * focus + 0.000235 * tension + 0.00049 * jaw + 0.00008 * grain;
        // The low notes of the bass take longer to settle.
        // After a short sharp start, approach from below.
        let lean = if BASS {
            0.004 * start - 0.0013 * shape + 0.00065 * (age - 1.0)
        } else {
            -0.003 * start
        };
        let flex = if BASS {
            0.00076 * focus + 0.00032 * tension + 0.000455 * jaw
        } else {
            fit * (0.99 + 0.46 * velocity)
        };
        1.0 + lean + rest * flex
    }

    /// Leave space for the bell and the harder attacks.
    fn level(&self, register: &Register, breath: &Breath, velocity: f32, colour: f32, colour_change: f32) -> f32 {
        let Self {
            age,
            spent,
            shape,
            strength,
            ..
        } = *self;
        let hz = breath.hz;
        let pressure = breath.pressure;
        let target = if BASS {
            (0.81 - 0.063 * register.prompt) * (0.34 + 0.66 * strength)
        } else {
            0.635 * strength
        };
        // Give the tongue time to open a deep bass note.
        // On a short bore this is closer to a clarinet attack.
        let attack = if BASS {
            settling(age, 0.104 - 0.09 * register.prompt, 0.316 - 0.204 * register.prompt)
        } else {
            settling(age, 0.014, 0.077)
        };
        let gentle = ((0.60 - velocity) * 2.85).clamp(0.0, 1.0);
        let sustain = if BASS {
            1.0
        } else {
            1.0 - 0.076 * shape * strength - 0.27 * gentle * spent * spent
        };
        register.gain
            * (1.0 - 0.24 * strength * colour_change)
            * sustain
            * (1.0 - target * attack)
            * (1.0 + 0.75 * register.upper)
            / (0.87 + hz * 0.00058 + 1.8 * (pressure - 0.52).max(0.0) + 0.95 * (colour - 0.5).max(0.0))
    }
}

impl<const BASS: bool> Reed<BASS> {
    /// Set the opening, the reflection and the air escaping the gap.
    /// The player moves much more slowly than a cycle of the reed.
    #[inline(always)]
    pub(super) fn adjust(&mut self, play: &Play<'_>, gap: f32, noise: f32, colour: f32, drift: f32) -> [f32; 12] {
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        self.mouth.tick(|focus, tension, jaw, grain| {
            let register = Register::at(Self::SIZE, hz);
            if BASS {
                self.reach = 1.0 - ((hz - 100.0) / 90.0).clamp(0.0, 1.0);
                self.short = ((hz - 95.0) / 118.0).clamp(0.0, 1.0);
                self.vent = 0.515 * (1.0 - self.short);
                self.upper_bell = ((hz - 380.0) / 55.0).clamp(0.0, 1.0);
            } else {
                self.vent = 0.224;
            }
            let note = Phrase::<BASS>::read(&self.breath, play.velocity);
            let Phrase {
                spent,
                strong,
                shape,
                start,
                strength,
                ..
            } = note;
            self.bend = note.bend(play.velocity, focus, tension, jaw, grain);
            // The lip can close the reed altogether. A small change
            // in the effective opening acts inside the feedback loop.
            let gap = gap * (1.0 + 0.012 * jaw - 0.0045 * tension + 0.003 * grain);
            let width = gap * ((1.0 - self.breath.held_pressure) * 12.0).clamp(0.0, 1.0);
            // At playing pressure a wider jet uses up more of
            // the pressure before the reed. Without this loss
            // strong notes can alternate from cycle to cycle.
            self.load = 0.076 * width * ((pressure - 0.41) * 17.0).clamp(0.0, 1.0);
            // Keep the reflection broad for a quiet note. Let the
            // upper register speak first, then round the tone.
            let spread = (0.81 - 0.24 * start * register.upper) * (1.0 - strength)
                + register.spread * register.upper * strength * 0.88;
            let dull = (spread + 0.083 * start * strength - strength * (0.027 * focus + 0.021 * jaw + 0.009 * tension))
                .clamp(0.0, 1.0);

            // The colour of the bore changes with lip tension. The
            // pulse near the reed depends more on the moving jaw.
            let force = if BASS {
                0.43
            } else {
                0.33 + 0.11 * strength + 0.20 * strong
            };
            let depth = if BASS { 0.164 } else { 0.37 };
            let colour_change = 0.062 * focus + 0.024 * tension + 0.017 * grain;
            let lift = 1.0 + depth * shape - 0.18 * start + force * colour_change;
            let tint = colour * (1.55 + register.edge * strength - 1.6 * register.upper) * lift;
            let flow = if BASS {
                (0.16 + 0.412 * play.velocity) * (0.25 + 0.75 * strength) * (1.0 + 0.2 * register.upper)
            } else {
                0.29 + 0.47 * play.velocity
            };
            let air = width * pressure * share(noise) * self.level * register.air * flow * (1.0 + 0.14 * grain);
            // The first puff comes through before the long tube
            // fills. Let it grow more slowly as Noise rises. The
            // factor including the control is n / (n + 0.05).
            let air = if BASS {
                let puff = (12.4 + 8.0 * register.prompt) * settling(note.age, 0.044, 0.145);
                air * (1.0 + 0.12 * puff / (0.05 + share(noise)))
            } else {
                air
            };
            let emphasis = if BASS { 0.27 } else { 0.88 };
            let opening = if BASS { 0.032 } else { 0.047 + 0.032 * strong };
            let bite = colour
                * strength
                * (1.0 + emphasis * shape + opening * jaw - 0.06 * focus - 0.013 * tension + 0.015 * grain)
                * (1.0 - 0.44 * start);
            let drive = 1.0 + 0.051 * jaw + 0.077 * focus + 0.025 * grain - 0.069 * drift;
            let level = note.level(&register, &self.breath, play.velocity, colour, colour_change);
            // A small share of the flow reaches the ear separately.
            // Change the mix without changing the bore's feedback.
            let movement =
                0.041 * jaw + 0.072 * focus + 0.015 * tension + 0.011 * grain + 0.018 * drift + 0.167 * (0.5 - spent);
            let escape = if BASS {
                -0.168 + 0.21 * register.upper + movement
            } else {
                (1.0 - register.upper) * (-0.18 + 0.042 * strength) + movement
            };
            let pair = if BASS {
                register.pair - 0.173 * (1.0 - register.upper) + 0.113 * (spent - 0.5)
            } else {
                register.pair * (0.33 + 1.68 * bite - 0.13 * drift)
            };
            // The bass takes longer to fill, especially down low.
            let support = if BASS {
                let target = (pressure * 3.0).min(1.0) * self.breath.support(0.19);
                self.fill = flushed(self.fill + self.rise * (target - self.fill));
                let prompt = register.prompt * (0.98 - 0.515 * play.velocity);
                self.fill + (1.0 - self.fill) * prompt
            } else {
                1.0
            };
            let (bite, drive) = if BASS {
                // The pulse is strongest in the lower register near
                // E2 and again when the upper register opens.
                let low = (1.0 - (hz - 82.4).abs() / 16.0).clamp(0.0, 1.0);
                ((1.80 + 0.259 * low + 0.39 * register.upper) * bite, 8.45 * drive)
            } else {
                (
                    bite * (0.62 - 0.34 * register.upper),
                    drive * (6.2 + 2.4 * register.upper),
                )
            };
            // Pressure is the sum of the two waves. Flow is their
            // difference, so it is pressure minus twice the return.
            let direct = 1.0 + escape;
            let back = register.returning + 2.0 * escape;
            let speaking = (pressure * pressure * 6.25).min(1.0);
            [
                width,
                dull,
                tint,
                air,
                bite,
                drive,
                level * support,
                direct,
                back,
                pair,
                self.fill,
                speaking,
            ]
        })
    }
}
