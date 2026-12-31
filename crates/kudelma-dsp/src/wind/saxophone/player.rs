//! The player's lip and tongue change both the reed and the resonances.
//! See Li and colleagues (2013) for the effect of the vocal tract.
//! The curves for the four registers are fits to the individual notes
//! in docs/research/2026-12-29-moving-wind-harmonics.md.

mod pressure;

use super::super::{
    breath::Breath,
    embouchure::{centred, settling},
};
use super::{Colour, LowRegister, Size};
use crate::filter::prewarp;

/// The note under the hand. A slur changes the register while the
/// same breath can continue through several fingerings.
pub(super) struct Note<'a> {
    pub size: Size,
    pub rate: f32,
    pub centre: f32,
    pub breath: &'a Breath,
    pub loud: f32,
    // Pressure and slow energy relative to a normal breath,
    // then the fraction of the working energy reached and
    // the difference between the two energy readings.
    pub push: f32,
    pub load: f32,
    pub filling: f32,
    pub surge: f32,
    pub opening: f32,
    pub lip: f32,
    pub sub: f32,
    pub drift: f32,
    // Speed along the same path that sets the opening. The
    // peak in the mouth can lead or follow that movement.
    pub focus_speed: f32,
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
    swing: f32,
    second: f32,
    shade: f32,
    weight: f32,
    mouth: f32,
    strength: f32,
    centre: f32,
    motion: f32,
    attack: f32,
}

/// A single reading of the player's slower and quicker movements.
#[derive(Clone, Copy)]
pub(super) struct Gesture {
    pub focus: f32,
    pub tension: f32,
    pub jaw: f32,
    pub grain: f32,
}

/// Pitch as a ratio to the lowest fingering and overlapping
/// regions of the tube. Each size responds differently at the
/// break and as the player runs out of air.
struct Register {
    key: f32,
    low: f32,
    short: f32,
    upper: f32,
    wide: f32,
    middle: f32,
    reach: f32,
    spent: f32,
    fresh: f32,
}

