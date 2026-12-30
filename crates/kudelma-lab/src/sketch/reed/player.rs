//! Changing the colour and pitch of a note on a cylindrical reed.
//! Only the interpolation between these readings runs on the bore clock.

use super::{Reed, Size};
use crate::sketch::{breath::Breath, embouchure::settling, share};
use kudelma_dsp::filter::{flushed, prewarp};

/// The balance of the radiated sound at one fingering. The two
/// sizes have different registers and cuts at the low end.
struct Register {
    upper: f32,
    top: f32,
    foot: f32,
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
        let headroom = ((0.478 - held) * 14.7).clamp(0.0, 1.0);
        let force = ((velocity - 0.52) / 0.31).clamp(0.0, 1.0);
        // Keep the lift narrow enough that it reaches the centre
        // of the resonance more than either neighbouring key.
        let lift = 1.56 * light * light * light * headroom * (0.70 + 0.30 * self.top);
        (1.0 - (0.135 + 0.244 * middle * middle) * self.upper) * (1.0 + self.top * (lift - 0.31 * force))
    }

    /// Smooth fits to the Iowa notes in the two clarinet studies.
    /// These change with pitch, even during a slur.
    fn at(size: Size, hz: f32) -> Self {
        match size {
            Size::Standard => {
                let upper = ((hz - 365.0) / 80.0).clamp(0.0, 1.0);
                Self {
                    upper,
                    top: 1.0 - settling(hz, 442.0, 548.0),
                    foot: 0.0,
                    gain: 0.262 * (1.0 + 0.115 * upper),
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
                    foot: settling(hz, 95.0, 151.0),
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
    // Departures from a normally blown note. The pressure in
    // the bore follows the player with a delay.
    breath: f32,
    wave: f32,
    rise: f32,
}

/// What reaches the reed and the bell at one instant.
struct Touch {
    focus: f32,
    tension: f32,
    jaw: f32,
    grain: f32,
    turn: f32,
    drift: f32,
}

/// The sound of the lip and the two waves leaving the bore.
struct RadiationMix {
    bite: f32,
    drive: f32,
    direct: f32,
    back: f32,
    pair: f32,
    contrast: f32,
}

/// Pressure lost before the reed. A wide gap takes more air.
/// A further rise in supply still increases the pressure at
/// the reed. Closing the gap brings the whole pressure across
/// the reed. Return the extra loss separately for the bell gain.
pub(super) fn resistance(pressure: f32, width: f32) -> (f32, f32) {
    let extra = (pressure - 0.508).max(0.0);
    let loss = (width * 3.2).min(1.0) * 0.84 * extra * extra / (0.046 + extra);
    // Without the first loss the reed can alternate between
    // two cycles as the player approaches a strong note.
    let load = loss + 0.076 * width * ((pressure - 0.41) * 17.0).clamp(0.0, 1.0);
    (load, loss)
}

impl<const BASS: bool> Phrase<BASS> {
    /// Take one reading at the slower rate of the lips and jaw.
    fn read(breath: &Breath, velocity: f32, swing: f32, settled: f32) -> Self {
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
            breath: (breath.pressure - 0.50).clamp(-0.15, 0.44),
            wave: (settled - 0.40).clamp(-0.40, 0.45),
            rise: (swing - settled).clamp(-0.27, 0.27),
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
        // At the foot of the bass even a quiet return carries a
        // fifth harmonic. A wide reflection here erases it on every
        // trip down the bore. Keep more of the narrow reflection.
        let (quiet, flex) = if BASS {
            let soft = 0.010 * focus - 0.003 * jaw + 0.002 * grain + 0.023 * touch.drift;
            (
                0.81 - 0.686 * register.foot,
                strength * (0.011 * focus + 0.008 * jaw) + (1.0 - strength) * register.foot * soft,
            )
        } else {
            (
                0.73 + 0.08 * register.upper,
                strength * (0.018 * focus + 0.006 * jaw + 0.010 * tension),
            )
        };
        let spread = (quiet - 0.24 * start * register.upper) * (1.0 - strength)
            + register.spread * register.upper * strength * 0.88;
        let start_loss = if BASS {
            0.12 * start + 0.149 * (1.0 - register.prompt) * settling(self.age, 0.137, 0.262)
        } else {
            (0.25 + 0.30 * self.strong * register.upper) * start
        };
        let dull = (spread + start_loss * strength - flex).clamp(0.0, 1.0);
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
        let depth = if BASS { 0.19 - 0.07 * register.upper } else { 0.38 };
        let colour_change = if BASS {
            0.014 * focus + 0.021 * tension + 0.008 * grain
        } else {
            0.072 * focus + 0.016 * tension + 0.017 * grain
        };
        let lift = 1.0 + depth * shape - 0.18 * start + force * colour_change;
        let lift = if BASS {
            lift * (1.0
                + 0.65 * self.breath
                + 0.07 * self.wave
                + 0.75 * self.rise
                + 0.17 * register.prompt * (1.0 - register.top) * start)
        } else {
            lift * (1.0 + 0.68 * self.breath + 0.16 * self.wave + 0.28 * self.rise - 0.195 * self.strong * start)
        };
        let quiet = if BASS {
            5.6 * register.foot + 0.3 * (1.0 - register.upper)
        } else {
            0.0
        };
        let tint = colour * (1.55 + quiet * (1.0 - strength) + register.edge * strength - 1.6 * register.upper) * lift;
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

    /// Move the resonance at the gap. Return its fractional
    /// shift and the two weights on the outgoing pressure wave.
    /// The short bore admits more even harmonics as pressure rises.
    fn colour(&self, register: &Register, touch: &Touch) -> (f32, f32, f32) {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            turn,
            drift,
        } = *touch;
        let shift = if BASS {
            // The broad peak at the bass reed follows the slow
            // change in focus as well as the faster opening.
            0.058 * focus + 0.015 * jaw - 0.003 * tension + 0.006 * grain
        } else {
            0.018 * jaw + 0.015 * tension + 0.008 * grain
        } + 0.085 * self.breath
            + 0.034 * self.wave
            + 0.06 * self.rise;
        let above = self.breath.max(0.0);
        let even = if BASS {
            0.0
        } else {
            // The long tube suppresses the even harmonics. Higher up
            // they come through most strongly at the register break.
            let relaxed = 1.0 - settling(self.age, 0.09, 0.235);
            let edge = 0.55 * register.top + 0.06 * (focus + 0.55 * jaw - 0.30 * tension);
            let upper = 0.48 * (1.0 - self.strong) - 0.76 * above + relaxed * self.strong * edge;
            self.strength * (0.28 + register.upper * (upper - 0.28))
        };

        let rim = if BASS {
            // Even when the reed barely opens, small changes of
            // jaw and tension alter the height of the broad peak.
            let soft = 0.022 * jaw + 0.038 * grain - 0.028 * tension;
            (0.493 * above + 0.076 * self.wave + 0.128 * self.rise) * (1.0 + 1.25 * register.upper - 1.1 * register.top)
                + self.strength
                    * (-0.004 * jaw - 0.017 * focus - 0.011 * tension + 0.008 * grain + 0.006 * drift
                        - 0.017 * turn
                        - register.upper * (0.018 * jaw + 0.008 * focus + 0.023 * grain - 0.009 * tension))
                - 0.28 * self.bass_middle(register)
                + (1.0 - self.strength) * soft
        } else {
            // The fifth keeps gaining on the first after the pitch
            // settles. In the upper register this lag is clearest
            // on a strongly blown note.
            let lag = (0.29 * (1.0 - register.upper) + 0.27 * self.strong * register.upper)
                * settling(self.age, 0.055, 0.173);
            (1.0 - 0.47 * register.upper)
                * (0.624 * above
                    + 0.074 * self.wave
                    + 0.47 * self.rise
                    + self.strength
                        * (0.07 * self.strong + 0.030 * jaw + 0.093 * focus - 0.009 * grain - 0.004 * tension
                            + 0.023 * drift
                            - lag))
                + self.strength
                    * (0.028 * turn
                        + (1.0 - self.start)
                            * (1.0 - register.upper)
                            * (0.08 + 0.013 * (focus - jaw) - 0.007 * (turn - tension)))
        };
        (shift, rim, even)
    }

    /// Keep a small change in the note's level in step with
    /// changes of colour. Each register carries a different mix.
    fn support(&self, register: &Register, touch: &Touch) -> f32 {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            turn,
            drift,
        } = *touch;
        if BASS {
            let soft = 0.005 * jaw - 0.013 * grain + 0.016 * tension + 0.024 * turn;
            let sway = 0.005 * tension - 0.004 * grain
                + 0.007 * drift
                + register.upper
                    * (0.005 * jaw - 0.009 * focus - 0.011 * grain + 0.004 * drift - 0.002 * tension - 0.007 * turn);
            1.0 + self.strength * sway + (1.0 - self.strength) * soft
        } else {
            // On a long tube the lip starts to ease off before the
            // seventh harmonic crests. Let it keep gaining on the first.
            let sway = 0.008 * jaw + 0.012 * focus - 0.005 * grain - 0.002 * tension + 0.013 * drift
                - 0.005 * (1.0 - register.upper) * turn;
            1.0 + self.strength * sway
        }
    }

    /// Between the long low notes and the upper register the
    /// bass carries more of the fundamental. As the reed opens,
    /// trade energy between the third and fifth in this region.
    #[inline]
    fn bass_middle(&self, register: &Register) -> f32 {
        (1.0 - register.foot) * (1.0 - register.upper) * self.strength * (1.0 - self.start)
    }

    /// Weights for two pairs of taps on the bass. The first sets
    /// the balance of the first and third. The second moves the
    /// fifth against the seventh even on a steady breath.
    #[inline]
    fn bass_returns(&self, register: &Register, touch: &Touch, bell: f32) -> (f32, f32) {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            turn,
            ..
        } = *touch;
        let lower = 1.0 - register.upper;
        let middle = self.bass_middle(register);
        let held = self.strength * (1.0 - self.start);
        let return_gain = (0.118 + 0.20 * self.strength) * (1.0 - register.foot) - 0.173;
        let base = register.pair
            + return_gain * lower
            + 0.13 * middle
            + 0.062 * (self.spent - 0.5) * (1.0 - 0.8 * register.upper);
        let focus_change = (1.0 - bell)
            * (0.004 * focus + 0.003 * grain + 0.003 * jaw + (0.004 * register.upper - 0.001) * tension)
            + bell * (0.008 * jaw + 0.014 * focus + 0.008 * grain);
        // Above the foot, the third becomes much weaker on a
        // quiet note. Let the moving pair reach it there too.
        let soft = (0.013 * jaw + 0.003 * tension - 0.012 * focus) * (2.95 - 1.95 * register.foot);
        let firm = lower * (0.007 * jaw + 0.001 * tension) + register.upper * (0.006 * (focus - grain) + 0.003 * turn);
        // The two pairs have the same sign at the first and third
        // harmonics. Take part of the second change off the first.
        // This leaves the foundation of a soft low note steadier
        // while the fifth and seventh trade places.
        let quiet = (1.0 - self.strength) * register.foot * (0.013 * tension + 0.016 * jaw);
        let pair = base + focus_change + (1.0 - self.strength) * soft + held * firm - 0.4 * quiet;
        let contrast = quiet
            - 0.185 * middle
            - lower * held * (0.007 * grain + 0.005 * jaw + 0.0025 * tension)
            - middle * (0.007 * turn + 0.005 * jaw + 0.003 * grain);
        (pair, contrast)
    }

    /// In the lower register on the B flat a single peak makes
    /// the third and fifth move almost in step. The longer path
    /// changes their balance as the lip comes into focus.
    #[inline]
    fn clarinet_returns(&self, register: &Register, touch: &Touch, bite: f32) -> (f32, f32) {
        let Touch {
            focus,
            tension,
            jaw,
            grain,
            drift,
            turn,
        } = *touch;
        let lower = 1.0 - register.upper;
        // Toward the top, both pairs oppose the third harmonic.
        // At the fifth they have opposite signs, so it keeps its
        // weight as the third recedes.
        let high = register.top.powi(3) * self.strength * (0.035 + 0.021 * self.strong);
        let contrast = lower * self.strength * (1.0 - self.start) * (0.010 * jaw - 0.006 * grain + 0.008 * turn)
            + high * (1.0 - self.start);
        let quiet = 0.025 * focus - 0.009 * jaw + 0.016 * tension;
        let firm = 0.005 * (focus - jaw) + 0.004 * turn + 0.002 * grain - 0.070;
        let open = 0.003 * (focus + jaw + 0.7 * tension + turn) + high;
        let change = lower * ((1.0 - self.strength) * quiet + self.strength * firm) + register.upper * open;
        let pair = register.pair * (0.33 + 1.68 * bite.min(0.65) - 0.13 * drift) + (1.0 - self.start) * change;
        (pair, contrast)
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
            ..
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
            let impact = 0.38 + 0.64 * low + 0.68 * register.prompt;
            (
                1.0 + (0.019 - 0.035 * register.upper) * shape
                    + impact * (0.018 * jaw - 0.013 * focus - 0.013 * tension + 0.015 * grain),
                1.0 + impact * (0.032 * jaw + 0.10 * focus + 0.036 * grain - 0.070 * drift),
            )
        } else {
            (
                1.0 + 0.072 * drift + 0.855 * shape + (0.047 + 0.032 * strong) * jaw - 0.041 * focus - 0.013 * tension
                    + 0.015 * grain,
                1.0 + 0.038 * jaw + 0.064 * focus + 0.025 * grain - 0.069 * drift,
            )
        };
        let edge = strength + 0.043 * register.foot * (1.0 - strength);
        let bite = colour * edge * opening * (1.0 - 0.44 * start);
        let bite = if BASS {
            // A small push can sharpen the reed pulse well before
            // the returning wave has settled in the long tube.
            bite * (1.0 + 2.20 * self.breath + 0.05 * self.wave + 1.8 * self.rise) * (1.0 + 0.082 * drift)
        } else {
            bite * (1.0 + 2.45 * self.breath + 0.11 * self.wave + self.rise)
        };
        // In the upper register the flow can keep its edge on less air.
        let movement = if BASS {
            let ease = 1.0 - 0.8 * register.upper;
            0.017 * jaw - 0.003 * focus - 0.009 * grain + 0.009 * tension + 0.019 * drift + 0.07 * (0.5 - spent) * ease
        } else {
            0.015 * jaw + 0.012 * focus + 0.016 * tension + 0.021 * grain + 0.202 * (0.5 - spent)
        };
        let drive = drive * (1.0 - 0.22 * self.breath + 0.10 * self.wave);
        let (escape, pair, contrast, bite, drive) = if BASS {
            // Shorter pulses as the register opens excite the bell.
            // Vary the returning wave a little more at the top.
            let escape = -0.049 * register.prompt * focus + 0.10 * self.wave + 0.64 * self.breath - 0.168
                + 0.21 * register.upper
                + (0.82 + 0.61 * low + 0.41 * register.upper) * movement;
            let (pair, contrast) = self.bass_returns(register, touch, bell);
            let length = ((hz - 85.0) * 0.0625).clamp(0.0, 1.0);
            let weight = 1.455 + 0.93 * low + 0.36 * register.upper + 0.38 * length - 0.16 * bell;
            (escape, pair, contrast, weight * bite, (8.47 + register.upper) * drive)
        } else {
            let (pair, contrast) = self.clarinet_returns(register, touch, bite);
            (
                (1.0 - register.upper) * (-0.18 + 0.042 * strength) + movement + 0.68 * self.breath + 0.055 * self.wave
                    - 0.13 * register.upper * strength * (1.0 - strong),
                pair,
                contrast,
                bite * (0.58 - 0.31 * register.upper),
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
            contrast,
        }
    }

    /// Leave space for the bell and the harder attacks.
    fn level(
        &self,
        register: &Register,
        breath: &Breath,
        velocity: f32,
        colour: f32,
        colour_change: f32,
        loss: f32,
    ) -> f32 {
        let Self {
            age,
            spent,
            shape,
            strength,
            ..
        } = *self;
        let hz = breath.hz;
        let pressure = breath.pressure - loss;
        let target = if BASS {
            (0.84 - 0.093 * register.prompt) * (0.34 + 0.66 * strength)
        } else {
            (0.69 - 0.098 * register.upper) * strength
        };
        // Give the tongue time to open a deep bass note.
        // On a short bore this is closer to a clarinet attack.
        let attack = if BASS {
            settling(age, 0.059 - 0.047 * register.prompt, 0.213 - 0.113 * register.prompt)
        } else {
            settling(age, 0.017, 0.088)
        };
        let gentle = ((0.60 - velocity) * 2.85).clamp(0.0, 1.0);
        // When the first harmonic gains on the upper ones, the
        // note gets darker. Let its level fall with the brightness
        // until the upper resonance takes over.
        let balance = if BASS {
            0.81 + 0.65 * register.upper - 0.53 * register.top
        } else {
            0.20
        };
        let sustain = if BASS {
            register.balance(velocity, breath.held_pressure)
        } else {
            1.0 - 0.076 * shape * strength - 0.27 * gentle * spent * spent
        };
        let level = if BASS {
            0.498 + 0.067 * register.prompt
                - 0.076 * self.breath
                - 0.138 * self.wave
                - register.upper * (0.105 * self.breath.max(0.0))
        } else {
            0.70 + 0.01 * self.breath
                - 0.33 * self.wave
                - 0.086 * self.rise
                - 0.07 * self.breath.max(0.0) * register.upper
        };
        // A narrow jet needs less headroom. As it opens, keep
        // space for the high peaks of the reed hitting the lay.
        let room = if BASS {
            1.0 + 0.42 * (1.0 - velocity) - 0.12 * self.breath.max(0.0)
        } else {
            let force = ((breath.pressure - 0.455) / 0.07).clamp(0.0, 1.0);
            1.39 - 0.22 * force - 0.16 * (breath.pressure - 0.53).max(0.0)
        };
        register.gain
            * room
            * level
            * (1.0 - balance * strength * colour_change)
            * sustain
            * (1.0 - target * attack)
            * (1.0 + 0.75 * register.upper)
            / (0.87 + hz * 0.00058 + 1.8 * (pressure - 0.52).max(0.0) + 0.95 * (colour - 0.5).max(0.0))
    }
}

impl<const BASS: bool> Reed<BASS> {
    /// Offset the change in phase of the bright part of a low
    /// bass note. At the fundamental the moving zero of the shelf
    /// gives atan(lead * pulse) and the all-pass gives
    /// -2 atan(delay * pulse). Solve with the half-angle formula.
    /// See the derivation in the breath and harmonics study.
    pub(super) fn bell_coefficient(hz: f32, rate: f32, high: f32, tint: f32, velocity: f32, upper_bell: f32) -> f32 {
        if !BASS || upper_bell >= 1.0 {
            return 0.0;
        }
        let pulse = prewarp(hz, rate);
        let lead = 2.0 * (1.0 + tint) / high - 1.0;
        let delay = lead / (1.0 + (1.0 + (pulse * lead).powi(2)).sqrt());
        // Near the threshold the note can fade to air and speak
        // again. Leave that soft attack alone. Ease down to one
        // sample there and where the third drives the bell.
        let depth = (1.0 - settling(velocity, 0.25, 0.50)) * (1.0 - upper_bell);
        let delay = 1.0 + depth * (delay - 1.0);
        (1.0 - delay) / (1.0 + delay)
    }

    /// Set the opening, the reflection and the air escaping the gap.
    /// The player moves much more slowly than a cycle of the reed.
    #[inline(always)]
    pub(super) fn adjust(&mut self, velocity: f32, gap: f32, noise: f32, colour: f32, drift: f32) -> [f32; 18] {
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        let high = self.high.share;
        let rate = self.inner_rate;
        self.mouth.tick_with_speed(|focus, tension, jaw, grain, focus_speed| {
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
            self.settled = flushed(self.settled + self.relax * (self.swing - self.settled));
            let note = Phrase::<BASS>::read(&self.breath, velocity, self.swing, self.settled);
            let touch = Touch {
                focus,
                tension,
                jaw,
                grain,
                turn: focus_speed,
                drift,
            };

            self.bend = note.bend(velocity, &touch);
            let (width, dull) = note.feedback(&register, &touch, gap, self.breath.held_pressure);
            let (load, loss) = resistance(pressure, width);
            let (shift, rim, even) = note.colour(&register, &touch);
            // On the way into a change of focus the gap and the reed
            // have different effects than on the way out. On the B
            // flat the peak changes direction at the register break.
            let shift = shift + focus_speed * if BASS { -0.024 } else { 0.08 * register.upper - 0.041 };
            let warp = self.wind.warp(shift);
            let (tint, colour_change) = note.brightness(&register, &touch, colour);
            let correction = Self::bell_coefficient(hz, rate, high, tint, velocity, self.upper_bell);
            let air = note.air(&register, velocity, share(noise), width * pressure, self.level, grain);
            let RadiationMix {
                bite,
                drive,
                direct,
                back,
                pair,
                contrast,
            } = note.radiation(&register, &touch, colour, hz, self.upper_bell);
            let drive = drive * (1.0 + focus_speed * if BASS { -0.047 } else { 0.039 });
            let level = note.level(&register, &self.breath, velocity, colour, colour_change, loss)
                * note.support(&register, &touch);
            // The bass takes longer to fill, especially down low.
            let support = if BASS {
                let target = (pressure * 3.0).min(1.0) * self.breath.support(0.19);
                self.fill = flushed(self.fill + self.rise * (target - self.fill));
                let prompt = register.prompt * (0.98 - 0.515 * velocity);
                self.fill + (1.0 - self.fill) * prompt
            } else {
                1.0
            };
            // Use the amount of air already in the tube. A
            // quick repeat can start with the higher harmonics
            // still present. Keep the end of the breath open.
            let (level, shape) = if BASS {
                let fresh =
                    (1.0 - register.prompt) * settling(self.fill, 0.636, 0.886) * settling(note.age, 0.210, 0.289);
                (level * (1.0 + 0.42 * fresh.powi(4) * fresh), self.start_loss * fresh)
            } else {
                (level, even)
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
                warp,
                rim,
                shape,
                load,
                correction,
                contrast,
            ]
        })
    }
}
