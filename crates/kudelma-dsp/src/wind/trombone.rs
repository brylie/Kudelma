//! Tenor trombone. Slide travel adds twice its length of pipe.
//! The F attachment and plunger each move while a note sounds.
//! The lips follow Fletcher (1999), sections 3 and 7. The change
//! to the outgoing wave follows Hirschberg et al. (1996).

use super::Play;
use super::air::{Band, MovingBand, Vibration, ease};
use super::breath::Breath;
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample,
};
use crate::filter::flushed;
/// Controls of the trombone. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.
    pub pressure: f32,
    /// Slide travel, 0 to 620 mm.
    pub slide: f32,
    /// Lip slur, -1 to 1.
    pub lip_slur: f32,
    /// F trigger, 0 to 1.
    pub trigger: f32,
    /// Plunger, 0 to 1.
    pub plunger: f32,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: 0.6,
            slide: 0.0,
            lip_slur: 0.0,
            trigger: 0.0,
            plunger: 0.0,
        }
    }
}

impl Settings {
    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.0).contains(&self.pressure));
        debug_assert!((0.0..=620.0).contains(&self.slide));
        debug_assert!((-1.0..=1.0).contains(&self.lip_slur));
        debug_assert!((0.0..=1.0).contains(&self.trigger));
        debug_assert!((0.0..=1.0).contains(&self.plunger));
    }
}

/// Pressure for the normal attack, in percent.
const NORMAL: f32 = 0.6;

/// Main bell peak with a steady lip.
const PEAK: f32 = 756.0;

/// The peak gain of the bell's band response is its quality factor.
const BELL_Q: f32 = 0.75;

/// A slide distance in millimetres adds twice that length to a
/// 2960 mm air column. The F loop lowers an open note five semitones.
#[inline]
fn length(slide: f32, trigger: f32) -> f32 {
    1.0 + slide / 1480.0 + 0.33484 * trigger
}

/// Pulse width and projection change most across the low register.
/// A held key uses the same values through a glissando.
#[derive(Debug, Clone, Copy, Default)]
struct Bore {
    hz: f32,
    middle: f32,
    level: f32,
    speed: f32,
    air: f32,
    motion: f32,
}

impl Bore {
    /// Low notes fill slowly. A stronger jet of air is audible
    /// above the middle of the range.
    #[inline]
    fn at(&mut self, hz: f32) -> Self {
        if self.hz != hz {
            let high = ((hz - 150.0) / 110.0).clamp(0.0, 1.0);
            let lower = ((hz - 80.0) / 100.0).min(1.0);
            *self = Self {
                hz,
                middle: lower * ((550.0 - hz) / 250.0).min(1.0),
                level: (218.0 / hz).sqrt(),
                speed: 1.0 + 0.72 * high,
                air: 0.031 + 0.003 * high,
                motion: 0.132 - 0.065 * high + 0.003 * lower,
            };
        }
        *self
    }
}

/// What reaches the bell as the slide player releases the tongue.
/// The width of the pulse and its strength settle at different rates.
#[derive(Debug, Clone, Copy)]
struct Attack {
    lock: f32,
    tongue: f32,
    round: f32,
    strength: f32,
    body: f32,
    width: f32,
    lower: f32,
    throat: f32,
    upper: f32,
    speed: f32,
}

