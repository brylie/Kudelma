//! First motion of the board and the two rates of decay.
//!
//! The levels, times, bands and changes with register are our own fits
//! (2026). Guitar uses Brian Penkrot's Raimundo 118 scales on the two E
//! strings, G and B from the University of Iowa. Harp uses two strengths
//! of the concert harp in VCSL 1.2.2-RC, B1 to B6. The string moves the
//! board. Steel uses the three strengths of Meta Steel Guitar v1.0.1.
//! Only the koto attack has a recording for comparison (Freesound
//! 223958). The lute and kora contact sounds are estimates.
//! See docs/research/2027-01-01-steel-and-bow.md.
//! None of these filters feeds back into the string.

use super::{Instrument, Settings, Technique, USUAL_BODY, flushed};

/// Two rates of loss at the bridge and unequal radiation of the string
/// and its overtones.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(super) struct Arrival {
    early: f32,
    stays: f32,
    contact: f32,
    low: f32,
    direct: f32,
    sustain: f32,
    passing: f32,
    loss: f32,
    rub: Rub,
    hollow: crate::filter::svf::Svf,
    cut: f32,
    ringing: f32,
    third: crate::filter::svf::Svf,
    emphasis: f32,
    guitar: bool,
    /// Brief emphasis of the high partials as a koto pick leaves.
    attack: f32,
    attack_fade: f32,
    fade: f32,
    band: crate::filter::svf::Svf,
    coefficients: Option<[crate::filter::svf::Coefficients; 3]>,
}

/// Initial dip and rise time, gain of the fundamental and the rest,
/// time for the fast motion to fade and the share that remains.
fn response(instrument: Instrument, hz: f32, v: f32) -> (f32, f32, f32, f32, f32, f32) {
    let motion = |dip, rise: f32, decay, drop: f32| (dip, rise * (2. - v), 1., 1., decay, 1. - drop * (0.5 + 0.5 * v));
    match instrument {
        Instrument::NylonGuitar => {
            let bass = ((190. - hz) / 95.).clamp(0., 1.);
            let upper = ((hz - 165.) / 44.).clamp(0., 1.);
            let middle = ((347. - hz) / 96.).clamp(0., 1.) * upper;
            (
                0.78,
                0.0026 + 0.0008 * (1. - v) + 0.017 * bass,
                0.93 - 0.67 * bass,
                0.84 - 0.50 * upper - 0.057 * middle,
                0.275 - 0.125 * middle,
                0.695 - 0.445 * bass - (0.535 + 0.096 * v) * middle,
            )
        }
        Instrument::Harp => {
            let bass = ((228. - hz) / 130.).clamp(0., 1.);
            let bright = ((hz - 655.) / 332.).clamp(0., 1.);
            let very_low = ((133. - hz) / 66.).clamp(0., 1.);
            let middle = ((hz - 179.) / 69.).clamp(0., 1.) * (1. - bright);
            let quick = 0.082 + 0.094 * (1. - v);
            let base = 0.37 + 0.16 * (1. - v);
            (
                0.87,
                0.006 + 0.016 * very_low + 0.009 * bright,
                0.95 - 0.68 * bass - 0.255 * very_low,
                0.93 - 0.17 * bass,
                quick + 0.064 * bright + 0.058 * middle,
                base + (0.957 - base) * bass - (base - 0.125) * bright,
            )
        }
        // The higher steel strings lose more of their initial
        // energy. Fit the levels at half a second and one second.
        Instrument::SteelGuitar => {
            let middle = ((hz - 120.) / 65.).clamp(0., 1.);
            let top = ((hz - 590.) / 300.).clamp(0., 1.);
            (0.38, 0.002, 1., 1., 0.36, 0.72 - 0.31 * middle - 0.29 * top)
        }
        // Depth of the initial dip, rise time, time for the fast
        // motion to fade, and the share lost with it.
        Instrument::Lute => motion(0.48, 0.0024, 0.09, 0.30),
        Instrument::Koto => motion(0.61, 0.0026, 0.12, 0.18),
        Instrument::Kora => motion(0.52, 0.0020, 0.065, 0.26),
    }
}

