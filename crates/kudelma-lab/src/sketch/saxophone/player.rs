//! The player's lip and tongue change both the reed and the resonances.
//! See Li and colleagues (2013) for the effect of the vocal tract.
//! The curves for the four registers are fits to the individual notes
//! in docs/research/2026-12-29-moving-wind-harmonics.md.

use super::super::{
    breath::Breath,
    embouchure::{centred, settling},
    share,
};
use super::{Colour, LowRegister, Size};
use kudelma_dsp::filter::prewarp;

/// The note under the hand. A slur changes the register while the
/// same breath can continue through several fingerings.
pub(super) struct Note<'a> {
    pub size: Size,
    pub rate: f32,
    pub centre: f32,
    pub breath: &'a Breath,
    pub loud: f32,
    pub opening: f32,
    pub lip: f32,
    pub sub: f32,
    pub drift: f32,
    pub velocity: f32,
}

/// The change over a breath and the sensitivity to quick movements.
/// Pitch and angle belong to the reed. The peaks of the instrument
/// and of the player's mouth can move in different directions.
struct Voicing {
    lean: f32,
    wander: f32,
    ease: f32,
    angle: f32,
    second: f32,
    shade: f32,
    mouth: f32,
    strength: f32,
    centre: f32,
    motion: f32,
    attack: f32,
}

/// A single reading of the player's slower and quicker movements.
pub(super) struct Gesture {
    pub focus: f32,
    pub tension: f32,
    pub jaw: f32,
    pub grain: f32,
}

