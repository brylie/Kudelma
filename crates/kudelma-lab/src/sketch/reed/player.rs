//! Changing the colour and pitch of a note on a cylindrical reed.
//! Only the interpolation between these readings runs on the bore clock.

use super::{Reed, Size};
use crate::sketch::{breath::Breath, embouchure::settling, share};
use kudelma_dsp::filter::flushed;

/// The balance of the radiated sound at one fingering. The two
/// sizes have different registers and cuts at the low end.
struct Register {
    upper: f32,
    top: f32,
    gain: f32,
    edge: f32,
    spread: f32,
    returning: f32,
    pair: f32,
    prompt: f32,
    air: f32,
}

impl Register {
    /// Ease the upper register through the change of pressure.
    /// The strongest resonance also needs help on a light attack.
    /// Do not boost a quiet key once Pressure itself has opened it.
    fn balance(&self, velocity: f32, held: f32) -> f32 {
        let middle = (1.0 - ((velocity - 0.445) / 0.24).powi(2)).max(0.0);
        let light = ((0.78 - velocity) / 0.53).clamp(0.0, 1.0);
        let headroom = ((0.51 - held) * 16.0).clamp(0.0, 1.0);
        let force = ((velocity - 0.52) / 0.31).clamp(0.0, 1.0);
        (1.0 - (0.135 + 0.244 * middle * middle) * self.upper)
            * (1.0 + self.top * (1.56 * light * light * light * headroom - 0.31 * force))
    }