impl Bore {
    /// Each register takes a different time to fill. The first
    /// bend and the air around it leave together.
    #[inline]
    fn attack(self, age: f32, velocity: f32, loud: f32, edge: f32, medium: f32) -> Attack {
        let key = self.hz;
        let start = settling(age, 0.035, 0.267);
        let lock = (1.0 - age / 0.16).max(0.0);
        let high = ((key - 135.0) / 110.0).clamp(0.0, 1.0);
        let upper = ((key - 212.0) / 47.0).clamp(0.0, 1.0);
        let soft = high * (1.0 - velocity);
        // At the top the tube fills quickly. Let more through
        // straight away, even on a light tongue.
        let top = ((key - 370.0) / 140.0).clamp(0.0, 1.0);
        let attack = 1.0 - (0.82 - 0.45 * high - 0.282 * soft + (0.127 * high - 0.063) * edge - 0.17 * top) * start
            + 0.054 * lock;
        let attack = attack * (1.0 - (0.42 + 0.37 * loud) * high * (1.0 - 0.9 * upper) * settling(age, 0.031, 0.081));
        let tongue = settling(age, 0.032, 0.145);
        let gentle = (1.0 - edge) * (1.0 - 0.40 * high);
        let centre = high * (1.0 - upper);

        // The tongue releases first. The upper partials keep
        // growing as the long air column fills.
        let fill = 0.47 * tongue + 0.53 * settling(age, 0.125, 0.405);
        // In the middle register the soft attack has much less
        // distance to travel. The ring settles just after the tongue.
        let effort = settling(velocity, 0.25, 0.63);
        let light = (1.0 - settling(age, 0.030, 0.091)) * self.middle.powi(2) * effort;
        let fill = fill * (1.0 - 0.97 * light);
        let spread = 1.0
            - (0.225 + 0.41 * gentle + 0.26 * centre - 0.29 * upper * (1.0 - loud))
                * fill
                * (1.0 - (0.5 - 0.4 * high) * edge);

        // A soft high note needs a prompt start. Lower down,
        // a strong note takes longer to build its full weight.
        let body = 1.0 - (0.2 + 0.13 * medium * centre) * settling(age, 0.17, 0.362)
            + ((0.21 + 0.39 * edge) * (1.0 - high) - 0.11 * high - 0.24 * centre + 0.25 * upper * (1.0 - loud)) * start;
        let lift = 0.094 * upper + edge * (0.10 * (1.0 - high) - 0.36 * centre);
        let body = body * (1.0 + lift * settling(age, 0.082, 0.18) * (1.0 - settling(age, 0.024, 0.061)));

        // The bore sets the pulse width after the tongue lifts.
        // On lower notes the change in the upper harmonics comes later.
        let middle = self.middle;
        let width = 456.0 + 0.32 * key + (424.0 + 277.0 * middle) * loud + (786.0 + 2080.0 * middle) * edge;
        let lower = ((139.0 - key) / 42.0).clamp(0.0, 1.0);
        let tip = ((key - 445.0) / 79.0).clamp(0.0, 1.0);
        let throat = upper * ((391.0 - key) / 79.0).clamp(0.0, 1.0);
        let filling = settling(age, 0.135, 0.348);
        let clear = 1.0 - filling;
        let width = width
            * (1.0
                + clear
                    * (edge * (0.004 + 0.322 * lower + 0.143 * throat + 0.339 * tip)
                        + upper * (1.0 - loud) * (0.12 + 0.23 * throat - 0.11 * tip)
                        - 0.179 * medium * (0.98 * lower + upper - throat)))
            * spread
            * (1.0 + medium * (0.073 * upper - 0.115 * middle) - 0.038 * upper * edge);

        // Let that early edge through without the weight of a loud
        // note, especially as the player climbs above middle C.
        let width = width * (1.0 + 0.176 * (0.5 + 0.5 * high) * light * filling);
        let climb = ((key - 279.0) / 86.0).clamp(0.0, 1.0);
        let body = body * (1.0 - 0.19 * effort * (0.19 + 0.81 * climb) * settling(age, 0.145, 0.31));

        // Keep the first sound prompt. Give the strong upper
        // partials longer to build as the tube fills.
        let round = 1.0 - (0.161 + 0.219 * velocity - 0.18 * soft - 0.085 * top) * start;
        let release = 0.12 * upper * (1.0 + edge) - 0.332 * edge;
        let swell = upper * (0.04 * (1.0 - throat) + 0.05 * loud);
        Attack {
            lock,
            tongue,
            round: round + release * tongue - 0.12 * upper * loud * filling,
            strength: attack * (1.0 - swell * filling),
            body,
            width,
            lower,
            throat,
            upper,
            speed: 1.0 + 0.21 * high + 0.085 * soft + 0.17 * top,
        }
    }
}

/// How the player supports a note once the tongue lets go.
/// The coefficients fit the changes in the Iowa scales. See the
/// held trombone comparison in the moving harmonics study.
#[derive(Debug, Clone, Copy)]
struct Support {
    /// How far the lip leans into the pulse.
    lean: f32,
    /// Change in pulse width independent of pressure.
    flex: f32,
    /// Leave room for the high notes to swell.
    room: f32,
    /// Air still driving the pulse.
    drive: f32,
}