impl Note<'_> {
    /// Transfer weight between the pulse, the first two modes and
    /// the radiating paths. The pitch ratio starts at one on the
    /// longest tube. All the changes overlap across adjacent keys.
    fn voicing(&self, c: &mut Colour, fresh: f32, push: f32) -> Voicing {
        let spent = 1.0 - self.breath.support(1.0);
        let key = self.size.ratio(c.hz);
        let low = (1.0 - (key - 1.0) * 0.43).clamp(0.0, 1.0);
        let short = ((key - 3.2) * 0.54).clamp(0.0, 1.0);
        let upper = ((key - 2.85) * 1.25).clamp(0.0, 1.0);
        let wide = ((key - 3.64) * 1.8).clamp(0.0, 1.0);
        let middle = ((key - 2.25) * 1.5).clamp(0.0, 1.0) * (1.0 - wide);
        let reach = 1.0 - 0.57 * short + 0.12 * low;
        let drift = self.drift;
        match self.size {
            Size::Soprano => {
                // On the lowest fingerings a pulse nearly a third of
                // a cycle wide puts a hollow near the third harmonic.
                let foot = ((1.24 - key) * 10.0).clamp(0.0, 1.0);
                c.tip = c.tip * (1.0 - 0.09 * middle) + foot * (0.317 / c.hz.max(20.0) - c.tip);
                c.edge *= 0.60 + upper - 0.43 * short + 0.03 * foot;
                c.round += 0.80 * short - 3.57 * foot - 0.50 * ((key - 1.6) * 2.0).clamp(0.0, 1.0) * (1.0 - upper)
                    + 0.40 * middle;
                c.direct *= 1.0 - 0.14 * short;
                c.gain *= 0.971 + 0.24 * middle - 0.13 * upper + 0.13 * wide + 0.29 * foot;
                c.leak *= 0.65;
                Voicing {
                    lean: 0.00193 - 0.0065 * spent + 0.00175 * fresh + 0.00048 * drift,
                    wander: 0.56,
                    ease: spent - 0.41 - 1.15 * drift,
                    angle: 0.40 - 0.12 * middle + 0.15 * short - 0.34 * foot,
                    second: 0.69 * ((key - 2.32) * 1.95).clamp(0.0, 1.0) * (1.0 - short) + 0.20 * short
                        - 0.41 * low
                        - 0.12 * foot,
                    shade: 0.87 + 0.32 * short,
                    mouth: 2260.0,
                    strength: (0.051 + 0.041 * short) * reach,
                    centre: self.centre,
                    motion: 0.67 + 0.30 * short,
                    attack: 0.83,
                }
            }
            Size::Alto => {
                // Opening up high on the alto brightens the reed
                // while the second harmonic loses ground.
                c.tip *= 1.0 - 0.28 * wide;
                c.edge *= 0.795 + 0.605 * middle + 0.086 * wide;
                c.round +=
                    0.74 * middle + 0.60 * short - 0.30 * wide + 0.94 * (1.0 - (key - 1.49).abs() * 2.2).max(0.0);
                c.direct *= 0.97 - 0.212 * middle + 0.41 * wide;
                c.gain *= 0.81 + 0.11 * upper;
                c.leak *= 0.60;
                Voicing {
                    lean: -0.0032 * fresh + 0.00414 * (spent - 0.38) + 0.00102 * drift,
                    wander: 0.78,
                    ease: spent - 0.41 - 0.62 * drift,
                    angle: 0.52 - 0.202 * wide,
                    second: 0.24 * middle + short * 0.985 + 0.27 * upper,
                    shade: 1.285 - 0.55 * wide,
                    mouth: 2330.0,
                    strength: (0.062 + 0.142 * wide) * reach,
                    centre: self.centre,
                    motion: 1.07,
                    attack: 0.88,
                }
            }
            Size::Tenor => {
                // Extra pressure brings out the edge at the break
                // and again up high. A quiet high note stays round.
                let crossing = ((0.79 - (key - 2.36).abs()) * 2.5).clamp(0.0, 1.0);
                let top = ((key - 3.8) * 1.4).clamp(0.0, 1.0);
                let throat = push * (crossing + top);
                let bridge = ((0.51 - (key - 2.03).abs()) * 3.1).clamp(0.0, 1.0);
                let cushion = ((key - 5.0) * 0.92).clamp(0.0, 1.0) * (1.0 - push);
                c.tip *= 0.98 - 0.057 * bridge;
                c.edge *= 0.36 - 0.093 * throat + 0.17 * short + 0.12 * middle * (1.0 - push) + 0.22 * cushion;
                c.round += short * (1.92 - 0.9 * throat) + 0.3 * c.dip * push - 0.65 * throat * (1.0 - wide)
                    + 1.85 * cushion
                    - 0.34 * bridge;
                c.body *= 1.0 - 0.235 * throat;
                c.bell = (c.bell + c.dip * 0.16 * self.loud) * (1.0 + 0.53 * throat + 0.68 * bridge - 0.38 * cushion);
                c.direct *= 1.11 + 0.18 * push + 1.38 * throat + 0.59 * bridge - 0.23 * cushion;
                c.gain *= (1.0 - 0.415 * short * (0.29 + 0.71 * push) - 0.07 * cushion) / (1.0 + 0.22 * throat);
                c.leak *= 1.64;
                Voicing {
                    lean: -0.0008 * fresh + 0.0002 * drift,
                    wander: 0.09,
                    ease: spent - 0.41 - 0.57 * drift,
                    angle: 0.26 + 0.27 * throat - 0.17 * cushion,
                    second: short * (0.90 - 0.28 * push) + 0.09 * throat + 0.28 * cushion,
                    shade: 0.87 + 0.16 * short,
                    mouth: 2180.0,
                    strength: (0.074 + 0.06 * push + 0.255 * throat) * reach,
                    centre: self.centre * (1.0 + (0.189 + 0.185 * push) * bridge),
                    motion: 0.57 + 0.45 * short,
                    attack: 0.796,
                }
            }
            Size::Baritone => {
                // The cushion and the 700 Hz peak carry most of the
                // movement down low. The tongue has less work to do.
                c.tip *= 0.94;
                c.edge *= 0.946;
                c.leak *= 0.81;
                c.gain *= 0.90;
                Voicing {
                    lean: -0.0039 * fresh - 0.00051,
                    wander: 0.72,
                    ease: spent - 0.41 - 0.32 * drift,
                    angle: 0.18,
                    second: 0.0,
                    shade: 1.3,
                    mouth: 2150.0,
                    strength: 0.082 * reach,
                    centre: self.centre,
                    motion: 0.83,
                    attack: 0.36,
                }
            }
        }
    }

    /// The moving reed drives the body, bell and mouth. Set their
    /// weights once per gesture and interpolate until the next one.
    #[inline]
    pub fn shape(&self, g: Gesture, vibrato: f32, response: Option<&mut LowRegister>) -> [f32; 16] {
        let age = self.breath.age();
        let fresh = settling(age, 0.015, 0.145);
        let push = ((self.velocity - 0.66) * 2.94).clamp(0.0, 1.0);
        let mut c = Colour::at(self.size, self.breath.hz);
        let v = self.voicing(&mut c, fresh, push);
        let drift = self.drift;
        let (pitch, flare, base) = if let Some(low) = response {
            low.tick(drift, self.breath.support(0.30), &mut c)
        } else {
            (0.0, 1.0, 0.0)
        };
        let Gesture {
            focus,
            tension,
            jaw,
            grain,
        } = g;
        let sub = self.sub;
        let opening = self.opening;
        // A straight note can still move in pitch. Leave deliberate
        // bends and vibrato outside the pull towards the resonance.
        let adjust = v.wander * (0.00138 * focus + 0.00036 * jaw + 0.00028 * tension + 0.000065 * grain);
        let lift = 0.90 * centred((v.lean + pitch + adjust) / 0.90) - 0.0005776 * vibrato;
        let bend = 1.0 - share(self.lip) * c.bend + lift;

        // Change duration, roundness and closing speed separately.
        let width = v.shade * (0.046 * jaw + 0.06 * focus + 0.039 * drift + 0.009 * grain - 0.010 * tension);
        let closing = v.shade * (0.125 * jaw - 0.093 * focus + 0.046 * tension + 0.037 * grain + 0.224 * v.ease);
        let tip = c.tip * (1.0 + 0.12 * opening + 0.18 * sub - 0.21 * c.dip * (self.loud - 0.03)) * (1.0 + width);
        let edge =
            c.edge * (1.0 - 0.58 * self.loud + 0.61 * sub - 0.25 * opening) * (1.0 + closing.max(-0.45) + 0.32 * fresh);
        let early = 0.43 * push * settling(age, 0.0, 0.16);
        let swing = if matches!(self.size, Size::Tenor) { 0.64 } else { 1.0 };
        let slope = (v.angle + swing * (0.154 * jaw + 0.131 * focus - 0.05 * tension) + early).clamp(-0.88, 0.88);
        let round = (c.round + sub * 2.2 + c.dip * (self.loud * 4.25 - 4.1).max(-1.5))
            * (1.0 + 0.084 * focus - 0.042 * jaw + 0.021 * tension);
        let second = v.second * (1.0 + 0.035 * focus + 0.086 * jaw);

        // A brighter bell and a stronger direct sound need not
        // coincide. The tongue moves its own peak above both.
        let body = c.body * (1.0 + v.shade * (0.018 * jaw + 0.04 * focus - 0.012 * tension));
        let flare =
            flare * (1.0 + v.shade * (0.143 * jaw - 0.185 * focus - 0.088 * tension + 0.061 * grain - 0.33 * v.ease));
        let bell = c.bell * flare * (0.6 + 0.73 * self.loud) * (1.0 - 0.84 * sub);
        let direct = c.direct
            * (1.0 + v.shade * (-0.131 * jaw + 0.16 * focus + 0.054 * tension + 0.043 * grain - 0.29 * v.ease));
        let first = v.centre
            * (1.0 + v.motion * (0.039 * focus + 0.018 * jaw + 0.009 * tension + 0.006 * grain - 0.064 * v.ease));
        let tongue = 0.072 * focus - 0.067 * jaw + 0.024 * tension + 0.013 * grain + 0.085 * v.ease;
        let warp = |hz: f32| prewarp(hz.min(0.44 * self.rate), self.rate);
        let resonance =
            v.strength * (1.0 - 0.74 * sub) * (1.0 - 0.33 * focus + 0.15 * jaw + 0.07 * tension + 0.09 * grain);
        let amplitude = match self.size {
            Size::Soprano => 1.0 - 0.025 * jaw - 0.052 * focus,
            Size::Alto => 1.0 + 0.013 * jaw + 0.047 * focus,
            Size::Tenor | Size::Baritone => 1.0,
        };
        let attack = 1.0 - v.attack * settling(age, 0.0, 0.098);
        let level = amplitude
            * c.gain
            * (1.0 + c.air * drift)
            * (1.0 + 0.021 * jaw + 0.006 * tension)
            * (1.0 - 0.62 * sub)
            * (1.0 - 0.85 * width)
            * attack;
        let wind = 1.0 + 0.15 * grain + 0.59 * fresh;
        [
            bend,
            tip,
            edge,
            round,
            c.leak + 0.045 * sub,
            body,
            bell,
            direct,
            base,
            level,
            second,
            wind,
            warp(v.mouth * (1.0 + tongue)),
            resonance,
            slope,
            warp(first),
        ]
    }
}