impl Note<'_> {
    /// Transfer weight between the pulse, the first two modes and
    /// the radiating paths. The pitch ratio starts at one on the
    /// longest tube. All the changes overlap across adjacent keys.
    fn voicing(&self, c: &mut Colour, fresh: f32, push: f32, g: Gesture) -> Voicing {
        let spent = 1.0 - self.breath.support(1.0);
        let key = self.size.ratio(c.hz);
        let low = (1.0 - (key - 1.0) * 0.43).clamp(0.0, 1.0);
        let short = ((key - 3.2) * 0.54).clamp(0.0, 1.0);
        let upper = ((key - 2.85) * 1.25).clamp(0.0, 1.0);
        let wide = ((key - 3.64) * 1.8).clamp(0.0, 1.0);
        let middle = ((key - 2.25) * 1.5).clamp(0.0, 1.0) * (1.0 - wide);
        let reach = 1.0 - 0.57 * short + 0.12 * low;
        let r = Register {
            key,
            low,
            short,
            upper,
            wide,
            middle,
            reach,
            spent,
            fresh,
        };
        let mut v = match self.size {
            Size::Soprano => self.soprano(c, r),
            Size::Alto => self.alto(c, r),
            Size::Tenor => self.tenor(c, r, push, g),
            Size::Baritone => self.baritone(c, r),
        };
        self.respond(c, &mut v, g, [low, short]);
        v
    }

    /// On the lowest fingerings a pulse nearly a third of
    /// a cycle wide puts a hollow near the third harmonic.
    fn soprano(&self, c: &mut Colour, r: Register) -> Voicing {
        let Register {
            key,
            low,
            short,
            upper,
            wide,
            middle,
            reach,
            spent,
            fresh,
        } = r;
        let drift = self.drift;
        let foot = ((1.24 - key) * 10.0).clamp(0.0, 1.0);
        c.tip = c.tip * (1.0 - 0.09 * middle) + foot * (0.317 / c.hz.max(20.0) - c.tip);
        c.edge *= 0.50 + 0.93 * upper - 0.37 * short + 0.03 * foot;
        c.round +=
            0.80 * short - 3.57 * foot - 0.50 * ((key - 1.6) * 2.0).clamp(0.0, 1.0) * (1.0 - upper) + 0.40 * middle;
        c.direct *= 1.0 - 0.14 * short;
        let rest = (1.0 - (key - 2.82).abs() * 1.15).max(0.0);
        c.gain *= 0.79 + 0.22 * low + 0.426 * rest - 0.09 * upper
            + 0.18 * wide
            + 0.32 * foot
            + 0.16 * (key - 5.2).clamp(0.0, 1.3);
        c.leak *= 0.56;
        c.bell *= 1.0 + 0.12 * middle + 0.15 * short;
        Voicing {
            lean: 0.00193 - 0.0065 * spent + 0.00175 * fresh + 0.00048 * drift,
            wander: 0.32 + 0.80 * short,
            ease: spent - 0.41 - 1.15 * drift + (0.41 - spent) * ((key - 1.39) * 2.0).clamp(0.0, 1.55),
            angle: 0.40 - 0.12 * middle + 0.15 * short - 0.34 * foot,
            swing: 1.0,
            second: 0.80 * ((key - 2.32) * 1.95).clamp(0.0, 1.0) * (1.0 - short) + 0.20 * short
                - 0.41 * low
                - 0.12 * foot,
            shade: 0.75 + 0.26 * short,
            weight: -0.022 * middle,
            mouth: 2260.0,
            strength: (0.063 + 0.055 * short) * reach,
            centre: self.centre,
            motion: 0.67 + 0.30 * short,
            attack: 0.46,
        }
    }

    /// Near the middle of the alto a cycle opens for about a third
    /// of its length. The third harmonic falls away. A shorter pulse
    /// lets it return just above the break.
    fn alto(&self, c: &mut Colour, r: Register) -> Voicing {
        let Register {
            key,
            low,
            short,
            upper,
            wide,
            middle,
            reach,
            spent,
            fresh,
        } = r;
        let drift = self.drift;
        let hollow = ((key - 1.37) * 4.6).clamp(0.0, 1.0) * ((2.34 - key) * 5.3).clamp(0.0, 1.0);
        let rise = (1.0 - (key - 2.53).abs() * 2.3).max(0.0);
        let bridge = ((key - 1.52) * 2.0).clamp(0.0, 1.0) * ((3.0 - key) * 1.95).clamp(0.0, 1.0);
        let throat = 0.9 * rise + 0.4 * hollow;
        c.tip *= 1.0 - 0.28 * wide - 0.26 * rise;
        c.tip += hollow * (0.332 / c.hz.max(20.0) - c.tip);
        c.edge *= 0.795 + 0.605 * middle + 0.086 * wide - 0.20 * bridge;
        c.round += 0.74 * middle + 0.78 * short - 0.15 * wide
            + 0.80 * ((1.68 - key) * 2.0).clamp(0.0, 1.0)
            + 0.24 * bridge
            + 0.32 * upper;
        c.direct *= 0.97 - 0.22 * middle + 0.41 * wide + 0.16 * rise - 0.17 * low;
        c.bell *= 1.02 - 0.24 * low + 0.65 * rise;
        c.gain *= 0.82 - 0.032 * upper - 0.038 * hollow;
        c.leak *= 0.58;
        Voicing {
            lean: -0.0032 * fresh + 0.00414 * (spent - 0.38) + 0.00102 * drift,
            wander: 0.40 + 0.76 * short,
            ease: (spent - 0.41) * (1.0 + 1.24 * short) - 0.55 * drift,
            angle: 0.52 - 0.202 * wide - 0.443 * hollow,
            swing: 1.0,
            second: 0.24 * middle + short * 0.985 + 0.27 * upper - 0.23 * hollow * low,
            shade: 1.21 - 0.48 * upper - 0.22 * hollow,
            weight: 0.038 * low + 0.084 * bridge + 0.022 * hollow,
            mouth: 2330.0,
            strength: (0.062 + 0.142 * wide + 0.085 * throat) * reach,
            centre: self.centre,
            motion: 0.92 + 0.19 * bridge - 0.25 * upper,
            attack: 0.77,
        }
    }

    /// Extra pressure brings out the edge at the break
    /// and again up high. A quiet high note stays round.
    fn tenor(&self, c: &mut Colour, r: Register, push: f32, g: Gesture) -> Voicing {
        let Register {
            key,
            low,
            short,
            wide,
            middle,
            reach,
            spent,
            fresh,
            ..
        } = r;
        let drift = self.drift;
        // As the bore shortens, the strongest mode changes
        // from the third to the second. Near the break the
        // different fingerings change this balance again.
        let long = ((1.73 - key) * 3.32).clamp(0.0, 1.0);
        let octave = ((0.29 - (key - 1.68).abs()) * 4.9).clamp(0.0, 1.0);
        let crossing = ((0.79 - (key - 2.36).abs()) * 2.5).clamp(0.0, 1.0);
        let top = ((key - 3.8) * 1.4).clamp(0.0, 1.0);
        let throat = push * (crossing + top);
        let held = push * (1.0 - short);
        let bridge = ((0.51 - (key - 2.03).abs()) * 3.1).clamp(0.0, 1.0);

        // On a short bore the first resonance can reach the
        // played note again. A light breath holds it there.
        // On a strong breath the lip can pull it away.
        let high = ((key - 5.52) * 1.24).clamp(0.0, 1.0).powi(2);
        let firm = high * push;
        let easy = short * (1.0 - push);
        let cushion = high * (1.0 - push);

        c.tip *= 0.98 - 0.057 * bridge - 0.11 * short * (1.0 - cushion);
        c.edge *= 0.40 - 0.078 * throat + 0.17 * short + 0.12 * middle * (1.0 - push) + 0.22 * cushion;
        c.round += short * (1.50 - 0.40 * throat) + 0.72 * c.dip * push - 1.03 * throat * (1.0 - wide)
            + 1.44 * cushion
            + 0.47 * easy
            - 0.28 * bridge;

        let lip = 0.255 * g.tension + 0.34 * g.jaw + 0.23 * g.grain;
        c.body *= (1.0 - 0.235 * throat + 0.46 * cushion + 0.09 * firm) * (1.0 + firm * lip.clamp(-0.74, 0.82));
        c.bell = (c.bell + c.dip * 0.16 * self.loud) * (1.0 + 0.53 * throat + 0.68 * bridge - 0.38 * cushion);
        c.bell *= 1.0 + long * (1.63 * push + 0.30 * g.jaw - 0.10 * g.focus);
        c.direct *= 1.11 + 0.41 * push + 1.18 * throat + 0.59 * bridge - 0.23 * cushion;
        c.direct *= 1.0 - 0.22 * firm + low * (0.070 * g.jaw - 0.068 * g.focus - 0.026 * g.tension);
        c.leak *= 1.64;

        // A firm reed settles on the longest notes. Around
        // the break the louder player can give up some level
        // as the bright harmonics come forward.
        let support = 0.018 * g.tension + 0.032 * g.focus + 0.007 * g.grain;
        let steady =
            0.018 * g.focus - 0.016 * (1.0 - middle) * g.jaw - (0.012 - 0.009 * low) * g.tension - 0.005 * g.grain;
        let trade = (0.011 - 0.038 * push) * g.jaw + (0.020 - 0.036 * push) * g.tension - 0.016 * push * g.grain;
        c.gain *= 1.0 + octave * (1.0 - 0.64 * push) * support + held * steady + crossing * (1.0 - low) * trade;
        c.gain *= (1.0 + 0.21 * crossing
            - 0.080 * bridge
            - 0.22 * c.dip * (1.0 - push * 0.35)
            - 0.45 * short * (0.53 + 0.47 * push))
            / (1.0 + 0.105 * throat);
        c.gain *= 1.0 - 0.20 * firm - 0.307 * cushion - 0.105 * easy;

        let centre = 1.0 + (0.189 + 0.185 * push) * bridge - 0.235 * octave;
        let motion = 0.54 + 0.35 * octave - 0.033 * low - 0.24 * held - 0.09 * short;
        Voicing {
            lean: -0.0008 * fresh + 0.0002 * drift + 0.00068 * firm * g.tension,
            wander: 0.08,
            ease: spent - 0.41 - 0.57 * drift,
            angle: 0.26 + 0.27 * throat - 0.17 * cushion,
            swing: 0.64 - 0.39 * ((2.65 - key) * 0.62).clamp(0.0, 1.0),
            second: short * (0.76 - 0.16 * push) + 0.05 * throat + 0.28 * cushion,
            shade: 0.78 + 0.30 * short + 0.32 * easy - 0.21 * held,
            weight: 0.019 * (1.0 - low) - 0.115 * short,
            mouth: 2180.0,
            strength: (0.076 + 0.08 * push + 0.198 * throat + 0.126 * short) * reach,
            centre: self.centre * (centre + 0.406 * firm + 0.217 * cushion + 0.053 * easy),
            motion: motion + 3.85 * firm - 0.27 * cushion + 0.36 * easy,
            attack: 0.81 - 0.15 * push,
        }
    }

    /// The baritone carries a strong octave on the longest tube.
    /// The lip and the 700 Hz peak carry most of the movement.
    fn baritone(&self, c: &mut Colour, r: Register) -> Voicing {
        let Register {
            key,
            reach,
            spent,
            fresh,
            ..
        } = r;
        let drift = self.drift;
        let foot = ((1.38 - key) * 2.75).clamp(0.0, 1.0);
        c.tip *= 0.94 - 0.075 * foot;
        c.edge *= 0.946;
        c.leak *= 0.81;
        c.gain *= 0.90 - 0.075 * foot;
        Voicing {
            lean: -0.0039 * fresh - 0.00051,
            wander: 0.75,
            ease: spent - 0.41 - 0.32 * drift,
            angle: 0.18,
            swing: 1.0,
            second: -2.96 * foot,
            shade: 1.3,
            weight: -0.085 * foot,
            mouth: 2150.0,
            strength: 0.082 * reach,
            centre: self.centre,
            motion: 0.74,
            attack: 0.36,
        }
    }

    /// How firmly the reed speaks. When most of the pressure
    /// stays in the first mode the reed sounds softer. A change
    /// of jaw has more leverage low down on the long tube.
    fn force(&self, g: Gesture) -> f32 {
        let key = self.size.ratio(self.breath.hz);
        let short = ((key - 3.64) * 1.55).clamp(0.0, 1.0);
        let low = ((2.0 - key) * 2.0).clamp(0.0, 1.0);
        let Gesture {
            focus,
            tension,
            jaw,
            grain,
        } = g;
        match self.size {
            Size::Soprano => {
                let long = (0.024 + 0.02 * low) * jaw + 0.007 * tension + 0.015 * (1.0 - low) * grain;
                let top = -0.247 * focus - 0.031 * tension - 0.006 * jaw + 0.126 * self.drift
                    - 0.32 * (0.58 - self.breath.support(1.0));
                (1.0 - short) * (long - 0.018 * low * focus + (0.087 - 0.087 * low) * self.drift) + short * top
            }
            Size::Alto => {
                -0.165 * focus - 0.026 * tension + (0.06 - 0.017 * short) * jaw - 0.013 * short * grain
                    + (0.105 * short - 0.055) * self.drift
            }
            Size::Tenor => {
                let long = (0.024 + 0.013 * low) * jaw - 0.04 * focus + (0.013 - 0.009 * low) * tension;
                let top = -0.122 * focus - 0.012 * tension + 0.021 * jaw + 0.013 * grain;
                (1.0 - short) * long + short * top + 0.02 * self.drift
            }
            Size::Baritone => {
                let air = 0.05 + 0.20 * (key - 1.0).clamp(0.0, 0.44);
                -0.073 * focus + 0.020 * tension - 0.037 * jaw - 0.025 * grain + air * self.drift
            }
        }
    }

    /// A straight note can still move in pitch. Leave deliberate
    /// bends and vibrato outside the pull towards the resonance.
    fn pitch(&self, c: &Colour, v: &Voicing, g: Gesture, pitch: f32, vibrato: f32) -> f32 {
        let Gesture {
            focus,
            tension,
            jaw,
            grain,
        } = g;
        let adjust = v.wander * (0.00138 * focus + 0.00036 * jaw + 0.00028 * tension + 0.000065 * grain);
        let flex = match self.size {
            Size::Soprano => -0.00043 * jaw * ((2.5 - self.size.ratio(c.hz)) * 1.5).clamp(0.0, 1.0),
            Size::Alto => 0.000115 * tension - 0.00038 * jaw - 0.00017 * grain,
            Size::Tenor => -0.00027 * jaw - 0.00016 * grain - 0.00009 * tension,
            Size::Baritone => 0.0,
        };
        let lift = 0.90 * centred((v.lean + pitch + adjust + flex) / 0.90) - 0.0005776 * vibrato;
        1.0 - self.lip * c.bend + lift
    }

    /// On the longer alto tube let the upper modes respond to
    /// small changes at the jaw even in a hollow register.
    fn ring(&self, c: &Colour, v: &Voicing, g: Gesture) -> f32 {
        let Gesture { jaw, focus, grain, .. } = g;
        if matches!(self.size, Size::Alto) {
            let bottom = ((2.34 - self.size.ratio(c.hz)) * 1.2).clamp(0.0, 1.0);
            bottom * (0.157 * jaw - 0.17 * focus + 0.10 * grain - 0.14 * v.ease)
        } else {
            0.0
        }
    }

    /// The moving reed drives the body, bell and mouth. Set their
    /// weights once per gesture and interpolate until the next one.
    #[inline]
    pub fn shape(&self, g: Gesture, vibrato: f32, response: Option<&mut LowRegister>) -> [f32; 17] {
        let age = self.breath.age();
        let fresh = settling(age, 0.015, 0.145);
        let push = ((self.velocity - 0.66) * 2.94).clamp(0.0, 1.0);
        let mut c = Colour::at(self.size, self.breath.hz);
        let playing = self.travel(g);
        let v = self.voicing(&mut c, fresh, push, playing);
        let drift = self.drift;
        // Interpolate the bell peak with the reed. Both move at
        // the same rate and keep moving during a rest.
        let mut peak = 0.0;
        let (pitch, flare, base) = if let Some(low) = response {
            peak = prewarp(LowRegister::PEAK * (1.0 + self.bell_shift()), self.rate);
            low.tick(drift, self.breath.support(0.30), &mut c)
        } else {
            (0.0, 1.0, 0.0)
        };
        let Gesture {
            focus,
            tension,
            jaw,
            grain,
        } = playing;
        let sub = self.sub;
        let opening = self.opening;
        let bend = self.pitch(&c, &v, g, pitch, vibrato);

        // Change duration, roundness and closing speed separately.
        let width = v.shade * (0.046 * jaw + 0.06 * focus + 0.039 * drift + 0.009 * grain - 0.010 * tension);
        let closing = v.shade * (0.125 * jaw - 0.093 * focus + 0.046 * tension + 0.037 * grain + 0.224 * v.ease);
        let tip = c.tip * (1.0 + 0.12 * opening + 0.18 * sub - 0.21 * c.dip * (self.loud - 0.03)) * (1.0 + width);
        let edge =
            c.edge * (1.0 - 0.58 * self.loud + 0.61 * sub - 0.25 * opening) * (1.0 + closing.max(-0.45) + 0.32 * fresh);
        let early = 0.43 * push * settling(age, 0.0, 0.16);
        let slope = (v.angle + v.swing * (0.154 * jaw + 0.131 * focus - 0.05 * tension) + early).clamp(-0.88, 0.88);
        // Add to the first mode while taking from the second.
        // The cone forms the octave with the opposite sign.
        let pair = v.weight * (tension + 1.4 * focus - 0.92 * jaw);
        let round = (c.round + sub * 2.2 + c.dip * (self.loud * 4.25 - 4.1).max(-1.5))
            * (1.0 + 0.084 * focus - 0.042 * jaw + 0.021 * tension)
            + 0.54 * pair;
        let second = v.second * (1.0 + 0.035 * focus + 0.086 * jaw) + 0.65 * pair;

        // A brighter bell and a stronger direct sound need not
        // coincide. The tongue moves its own peak above both.
        let body = c.body * (1.0 + v.shade * (0.018 * jaw + 0.04 * focus - 0.012 * tension));
        let ring = self.ring(&c, &v, playing);
        let flare = flare
            * (1.0 + v.shade * (0.143 * jaw - 0.185 * focus - 0.088 * tension + 0.061 * grain - 0.33 * v.ease) + ring);
        let bell = c.bell * flare * (0.6 + 0.73 * self.loud) * (1.0 - 0.84 * sub);
        let direct = c.direct
            * (1.0 + v.shade * (-0.131 * jaw + 0.16 * focus + 0.054 * tension + 0.043 * grain - 0.29 * v.ease));
        let first = v.centre
            * (1.0 + v.motion * (0.039 * focus + 0.018 * jaw + 0.009 * tension + 0.006 * grain - 0.064 * v.ease));
        let tongue = 0.072 * focus - 0.067 * jaw + 0.024 * tension + 0.013 * grain + 0.085 * v.ease;
        let warp = |hz: f32| prewarp(hz.min(0.44 * self.rate), self.rate);
        let resonance =
            v.strength * (1.0 - 0.74 * sub) * (1.0 - 0.33 * focus + 0.15 * jaw + 0.07 * tension + 0.09 * grain);
        let amplitude = 1.0 + self.force(playing).clamp(-0.3, 0.36);
        let attack = 1.0 - v.attack * settling(age, 0.0, 0.064);
        let level = amplitude * c.gain * (1.0 - 0.62 * sub) * (1.0 - 0.85 * width) * attack;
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
            peak,
        ]
    }
}
