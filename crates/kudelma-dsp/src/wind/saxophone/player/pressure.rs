//! What each saxophone does with a change in breath. See
//! docs/research/2026-12-29-breath-and-harmonics.md for the
//! recordings, the pressure test and the limits of these fits.

use super::{Colour, Gesture, Note, Size, Voicing, settling};

/// The reed reacts first. The sound in the cone takes several
/// cycles to build up. The time depends on the size of the bore.
/// Low and short describe the two ends of the range.
struct Flow {
    low: f32,
    short: f32,
    speed: f32,
    air: f32,
    fresh: f32,
    near: f32,
    lift: f32,
}

impl Note<'_> {
    /// How far the lip and jaw can travel at this opening.
    /// Keep the pitch reading independent of this adjustment.
    pub(super) fn travel(&self, g: Gesture) -> Gesture {
        let grip = match self.size {
            Size::Soprano => 0.61 + 0.24 * ((self.size.ratio(self.breath.hz) - 1.8) * 0.52).clamp(0.0, 1.0),
            Size::Alto => 0.765,
            Size::Tenor => 0.95,
            Size::Baritone => 0.94,
        };
        Gesture {
            jaw: g.jaw * grip,
            focus: g.focus,
            tension: g.tension * grip,
            grain: g.grain * grip,
        }
    }

    /// The departure from normal pressure changes both the pulse
    /// and the mouth. The subtone cushions only the reed. A large
    /// surge can carry the higher harmonics past their held level.
    pub(super) fn respond(&self, c: &mut Colour, v: &mut Voicing, g: Gesture, [low, short]: [f32; 2]) {
        let speed = self.push + 0.41 * self.load + 0.82 * self.surge;
        let fresh = 1.0 - self.filling;
        let tip = (0.25 + 9.0 * self.surge.abs()).min(1.0);
        let flow = Flow {
            low,
            short,
            speed,
            air: speed * (1.0 - 0.48 * self.sub),
            fresh,
            near: fresh * fresh,
            lift: (self.filling * 16.0 * self.surge * tip).clamp(-0.54, 1.08),
        };
        match self.size {
            Size::Soprano => self.blow_soprano(c, v, g, flow),
            Size::Alto => self.blow_alto(c, v, g, flow),
            Size::Tenor => self.blow_tenor(c, v, g, flow),
            Size::Baritone => self.blow_baritone(c, v, g, flow),
        }
    }

    /// On the short tube the octave can gain on the first mode.
    /// On low notes, the first mode gives way as the pressure
    /// builds. The slow closing edge keeps the highest partials
    /// back until the column is moving.
    fn blow_soprano(&self, c: &mut Colour, v: &mut Voicing, g: Gesture, flow: Flow) {
        let Flow {
            low,
            short,
            speed,
            air,
            fresh,
            near,
            lift,
        } = flow;
        let top = air * short;
        // The reed peak rises on the shortest tube. Keep the octave
        // from crowding the next two harmonics there.
        let reach = short * short;
        let travel = (1.0 - low) * (1.0 - 0.33 * reach) * self.drift;
        v.mouth *= 1.0 + 0.26 * reach;
        v.strength *= 1.0 + 1.03 * reach;
        v.second += 0.22 * reach;
        v.shade *= 1.0 - 0.24 * reach;
        v.second += 0.13 * travel;
        c.edge *= 1.0 - 0.21 * travel;
        c.bell *= 1.0 + 0.115 * travel;
        v.mouth *= 1.0 + 0.166 * travel;
        let flare = (0.42 * low + 0.08 + 0.29 * short * fresh) * lift - 0.90 * near;
        v.centre *= 1.0 + low * (0.16 * lift - 0.13 * near);
        v.second -= 0.14 * low * lift;
        c.round -= low.powi(3) * ((0.90 + fresh) * lift + near);
        c.edge *= 1.0 + 1.8 * (1.0 - short) * near * fresh;
        c.round += 0.57 * short * fresh;
        v.centre *= 1.0 - 0.062 * short * fresh;
        c.bell *= 1.0 + flare;
        c.direct *= 1.0 + flare;
        v.strength *= 1.0 + 0.87 * flare;
        c.tip *= 1.0 + 0.083 * low * air - 0.061 * top;
        c.edge *= 1.0 - 0.72 * air;
        c.bell *= 1.0 + 0.53 * air;
        c.direct *= 1.0 + 0.41 * air;
        c.body *= 1.0 + 0.085 * air;
        v.second += 0.54 * top - 0.13 * air;
        v.mouth *= 1.0 + 0.17 * speed - 0.035 * self.focus_speed - 0.12 * reach * self.drift;
        c.tip *= 1.0 - 0.022 * short * self.focus_speed;
        v.centre *= 1.0 + 0.081 * air;
        v.strength *= 1.0 + 0.43 * air;
        c.gain *= 1.0 - 0.012 * g.jaw + (0.010 - 0.017 * short) * g.tension + 0.015 * low * g.grain;
        c.edge *= 1.0 - 0.095 * g.tension - 0.088 * g.grain - 0.047 * g.focus;
        v.second += 0.020 * g.jaw + 0.094 * g.focus - 0.028 * g.tension + 0.022 * g.grain;
        v.mouth *= 1.0 - 0.043 * g.focus - 0.071 * g.tension + 0.044 * g.grain;
        c.bell *= 1.0 + 0.021 * g.grain - 0.128 * g.focus;
        v.angle += 0.28 * self.drift;
        v.centre *= 1.0 - 0.063 * self.drift + 0.026 * (1.0 - short) * g.focus;
        c.direct *= 1.0 + 0.03 * g.focus;
        c.gain *= 0.89 * (1.0 + 0.14 * self.push);
    }

    /// The long bore brightens past the held sound. Leave the top
    /// of the alto rounder until the reed settles.
    fn blow_alto(&self, c: &mut Colour, v: &mut Voicing, g: Gesture, flow: Flow) {
        let Flow {
            low,
            short,
            speed,
            air,
            near,
            lift,
            ..
        } = flow;
        let strike = short * lift * self.filling;
        let flare = 0.49 * low * lift + 0.5 * strike - 0.79 * near;
        // Around 1.4 kHz the second harmonic stays strong on a swell.
        // Use the pitch in Hz to cover the neighbouring fingerings.
        let octave = short / (1.0 + ((2.0 * c.hz - 1390.0) / 83.0).powi(2));
        v.second -= 0.97 * octave * (1.0 + 0.31 * lift);
        v.centre *= 1.0 + low * (0.15 * lift - 0.18 * near);
        c.body *= 1.0 + 0.76 * short * near;
        c.edge *= 1.0 - 0.72 * air;
        c.bell *= (1.0 + 0.46 * air) * (1.0 + flare);
        c.direct *= 1.0 + 0.86 * flare;
        v.strength *= 1.0 + flare;
        c.direct *= 1.0 + 0.33 * air;
        c.body *= 1.0 + 0.062 * air;
        v.mouth *= 1.0 + 0.183 * speed + 0.059 * self.focus_speed;
        v.angle += 0.16 * self.drift;
        c.tip *= 1.0 + 0.023 * self.focus_speed;
        v.centre *= 1.0 + 0.064 * air;
        v.strength *= 1.0 + 0.495 * air;
        v.second -= 0.21 * air * (1.0 - 1.5 * short);
        c.gain *= 1.0 + 0.008 * g.grain - 0.031 * low * g.jaw + 0.016 * short * g.jaw;
        c.tip *= 1.0 - 0.021 * g.focus + 0.01 * g.tension;
        c.edge *= 1.0 + 0.097 * g.jaw - 0.101 * g.grain;
        v.centre *= 1.0 - 0.027 * g.focus + 0.01 * g.grain;
        v.second -= 0.093 * g.focus;
        c.direct *= 1.0 + 0.063 * g.grain - 0.021 * g.tension;
        c.gain *= 0.735 * (1.0 - 0.158 * low) * (1.0 + 0.041 * self.drift - 0.029 * g.focus);
    }

    /// A rising wave shifts the broad peak up on the long tube.
    /// This brings out the third harmonic around E3. At the break
    /// more of the sound can pass through the first mode again.
    fn blow_tenor(&self, c: &mut Colour, v: &mut Voicing, g: Gesture, flow: Flow) {
        let Flow {
            low,
            short,
            speed,
            air,
            near,
            lift,
            ..
        } = flow;
        let throat = c.dip * air;
        // The second and third compete near the register change.
        // Round a light attack as the bore fills. A later push can
        // still bring the third forward.
        let cover = (1.0 - 6.0 * (low - 0.49).powi(2)).max(0.0) * settling(self.breath.age(), 0.085, 0.190);
        let light = ((1.0 - self.velocity) * 3.125).min(1.0);
        let wait = cover * (0.27 * near + light * (0.56 * near + 0.45 * lift));
        c.edge *= 1.0 + wait;
        let lift = lift * (1.0 - 0.97 * cover);
        let flare = (0.47 * low + (0.63 - 0.45 * self.velocity) * short) * lift - (0.78 - 0.5 * low) * near;
        let tongue = low * (0.37 * lift - (0.28 - 0.24 * low) * near);
        v.centre *= 1.0 + tongue;
        c.tip *= 1.0 - 0.37 * tongue;
        c.round -= 0.52 * low * lift;
        c.body *= 1.0 - (0.65 - 0.49 * self.velocity) * short * lift;
        c.bell *= 1.0 + flare;
        c.direct *= 1.0 + flare;
        v.strength *= 1.0 + flare;
        c.edge *= 1.0 - 0.51 * air;
        c.bell *= 1.0 + 0.29 * air;
        c.direct *= 1.0 + 0.44 * air;
        c.body *= 1.0 + 0.064 * air;
        c.round += 0.24 * throat;
        v.mouth *= 1.0 + 0.15 * speed + 0.041 * self.focus_speed;
        c.tip *= 1.0 - 0.008 * self.focus_speed;
        v.centre *= 1.0 + 0.059 * air;
        v.strength *= 1.0 + 0.64 * air;
        v.second -= 0.32 * air * (1.0 - 1.5 * short);
        c.gain *= 1.0 + (0.015 + 0.013 * short) * g.jaw + (0.008 + 0.013 * short) * g.tension - 0.019 * low * g.grain
            + 0.032 * self.drift;
        c.tip *= 1.0 - 0.023 * g.focus - 0.015 * low * g.jaw;
        v.second += 0.027 * g.grain - 0.103 * g.focus;
        c.bell *= 1.0 + 0.067 * g.tension;
        c.direct *= 1.0 + 0.035 * g.grain;
        v.mouth *= 1.0 + 0.080 * g.jaw - 0.038 * g.focus;
        c.gain *= 0.74 * (1.0 + low * 0.085 * self.push);
    }

    /// Only the baritone has a narrow peak here. Its centre
    /// follows the lip and the slower change of breath. On G2
    /// this moves the balance either side of the seventh harmonic.
    pub(super) fn bell_shift(&self) -> f32 {
        (0.045 * self.focus_speed + 0.052 * self.drift).clamp(-0.15, 0.15)
    }

    /// Some high frequencies pass the reed before the body fills.
    /// Pressure also moves the low peak underneath the strong octave.
    fn blow_baritone(&self, c: &mut Colour, v: &mut Voicing, g: Gesture, flow: Flow) {
        let Flow {
            low, speed, air, near, ..
        } = flow;
        c.bell *= 1.0 + 0.55 * near;
        c.direct *= 1.0 + 0.34 * near;
        c.edge *= 1.0 - 0.78 * air;
        c.tip *= 1.0 - 0.075 * air;
        c.direct *= 1.0 + 0.34 * air;
        c.bell *= 1.0 + 0.66 * air;
        c.body *= 1.0 + 0.069 * air;
        v.mouth *= 1.0 + 0.155 * speed + 0.064 * self.focus_speed;
        v.angle += 0.044 * self.focus_speed;
        v.centre *= 1.0 + 0.116 * air;
        v.strength *= 1.0 + 0.48 * air;
        v.second -= 0.44 * air;
        c.gain *= 1.0 + (0.022 + 0.013 * low) * g.jaw - 0.028 * g.focus + 0.010 * g.tension - 0.011 * self.drift;
        c.tip *= 1.0 - 0.012 * g.jaw;
        v.second += 0.071 * g.tension;
        v.angle += 0.094 * self.drift;
        c.bell *= 1.0 + 0.075 * g.tension;
        c.direct *= 1.0 + 0.041 * g.jaw - 0.031 * g.tension;
        v.centre *= 1.0 - 0.009 * g.focus - 0.005 * g.grain;
        c.gain *= 0.70;
    }
}