/// Lower notes settle early. On higher notes the player can lean
/// into a swell before the air runs low. Its timing follows the
/// breath. A cable driving the breath can shape its own swell.
#[inline]
fn support(normal: f32, velocity: f32, age: f32, spent: f32, intensity: f32, focus: f32) -> Support {
    let high = ((normal - 245.0) / 95.0).clamp(0.0, 1.0);
    let centre = ((normal - 117.0) / 80.0).clamp(0.0, 1.0) * (1.0 - high);
    let rise = 1.0 - settling(age, 0.165, 0.43);
    // Give the tongue time to let go before the lips settle.
    let set = high * rise * settling(age, 0.35, 1.0);
    // Use up the support sooner on a soft, high note. The crest
    // reaches one at two thirds of this part of the breath.
    let phase = (spent * (1.0 + (0.25 + 0.57 * high) * (1.0 - velocity).powi(2))).min(1.0);
    let crest = 6.75 * phase * phase * (1.0 - phase);
    let soft = 1.0 - velocity;
    let push = 1.0 - intensity * intensity;
    let swell = crest * (0.34 * soft + (0.64 * centre + high) * (0.62 + 0.58 * push));
    let effort = phase * phase * (1.0 - (0.33 + 0.272 * velocity * velocity) * high);
    let lean = 0.103 * focus - (0.29 - 0.04 * push) * effort - 0.13 * set + 0.102 * swell;
    // Lip opening can change while the player holds the level.
    // The effect is strongest in the middle register.
    let rest = rise * (0.062 * centre + (0.077 + 0.096 * soft * soft) * high);
    let flex = centre * ((0.096 + 0.061 * push) * crest - (0.23 - 0.13 * velocity * velocity) * effort)
        + high * ((0.030 + 0.038 * soft) * crest - 0.139 * effort)
        - rest;
    Support {
        lean,
        flex,
        room: 1.0 - 0.175 * rise * high,
        drive: 1.0 - (0.235 + 0.135 * centre * velocity) * effort - 0.11 * set + 0.139 * swell + 0.41 * flex,
    }
}

/// A broad bell peak. The plunger keeps the lower partials and
/// lets less of the sharp edge through the narrowing gap.
#[derive(Debug, Clone, Copy)]
struct Player {
    breath: Breath,
    mouth: Embouchure<11>,
    vibration: Vibration,
    stops: lips::Stops<1>,
    air: lips::Air,
    rush: Band,
    lips: Lips,
    bore: Bore,
    bell: MovingBand,
    closed: f32,
    roll: f32,
    level: f32,
    rise: f32,
    body: f32,
    cut: f32,
    wave: lips::Wavefront,
}

impl Player {
    /// Start with the slide in first position and the valve open.
    fn new(rate: f32) -> Self {
        let bell = MovingBand::new(rate, PEAK);
        Self {
            stops: lips::Stops::new(rate, 0.012),
            rush: Band::new(rate, 2450.0, 0.76),
            air: lips::Air::new(rate, 0.000151, 387_651),
            mouth: Embouchure::new(
                rate,
                871_244,
                [1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, bell.warp(0.0), 0.0, 0.0],
            ),
            vibration: Vibration::new(rate, 0.008, 0.097),
            breath: Breath::with_release(rate, 0.195).with_motion(2.0, 0.75),
            lips: Lips::new(rate, 1160.0).with_fall(0.06),
            bore: Bore::default(),
            bell,
            closed: 0.0,
            roll: per_sample(0.00029, rate),
            level: 0.0,
            rise: per_sample(0.077, rate),
            body: 0.0,
            cut: per_sample(0.000059, rate),
            wave: lips::Wavefront::new(rate, 42.5e-6),
        }
    }