impl Arrival {
    /// The bridge releases its strongly coupled motion sooner. Its
    /// nearest low resonance can shorten the note considerably.
    pub(super) fn new(s: &Settings, hz: f32, rate: f32, velocity: f32) -> Self {
        if s.technique != Technique::Normal || s.body == 0. {
            return Self::default();
        }
        let v = velocity.clamp(0., 1.);
        let (strength, seconds, low, other, fade, floor) = response(s.instrument, hz, v);
        let mix = s.body.min(USUAL_BODY) / USUAL_BODY;
        let tau = seconds.min(0.012 * s.rings()).max(0.0007);
        let guitar = s.instrument == Instrument::NylonGuitar;
        let harp = s.instrument == Instrument::Harp;
        let mut a = Self {
            guitar,
            attack: if s.instrument == Instrument::Koto {
                mix * (0.6 + 0.8 * s.hardness) * 2.0
            } else {
                0.0
            },
            attack_fade: if s.instrument == Instrument::Koto {
                (-1. / (rate * 0.024)).exp()
            } else {
                0.0
            },
            fade,
            ringing: if guitar {
                let waist = ((hz - 153.) / 39.).clamp(0., 1.) * ((322. - hz) / 66.).clamp(0., 1.);
                (0.03 + waist * (0.126 + 0.148 * v)) * mix
            } else {
                0.
            },
            rub: Rub::new(hz, rate, s, v, mix),
            cut: mix
                * if guitar {
                    0.56
                } else if harp {
                    0.39
                } else {
                    0.
                },
            emphasis: mix
                * if guitar {
                    0.13 + 0.30 * ((hz - 229.) / 100.).clamp(0., 1.)
                } else if harp {
                    (1.67 - 1.41 * ((hz - 260.) / 270.).clamp(0., 1.)).max(0.0)
                } else {
                    0.
                },
            early: mix * strength,
            stays: (-1. / (rate * tau)).exp(),
            contact: 0.1 * mix,
            direct: 1. + (other - 1.) * mix,
            low: (low - other) * mix,
            sustain: 1. - (1. - floor) * mix,
            passing: (1. - floor) * mix,
            loss: (-1. / (rate * fade * s.ring)).exp(),
            ..Self::default()
        };
        a.tune(hz, s.ring, rate);
        a
    }

    /// A new grain for a sounding hand only.
    pub(super) fn contact_seed(&mut self, seed: u32) -> bool {
        if self.rub.done() {
            return false;
        }
        self.rub.seed = seed;
        true
    }

    /// Pitch follows the moving string. The soundboard stays put.
    pub(super) fn tune(&mut self, hz: f32, ring: f32, rate: f32) {
        if self.fade == 0. {
            return;
        }
        self.loss = (-1. / (rate * self.fade * ring)).exp();
        let (target, width) = if self.guitar {
            (4190., 0.92)
        } else if self.attack != 0.0 {
            ((9. * hz).min(4200.), 1.1)
        } else {
            (hz * 3., 0.24)
        };
        let (lower, q) = if self.guitar {
            (835., 0.64)
        } else {
            ((2. * hz).min(0.39 * rate), 0.29)
        };
        let base = crate::filter::svf::Coefficients::new(hz.min(0.38 * rate), 0.26, rate);
        let b = crate::filter::svf::Coefficients::new(lower, q, rate);
        let next = crate::filter::svf::Coefficients::new(target.min(0.38 * rate), width, rate);
        if self.coefficients.is_none() {
            self.emphasis *= next.damping();
            self.cut *= b.damping();
        }
        self.coefficients = Some([base, next, b]);
    }