    /// Smooth fits to the Iowa notes in the clarinet study, 2026-12-28.
    /// These change with pitch, even during a slur.
    fn at(size: Size, hz: f32) -> Self {
        match size {
            Size::Standard => {
                let upper = ((hz - 365.0) / 80.0).clamp(0.0, 1.0);
                Self {
                    upper,
                    top: 0.0,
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
                // The last resonance is strongest when the third
                // harmonic passes through 1.32 kHz.
                let top = (1.0 - (hz - 440.0).abs() / 60.0).clamp(0.0, 1.0);
                let middle = upper * (1.0 - top);
                let level = 0.145 + 0.144 * (108.0 / hz).min(1.7).powi(2);
                let gain = level * (1.0 - 0.48 * upper + 0.208 * top);
                Self {
                    upper,
                    gain,
                    top,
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

/// What reaches the reed and the bell at one instant.
struct Touch {
    focus: f32,
    tension: f32,
    jaw: f32,
    grain: f32,
    drift: f32,
}

/// The sound of the lip and the two waves leaving the bore.
struct RadiationMix {
    bite: f32,
    drive: f32,
    direct: f32,
    back: f32,
    pair: f32,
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
    fn bend(&self, velocity: f32, touch: &Touch) -> f32 {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            ..
        } = *touch;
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

    /// How far the lip opens the reed and how much the pressure
    /// wave spreads out before its next trip through the bore.
    #[inline]
    fn feedback(&self, register: &Register, touch: &Touch, gap: f32, held: f32) -> (f32, f32) {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            ..
        } = *touch;
        let Self { start, strength, .. } = *self;
        // The lip can close the reed altogether. A small change
        // in the effective opening acts inside the feedback loop.
        let gap = if BASS {
            gap * (1.0 + (0.012 * jaw - 0.0045 * tension + 0.003 * grain) * 0.48)
        } else {
            gap * (1.0 + 0.012 * jaw - 0.0045 * tension + 0.003 * grain)
        };
        let width = gap * ((1.0 - held) * 12.0).clamp(0.0, 1.0);
        // Keep the reflection broad for a quiet note. Let the
        // upper register speak first, then round the tone.
        let spread = (0.81 - 0.24 * start * register.upper) * (1.0 - strength)
            + register.spread * register.upper * strength * 0.88;
        let dull = (spread + 0.083 * start * strength - strength * (0.027 * focus + 0.021 * jaw + 0.009 * tension))
            .clamp(0.0, 1.0);
        (width, dull)
    }

    /// The lip changes the tone at the bell. Return the change
    /// as well so a brighter tone need not get louder.
    #[inline]
    fn brightness(&self, register: &Register, touch: &Touch, colour: f32) -> (f32, f32) {
        let Touch {
            focus, tension, grain, ..
        } = *touch;
        let Self {
            start,
            strength,
            strong,
            shape,
            ..
        } = *self;
        let force = if BASS {
            0.43
        } else {
            0.33 + 0.11 * strength + 0.20 * strong
        };
        let depth = if BASS { 0.164 - 0.07 * register.upper } else { 0.37 };
        let colour_change = 0.062 * focus + 0.024 * tension + 0.017 * grain;
        let lift = 1.0 + depth * shape - 0.18 * start + force * colour_change;
        let tint = colour * (1.55 + register.edge * strength - 1.6 * register.upper) * lift;
        (tint, colour_change)
    }

    /// Air at the reed gap. On the bass the first puff can
    /// be heard before the long tube begins to sound.
    #[inline]
    fn air(&self, register: &Register, velocity: f32, noise: f32, flow_in: f32, level: f32, grain: f32) -> f32 {
        let strength = self.strength;
        let flow = if BASS {
            (0.16 + 0.412 * velocity) * (0.25 + 0.75 * strength) * (1.14 + 0.63 * register.upper)
        } else {
            0.29 + 0.47 * velocity
        };
        let flutter = if BASS { 0.12 } else { 0.14 };
        let air = flow_in * noise * level * register.air * flow * (1.0 + flutter * grain);
        // The first puff comes through before the long tube
        // fills. Let it grow more slowly as Noise rises. The
        // factor including the control is n / (n + 0.05).
        if BASS {
            let puff = (17.0 - 3.2 * register.prompt) * settling(self.age, 0.044, 0.145);
            air * (1.0 + 0.12 * puff / (0.05 + noise))
        } else {
            air
        }
    }

    /// Colour the reed pulse and let a little of the flow
    /// reach the ear. Neither mix changes the feedback.
    #[inline]
    fn radiation(&self, register: &Register, touch: &Touch, colour: f32, hz: f32, bell: f32) -> RadiationMix {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            drift,
        } = *touch;
        let Self {
            spent,
            strong,
            shape,
            start,
            strength,
            ..
        } = *self;
        // The bass responds most to the jaw around E2.
        let low = (1.0 - (hz - 82.4).abs() / 16.0).clamp(0.0, 1.0);
        let (opening, drive) = if BASS {
            let impact = 0.275 + 0.68 * low + 0.49 * register.prompt;
            (
                1.0 + (0.27 - 0.08 * register.upper) * shape
                    + impact * (0.032 * jaw - 0.06 * focus - 0.013 * tension + 0.015 * grain),
                1.0 + impact * (0.051 * jaw + 0.077 * focus + 0.025 * grain - 0.069 * drift),
            )
        } else {
            (
                1.0 + 0.88 * shape + (0.047 + 0.032 * strong) * jaw - 0.06 * focus - 0.013 * tension + 0.015 * grain,
                1.0 + 0.051 * jaw + 0.077 * focus + 0.025 * grain - 0.069 * drift,
            )
        };
        let bite = colour * strength * opening * (1.0 - 0.44 * start);
        // In the upper register the flow can keep its edge on less air.
        let ease = if BASS { 1.0 - 0.8 * register.upper } else { 1.0 };
        let movement = 0.041 * jaw
            + 0.072 * focus
            + 0.015 * tension
            + 0.011 * grain
            + 0.018 * drift
            + 0.167 * (0.5 - spent) * ease;
        let (escape, pair, bite, drive) = if BASS {
            // Shorter pulses as the register opens excite the bell.
            // Vary the returning wave a little more at the top.
            let escape = -0.168 + 0.21 * register.upper + (0.82 + 0.61 * low + 0.41 * register.upper) * movement;
            let pair = register.pair - 0.173 * (1.0 - register.upper)
                + 0.113 * (spent - 0.5) * ease
                + bell * (0.006 * jaw + 0.009 * focus + 0.006 * grain);
            let length = ((hz - 85.0) * 0.0625).clamp(0.0, 1.0);
            let weight = 1.455 + 0.93 * low + 0.36 * register.upper + 0.38 * length - 0.16 * bell;
            (escape, pair, weight * bite, (8.47 + register.upper) * drive)
        } else {
            (
                (1.0 - register.upper) * (-0.18 + 0.042 * strength) + movement,
                register.pair * (0.33 + 1.68 * bite - 0.13 * drift),
                bite * (0.62 - 0.34 * register.upper),
                drive * (6.2 + 2.4 * register.upper),
            )
        };
        // Pressure is the sum of the two waves. Flow is their
        // difference, so it is pressure minus twice the return.
        RadiationMix {
            bite,
            drive,
            direct: 1.0 + escape,
            back: register.returning + 2.0 * escape,
            pair,
        }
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
            (0.84 - 0.093 * register.prompt) * (0.34 + 0.66 * strength)
        } else {
            0.635 * strength
        };
        // Give the tongue time to open a deep bass note.
        // On a short bore this is closer to a clarinet attack.
        let attack = if BASS {
            settling(age, 0.152 - 0.14 * register.prompt, 0.296 - 0.196 * register.prompt)
        } else {
            settling(age, 0.014, 0.077)
        };
        let gentle = ((0.60 - velocity) * 2.85).clamp(0.0, 1.0);
        // When the first harmonic gains on the upper ones, the
        // note gets darker. Let its level fall with the brightness
        // until the upper resonance takes over.
        let balance = if BASS {
            0.59 + 0.365 * register.upper - 0.49 * register.top
        } else {
            0.24
        };
        let sustain = if BASS {
            register.balance(velocity, breath.held_pressure)
        } else {
            1.0 - 0.076 * shape * strength - 0.27 * gentle * spent * spent
        };
        register.gain
            * (1.0 - balance * strength * colour_change)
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
    pub(super) fn adjust(&mut self, velocity: f32, gap: f32, noise: f32, colour: f32, drift: f32) -> [f32; 12] {
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        self.mouth.tick(|focus, tension, jaw, grain| {
            let register = Register::at(Self::SIZE, hz);
            if BASS {
                self.reach = 1.0 - ((hz - 100.0) / 90.0).clamp(0.0, 1.0);
                let short = ((hz - 95.0) / 118.0).clamp(0.0, 1.0);
                // The escaping air has a steady part and a pulse as
                // the reed opens. The latter is louder on long tubes.
                self.vent = 0.127 + 0.05 * short;
                self.upper_bell = ((hz - 380.0) / 55.0).clamp(0.0, 1.0);
                self.burst = (0.88 - 0.81 * short + 0.265 * self.upper_bell) * (share(noise) / (0.05 + share(noise)));
            } else {
                self.vent = 0.224;
            }
            let note = Phrase::<BASS>::read(&self.breath, velocity);
            let touch = Touch {
                focus,
                tension,
                jaw,
                grain,
                drift,
            };

            self.bend = note.bend(velocity, &touch);
            let (width, dull) = note.feedback(&register, &touch, gap, self.breath.held_pressure);
            // At playing pressure a wider jet uses up more of
            // the pressure before the reed. Without this loss
            // strong notes can alternate from cycle to cycle.
            self.load = 0.076 * width * ((pressure - 0.41) * 17.0).clamp(0.0, 1.0);
            let (tint, colour_change) = note.brightness(&register, &touch, colour);
            let air = note.air(&register, velocity, share(noise), width * pressure, self.level, grain);
            let RadiationMix {
                bite,
                drive,
                direct,
                back,
                pair,
            } = note.radiation(&register, &touch, colour, hz, self.upper_bell);
            let level = note.level(&register, &self.breath, velocity, colour, colour_change);
            // The bass takes longer to fill, especially down low.
            let support = if BASS {
                let target = (pressure * 3.0).min(1.0) * self.breath.support(0.19);
                self.fill = flushed(self.fill + self.rise * (target - self.fill));
                let prompt = register.prompt * (0.98 - 0.515 * velocity);
                self.fill + (1.0 - self.fill) * prompt
            } else {
                1.0
            };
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