    /// The last part of the breath takes the edge off the pulse.
    /// A lighter tongue and a harder attack both change as the air runs low.
    #[inline]
    fn blow(&mut self, velocity: f32, trigger: f32, covered: f32, drift: f32) -> [f32; 11] {
        let age = self.breath.age();
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        self.mouth.tick(|focus, tension, opening, grain| {
            let contact = self.stops.contact([trigger]);

            let spent = 1.0 - self.breath.support(1.0);
            let intensity = ((velocity - 0.66) * 2.5).clamp(-1.0, 1.0);
            let Support {
                lean,
                flex,
                room,
                drive,
            } = support(normal, velocity, age, spent, intensity, focus);
            let change = 0.62 * lean + 0.9 * flex + 0.057 * opening + 0.027 * grain + 0.010 * tension;
            // Keep the aperture through release. Closing quickly
            // brings up the lowest harmonic as the others fall.
            let released = self.breath.held_pressure - pressure;
            let shape = pressure + 0.86 * released;
            // The bell hears the faster change in the lip while
            // the rest of the tube is still filling.
            let nominal = NORMAL * Breath::strength(velocity);
            let push = shape - nominal;
            let (body, surge) = self.vibration.relative(self.lips.energy(), lips::energy_at(nominal));
            let set = (nominal + 0.24 * velocity - 0.54) * 3.30;
            let loud = ease(set + 1.38 * ease(push, 0.0, 0.34), 0.953, 0.066).max(0.0);
            let key = normal.clamp(80.0, 525.0);
            let bore = self.bore.at(key);
            let middle = bore.middle;
            let edge = loud * loud * loud;
            let edge_motion = 0.132 * push + 0.052 * (body - 1.0) + 0.105 * surge;
            let gain = bore.level
                * (0.761 + 0.207 * push + 0.091 * (velocity - 0.68) + (0.092 - 0.066 * middle) * (edge - 0.7))
                * (0.525 + 0.16 * edge + 0.24 * middle * edge)
                * (1.0 + bore.motion * drift);
            let gain = gain
                * (1.0 - 0.91 * released)
                * (1.0
                    + (0.076 + 0.019 * edge) * opening
                    + 0.041 * grain
                    + 0.014 * tension
                    + (0.395 + 0.41 * loud) * lean);
            let medium = 4.0 * loud * (1.0 - loud);
            let entrance = bore.attack(age, velocity, loud, edge, medium);
            let fresh = (1.0 - body).clamp(0.0, 1.0);
            let throat = entrance.throat;
            let lift = (0.12 + 0.43 * entrance.lower) * surge - (0.12 - 0.11 * entrance.lower) * fresh;
            let shift = 0.22 * edge_motion
                + 0.0015 * grain
                + 0.007 * opening
                + 0.003 * tension
                + middle * (0.018 * drift + 0.006 * grain);
            let warp = self.bell.warp(shift);
            // The rush of air outlasts the tongue on a long tube.
            // At the top there is less of it behind the note.
            let long = 1.0 - entrance.upper;
            let stream = (0.82 + 0.65 * edge) * bore.air + (0.003 - 0.011 * middle) * loud + 0.011 * edge * long;
            let stream = stream * (1.0 + 0.39 * entrance.lower * (1.0 - edge).max(0.0));
            // On a strong note the air moves up out of the main bell peak.
            // Send that part of the same jet to the wider band instead.
            let fast = stream * edge.powi(2).min(1.0);
            let hiss = stream - 0.97 * fast
                + (0.10 - 0.046 * medium) * entrance.lock * entrance.lock * (1.0 - edge)
                + 0.041 * edge * entrance.tongue
                + long * (0.105 * (1.0 - loud) + 0.193 * edge) * entrance.tongue
                + 0.066 * covered
                + 0.09 * contact;
            [
                1.0 + centred(
                    0.00115 * drift + (0.00087 - 0.00036 * entrance.upper + 0.00015 * edge) * tension
                        - (0.00143 - 0.00049 * entrance.upper) * opening
                        - (0.00051 - 0.00052 * edge - 0.00045 * entrance.upper) * grain
                        - 0.00087 * focus
                        + 0.0024 * intensity * intensity * (spent - 0.28),
                ) + 0.007 * entrance.lock * entrance.lock,
                entrance.width
                    * (1.0
                        + change
                            * (0.86 + 0.48 * edge - 0.29 * entrance.lower - 0.22 * entrance.upper
                                + 0.19 * entrance.throat))
                    * entrance.round
                    * (1.0 + edge_motion + lift * (1.0 - throat) - (0.08 + 0.10 * (1.0 - edge)) * throat * fresh)
                    * (1.0 - 0.36 * covered),
                // Normalise the bell here to save a division per sample.
                // The fast air below bypasses the bell, so it keeps its gain.
                (gain / BELL_Q) * entrance.strength * entrance.body * (room - 0.034 * entrance.lower),
                (0.094
                    + (1.0 - 0.66 * entrance.lower - 0.3 * middle) * (0.024 * opening + 0.037 * grain + 0.048 * focus)
                    + 0.042 * entrance.throat * drift)
                    * (1.0 - 0.66 * entrance.lower),
                hiss * pressure,
                (0.50 + 0.38 * middle)
                    * (0.36 * loud + 0.93 * edge + 0.162 * medium)
                    * (1.0 + 0.69 * lean + 0.52 * edge_motion + 0.097 * opening + 0.064 * grain)
                    * (1.0 - 0.778 * edge * entrance.tongue),
                self.rise * bore.speed * entrance.speed,
                (pressure * 2.4).min(1.0) * drive,
                warp,
                ease(pressure, 0.66, 0.14),
                (0.88 * BELL_Q) * fast * pressure * (1.0 + 0.29 * middle - 0.12 * entrance.upper),
            ]
        })
    }
}