    /// Blend the first push with the string as the board takes up the load.
    #[inline]
    pub(super) fn tick(&mut self, wave: f32, contact: f32, stopping: f32) -> f32 {
        let Some([cf, next, b]) = self.coefficients else {
            return wave;
        };
        let rem = self.early;
        self.passing = flushed(self.passing * self.loss);
        let first = 0.26 * self.band.tick(wave, cf).band;
        let mut body = wave * self.direct + self.low * first;
        self.band.flush();
        // The guitar and harp have two extra bands throughout the note.
        if self.cut != 0.0 {
            body += self.emphasis * self.third.tick(wave, next).band;
            body -= self.cut * self.hollow.tick(body, b).band;
            self.third.flush();
            self.hollow.flush();
        } else if self.attack > 1e-5 {
            // The koto needs only the band at the start. Give up
            // some of the plain wave to leave room for the pick.
            body += self.attack * (self.third.tick(wave, next).band - 0.28 * body);
            self.third.flush();
            self.attack *= self.attack_fade;
        }
        let held = self.sustain + self.passing;
        // When the rub has stopped, adding its positive zero still gives
        // the same sign of zero as the full calculation.
        let settled = rem == 0.0 && self.rub.done();
        if settled && stopping == 0.0 && self.ringing == 0.0 {
            return held * body + 0.0;
        }
        let colour = body - 0.42 * stopping * (body - first);
        let over = (wave - first) * self.direct * self.ringing * (1. - held);
        if settled {
            return held * colour + over + 0.0;
        }
        self.early = flushed(rem * self.stays);
        held * ((1. - rem) * colour + self.contact * rem * contact) + over + self.rub.tick(stopping)
    }
}

/// Finger rub in two bands. The higher one fades first.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Rub {
    filters: [crate::filter::svf::Svf; 3],
    cf: [Option<crate::filter::svf::Coefficients>; 2],
    level: f32,
    keep: f32,
    level2: f32,
    keep2: f32,
    seed: u32,
}
impl Rub {
    /// The motion starts as the hand lets the string go. Leave out a
    /// band if its centre is too high for the current sample rate.
    fn new(hz: f32, rate: f32, s: &Settings, v: f32, mix: f32) -> Self {
        let high = ((hz - 133.) / 190.).clamp(0., 1.);
        // The hard pick favours the short, high band. The finger
        // leaves more of the second band as it comes off the string.
        let (first, second) = match s.instrument {
            Instrument::NylonGuitar => (0.0028 + 0.0062 * high, 0.00039 + 0.00079 * high),
            Instrument::Harp => (0.0025, 0.00056),
            Instrument::SteelGuitar => {
                let high = ((hz - 260.) / 160.).clamp(0., 1.);
                (0.014 + 0.042 * high, 0.002 + 0.004 * high)
            }
            Instrument::Lute => (0.0015, 0.00038),
            Instrument::Koto => (0.039, 0.0025),
            Instrument::Kora => (0.0017, 0.00065),
        };
        // A lighter pull also makes less of a scrape per unit of force.
        // Our fit to the three strengths of the Iowa G string (2026).
        let rub = match s.instrument {
            Instrument::NylonGuitar => 1. - 0.24 * (1. - v),
            Instrument::Harp => 1.,
            Instrument::SteelGuitar => 0.18 + 0.82 * v * v,
            _ => 0.5 + 0.5 * v,
        };
        let level = first * v * rub * mix * (rate / 7200.).sqrt();
        let level2 = second * v * rub * mix * (rate / 3560.).sqrt();
        let length = s.ring.sqrt() / (1. + s.damp * s.damp * 4.);
        Self {
            cf: [7200., 3560.].map(|f| {
                if f < rate * 0.42 {
                    Some(crate::filter::svf::Coefficients::new(f, 1.08, rate))
                } else {
                    None
                }
            }),
            level: level * (0.2 + 1.6 * s.hardness),
            level2,
            keep: (-1. / (rate * 0.011 * length)).exp(),
            keep2: (-1. / (rate * 0.076 * length)).exp(),
            seed: super::FIRST_TOUCH,
            ..Self::default()
        }
    }

    /// Both bands have reached the end of the contact sound.
    #[inline]
    fn done(&self) -> bool {
        self.level2 < 1e-8 && self.level < 1e-8
    }

    /// Sound against the top of the instrument, independent of the string loop.
    #[inline]
    fn tick(&mut self, stop: f32) -> f32 {
        if self.done() {
            return 0.;
        }
        let n = crate::noise::next_white(&mut self.seed);
        self.level = flushed(self.level * self.keep * (1. - stop));
        self.level2 = flushed(self.level2 * self.keep2 * (1. - stop));
        let mut x = 0.;
        if self.level > 0.
            && let Some(cf) = self.cf[0]
        {
            let a = self.filters[0].tick(n, cf).band;
            x += self.level * self.filters[1].tick(a, cf).band;
        }
        if let Some(cf) = self.cf[1] {
            x += self.level2 * self.filters[2].tick(n, cf).band;
        }
        x
    }
}