impl Player {
    #[inline]
    fn tick(&mut self, settings: &Settings, play: &Play, reflections: &mut lips::Return) -> f32 {
        settings.check();
        let Settings {
            pressure: breath,
            slide,
            lip_slur: lip,
            trigger,
            plunger,
        } = *settings;
        let mix = self.breath.stream(play);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        let valve = trigger;
        let covered = 4.0 * valve * (1.0 - valve);
        let cover = plunger;
        self.breath.tick(play, breath, 1.38 - 0.28 * cover);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let jump = self.lips.slur(lip, (normal / 58.27).max(2.0), play.strike);
        let [
            pitch,
            width,
            gain,
            reflect,
            hiss,
            bite,
            speed,
            target,
            warp,
            front,
            rush,
        ] = self.blow(play.velocity, trigger, covered, drift);
        let extension = length(slide, valve);
        let hz = normal * jump * (pitch - 0.022 * cover * cover) / extension;
        // A small part of the flow comes from the lips
        // themselves displacing air as they swing.
        let pulse = self.lips.buzz(hz, pressure, width, 0.025 * self.lips.energy());
        let pulse = reflections.ring(pulse, extension, reflect);
        // Change just the outgoing wave. It does not feed back
        // into the return that keeps the lips on their note.
        let steep = self.wave.tick(pulse, front);
        let jet = self.air.tick();
        let air = jet * hiss;
        let edge = self.rush.tick(jet);
        let open = self
            .bell
            .tick((1.0 - 0.66 * covered) * steep + air, warp, 1.0 / BELL_Q, 0.0);
        self.body = flushed(self.body + self.cut * (open - self.body));
        let open = open + bite * (open - self.body) + rush * edge;
        self.closed = flushed(self.closed + self.roll * (self.body - self.closed));
        self.level = flushed(self.level + speed * (target - self.level));
        gain * self.level * ((1.0 - 0.95 * cover) * open + 0.58 * cover * self.closed)
    }
}

/// A single tenor trombone with a wave returning from its flare.
#[derive(Debug)]
pub struct Trombone {
    player: Player,
    reflections: lips::Return,
}

impl Trombone {
    /// Prepare a quiet bore for the sample rate in Hz. Allocates the return line.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            player: Player::new(rate),
            reflections: lips::Return::new(rate, 58.27, 1290.0),
        }
    }

    /// The player's pressure and breath cycle after the last sample.
    #[inline]
    pub fn breath(&self) -> &Breath {
        &self.player.breath
    }

    /// Go back to rest without replacing the delay line.
    #[inline]
    pub fn reset(&mut self) {
        self.player = Player::new(self.breath().rate());
        self.reflections.reset();
    }

    /// Continue the note and its echoes if both players use the same rate.
    #[inline]
    pub fn copy_from(&mut self, other: &Self) -> bool {
        if self.breath().rate() != other.breath().rate() {
            return false;
        }
        self.player = other.player;
        self.reflections.copy_from(&other.reflections);
        true
    }

    /// Storage besides the player.
    #[inline]
    pub fn heap_bytes(&self) -> usize {
        self.reflections.bytes()
    }

    /// One sample of the instrument. Keep the controls in their documented ranges.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
        self.player.tick(settings, play, &mut self.reflections)
    }
}
