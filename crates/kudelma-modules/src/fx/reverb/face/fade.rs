//! What the Reverb's face draws: the sound of the left side as it fades, time
//! to the right and pitch upward (reverb.md, The picture).
//!
//! The lengths, the reflections, the damping, and Spring's bounces come from
//! the numbers and the code the sound uses. The rest is drawing: the soft
//! swells, how bright a level looks, and Shimmer's wisps. The spec says which
//! is which. It runs on the control thread, when a setting changes.

use super::super::{CLOUD, HALL_SHAPE, MOST_PREDELAY, Reverb, SHAPES, SHIMMER, SPRING, SPRING_ROUND_TRIP, TAP_SEEDS};
use kudelma_core::DecayPicture;
use kudelma_dsp::filter::svf;
use kudelma_dsp::random::scatter;
use kudelma_dsp::reverb::spring::{Cascade, LOW_COEFFICIENT, LOW_STAGES, TRANSITION_HZ, stretch};
use kudelma_dsp::reverb::{Absorber, Absorption, BUTTERWORTH, Taps, tap_level};

/// The points across and up. They are blended evenly between, so there are as
/// few as show Spring's bounces apart.
const COLUMNS: usize = 99;
const ROWS: usize = 36;
/// The well the picture is worked out for. Every length below is a share of
/// it, so a face of another size stretches the same picture.
const WELL: [f64; 2] = [392.0, 140.0];
/// Where the picture starts with no pre-delay, across.
const START: f64 = 14.0;
/// How far the longest pre-delay moves the start.
const GAP: f64 = 40.0;
/// How wide the longest decay is.
const TAIL: f64 = 326.0;
/// Where the highest pitch stands from the top, and how far under it the
/// lowest one is.
const TOP: f64 = 8.0;
const TALL: f64 = 106.0;
/// The longest decay, at the end of the time scale, in seconds.
const LONGEST: f64 = 60.0;
/// The lowest and the highest pitch, in Hz, and the pitch at which the scale
/// turns from even to a scale of octaves.
const LOWEST_HZ: f64 = 40.0;
const SPAN_HZ: f64 = 11_000.0;
const BEND_HZ: f64 = 2500.0;
/// The brightness at which the picture counts as faded, for its outline.
const FADED: f64 = 0.22;
/// The rows and the columns the outline is looked for on: fewer than the
/// picture's, as it is worked out again on every frame in which an assignment
/// moves a value.
const OUTLINE_ROWS: usize = 17;
const OUTLINE_COLUMNS: usize = 66;
/// The rows the outline runs between, from the foot: past them the picture
/// fades out at every setting.
const OUTLINE_SPAN: [f64; 2] = [0.14, 0.92];

/// Bends `x` smoothly from 0 at `from` to 1 at `to`.
fn smooth(from: f64, to: f64, x: f64) -> f64 {
    let x = ((x - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A bell of height 1 round 0.
fn bell(x: f64) -> f64 {
    (-x * x).exp()
}

/// The time scale, from 0 at the start towards 1: nearly even at first, then
/// closer and closer, so a short decay has room and 60 s still fits.
fn spread(seconds: f64) -> f64 {
    let bent = seconds.max(0.0).powf(0.8);
    bent / (bent + 1.6)
}

/// Seconds after the start at a place on the time scale, or endless past it.
fn unspread(place: f64) -> f64 {
    if place >= 0.999 {
        return f64::INFINITY;
    }
    (1.6 * place / (1.0 - place)).powf(1.25)
}

/// The pitch, in Hz, at `up`: 0 at the lowest and 1 at the highest.
fn pitch_at(up: f64) -> f64 {
    BEND_HZ * ((up * (SPAN_HZ / BEND_HZ).ln_1p()).exp() - 1.0) + LOWEST_HZ
}

/// Where the pitch `hz` stands, from 0 to 1.
fn place_of(hz: f64) -> f64 {
    ((hz - LOWEST_HZ) / BEND_HZ).ln_1p() / (SPAN_HZ / BEND_HZ).ln_1p()
}

/// A fixed number from 0 to 1 for a corner of the swells' pattern.
fn corner(x: i32, y: i32, layer: u32) -> f64 {
    let word = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663) ^ layer;
    f64::from(scatter(word)) / 4_294_967_296.0
}

/// A soft, fixed pattern from 0 to 1: value noise, a random number at each
/// corner of a grid and a smooth blend between.
fn pattern(x: f64, y: f64, layer: u32) -> f64 {
    let (left, foot) = (x.floor(), y.floor());
    let (u, v) = (smooth(0.0, 1.0, x - left), smooth(0.0, 1.0, y - foot));
    let (i, j) = (left as i32, foot as i32);
    let along = |j: i32| corner(i, j, layer) * (1.0 - u) + corner(i + 1, j, layer) * u;
    along(j) * (1.0 - v) + along(j + 1) * v
}

/// How each pass takes the high sounds.
enum Damping {
    /// The network's absorption, for a line of this many samples.
    Lines(Absorption, f64),
    /// Spring's low-pass, at this cutoff in Hz, on each pass of this many
    /// seconds.
    Spring(f32, f64),
}

/// One of Shimmer's copies: where its pitch stands, where it comes from, and
/// how it begins and ends along the tail.
struct Copy {
    index: usize,
    place: f64,
    from: f64,
    begins: f64,
    ends: f64,
}

/// What the picture reads: the module's numbers at these settings.
struct Fade {
    mode: u32,
    decay: f64,
    rate: f64,
    diffusion: f64,
    /// How far the outline sways.
    sway: f64,
    /// How wide a swell is, in the well's pixels.
    swell: f64,
    /// Where the tail starts, across.
    start: f64,
    /// Seconds the sound takes to fill the space.
    fill: f64,
    /// Each early reflection: its time after the pre-delay, its level, and
    /// the pitch it is drawn at.
    early: Vec<[f64; 3]>,
    damping: Damping,
    /// Spring's low chain, which bends each bounce.
    chain: Option<Cascade>,
    copies: Vec<Copy>,
    shimmer: f64,
    /// True to leave out the swells, the bounces, and the reflections, for the
    /// outline.
    plain: bool,
}

/// One row's numbers, which hold at every time.
#[derive(Clone, Copy)]
struct Pitch {
    /// How bright the pitch is at its start.
    first: f64,
    /// How many dB a second it falls.
    fall: f64,
    hz: f64,
}

impl Fade {
    /// What the picture reads at these parameters.
    fn new(params: &[f32], rate: f64) -> Self {
        let share = |index: usize| f64::from(params[index].clamp(0.0, 1.0));
        let mode = Reverb::mode_of(params[Reverb::MODE]);
        let decay = decay_of(params[Reverb::DECAY]);
        let size = share(Reverb::SIZE);
        let diffusion = share(Reverb::DIFFUSION);
        let scale = Reverb::tap_scale(params[Reverb::SIZE]);
        let index = Reverb::shape_index(mode);
        let shape = &SHAPES[index.unwrap_or(HALL_SHAPE)];
        // One line stands for the eight: the middle of their lengths.
        let mean = (shape.lines.0 * shape.lines.1).sqrt() * scale;
        let trip = SPRING_ROUND_TRIP * scale;
        let chain = (mode == SPRING).then(|| Cascade::new(LOW_COEFFICIENT, stretch(rate), LOW_STAGES));
        let damping = match &chain {
            Some(chain) => Damping::Spring(
                Reverb::spring_cutoff(params[Reverb::DAMPING].clamp(0.0, 1.0)),
                trip + chain.delay_at(0.0) / rate,
            ),
            None => {
                let length = mean * rate;
                Damping::Lines(
                    Absorber::new(rate).absorption(length, decay, share(Reverb::DAMPING)),
                    length,
                )
            }
        };
        // Shimmer's wisps stand where its reflections would.
        let early = index.filter(|_| mode != SHIMMER).map_or_else(Vec::new, |index| {
            let taps = Taps::stratified(TAP_SEEDS[index], shape.taps.0, shape.taps.1, shape.taps.2);
            (0..taps.count())
                .map(|i| {
                    let after = taps.seconds(i) * scale;
                    let pitch = 0.12 + 0.7 * corner(i as i32, 7, TAP_SEEDS[HALL_SHAPE]);
                    [after, f64::from(tap_level(after)), pitch]
                })
                .collect()
        });
        let diffusers: f64 = shape.diffusers.iter().sum::<f64>() * 1.3;
        let round = if mode == SPRING { trip } else { mean };
        let blur = if mode == CLOUD { 0.05 } else { 0.0 };
        let fill = 0.004 + diffusers * diffusion + blur + 0.95 * round;
        let wide = match mode {
            CLOUD => 1.3,
            0 => 0.6,
            _ => 1.0,
        };
        let shimmer = if mode == SHIMMER {
            share(Reverb::SHIMMER).sqrt()
        } else {
            0.0
        };
        Self {
            mode,
            decay,
            rate,
            diffusion,
            sway: share(Reverb::MODULATION).powf(1.4) * 0.10,
            swell: 36.0 + 30.0 * size * wide,
            start: start_of(params[Reverb::PREDELAY]),
            // A short tail is not dimmed by its own swell.
            fill: fill.min(0.07 * decay),
            early,
            damping,
            chain,
            copies: if mode == SHIMMER { copies(params) } else { Vec::new() },
            shimmer,
            plain: false,
        }
    }

    /// The same with no swell, no bounce, and no reflection, for the outline.
    fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// The seconds after the start at `x` across the well.
    fn after(&self, x: f64) -> f64 {
        let past = x - self.start;
        if past < 0.0 {
            past / 200.0
        } else {
            unspread(past / TAIL * spread(LONGEST))
        }
    }

    /// The slow swells inside the glow, from about -0.5 to 0.5, `px` past the
    /// start and `up` the pitch scale: a fixed pattern, as wide as Size.
    fn air(&self, px: f64, up: f64) -> f64 {
        let (x, y) = (px / self.swell, up * TALL / self.swell * 1.5);
        let q = pattern(x * 0.7 + 3.0, y * 0.7 + 1.0, 0x61);
        let slow = pattern(x - y * 0.55 + q * 1.1, y + q * 0.9, 0x62);
        let fine = pattern(x * 2.1 - y * 0.8 + q * 1.6, y * 1.9 - q, 0x63);
        smooth(0.12, 0.88, slow * 0.68 + fine * 0.32) - 0.5
    }

    /// What holds at the pitch `hz` at every time.
    fn pitch(&self, hz: f64) -> Pitch {
        // An even note holds a little less of each higher octave.
        let note = 1.0 - 0.9 * (hz / 500.0).log2().max(0.0) / 60.0;
        let fall = match &self.damping {
            Damping::Lines(absorption, length) => absorption.fall_db(*length, hz, self.rate),
            Damping::Spring(cutoff, trip) => {
                let hz = hz.min(0.45 * self.rate);
                let low = svf::magnitude_db(svf::Response::Low, *cutoff, BUTTERWORTH, hz as f32, self.rate as f32);
                60.0 / self.decay - f64::from(low) / trip
            }
        };
        Pitch {
            first: 1.12 * note.max(0.0).powf(2.5),
            fall,
            hz,
        }
    }

    /// How bright the place `px` past the start and `up` the pitch scale is,
    /// `after` seconds after the start, before the edges of the well.
    fn level(&self, after: f64, px: f64, up: f64) -> f64 {
        if after < 0.0 || after > self.decay * 1.02 {
            return 0.0;
        }
        let air = |px: f64, up: f64| if self.plain { 0.0 } else { self.air(px, up) };
        let sway = self.sway * (core::f64::consts::TAU * 1.1 * px / 150.0).sin() * smooth(0.0, 30.0, px);
        let up = up + sway + 0.035 * air(px * 0.8 + 90.0, 0.4) * (1.2 - self.diffusion);
        let pitch = self.pitch(pitch_at(up.max(0.0)));
        // It thins out over the whole of its own decay, and faster the more
        // the damping takes.
        let left = (1.0 - spread(after) / spread(60.0 / pitch.fall)).clamp(0.0, 1.0);
        let thin = 1.4 * (pitch.fall * self.decay / 60.0).powf(0.8);
        let level = pitch.first * left.powf(thin);
        if let Some(chain) = &self.chain {
            return self.bounces(chain, after, &pitch, level) * (1.0 + 0.5 * air(px, up));
        }
        let deep = 1.5 * (1.0 - 0.72 * self.diffusion) * smooth(0.0, 14.0, px);
        let tail = level * (1.0 - (-after / self.fill).exp()) * (1.0 + deep * air(px, up));
        if self.mode == SHIMMER {
            let wisps: f64 = self
                .copies
                .iter()
                .map(|copy| self.wisp(copy, after, px, up, &air))
                .sum();
            return tail * (1.0 - 0.42 * self.shimmer) + 0.80 * self.shimmer * wisps;
        }
        if self.plain {
            return tail;
        }
        tail + 0.16 * self.reflections(after, up) * level
    }

    /// Spring's bounces at one pitch: a bright place each time the sound comes
    /// round, later at the pitches its chain holds back, and a plain blend
    /// where they are too close to tell apart.
    fn bounces(&self, chain: &Cascade, after: f64, pitch: &Pitch, level: f64) -> f64 {
        let Damping::Spring(_, pass) = self.damping else {
            return level;
        };
        let trip = pass - chain.delay_at(0.0) / self.rate;
        let hz = pitch.hz.min(0.45 * self.rate);
        let held = chain.delay_at(core::f64::consts::TAU * hz / self.rate) / self.rate;
        let step = (spread(after + 0.01) - spread(after)) / spread(LONGEST) * TAIL / 0.01;
        let close = if self.plain {
            1.0
        } else {
            smooth(15.0, 6.0, trip * step)
        };
        let mut lit = 0.62;
        if close < 1.0 {
            let wide = (trip + held) * 0.34 + 0.005;
            // Bounce n leaves the chain for the (n + 1)th time. Only those
            // near this moment show.
            let first = ((after - held - 4.0 * wide) / (trip + held)).ceil().max(0.0) as usize;
            let last = ((after - held + 4.0 * wide) / (trip + held)).floor().max(0.0) as usize;
            let apart: f64 = (first..=last)
                .map(|n| bell((after - (n as f64 + 1.0) * held - n as f64 * trip) / wide))
                .sum();
            lit = apart.min(1.0) * (1.0 - close) + 0.62 * close;
        }
        // The low chain's sound ends at its transition.
        let over = if pitch.hz > TRANSITION_HZ {
            (TRANSITION_HZ / pitch.hz).powf(2.2)
        } else {
            1.0
        };
        level * (0.56 + 0.44 * lit) * over * (1.0 - (-after / 0.006).exp()) * 1.1
    }

    /// The early reflections: a soft patch at each one's time.
    fn reflections(&self, after: f64, up: f64) -> f64 {
        let sum: f64 = (self.early.iter())
            .map(|&[time, level, pitch]| {
                let wide = 0.010 + 0.17 * time * (0.5 + 0.7 * self.diffusion);
                level * bell((after - time) / wide) * bell((up - pitch) / 0.2)
            })
            .sum();
        1.0 - (-0.9 * sum).exp()
    }

    /// One of Shimmer's copies: a wisp that bends from the copy before it to
    /// its own pitch, narrows, and fades.
    fn wisp(&self, copy: &Copy, after: f64, px: f64, up: f64, air: &impl Fn(f64, f64) -> f64) -> f64 {
        let along = spread(after) / spread(self.decay);
        let (n, begins) = (copy.index as f64, copy.begins);
        let comes = smooth(begins, begins + 0.30, along);
        let drift = 0.05 * air(px * 0.8 + 40.0 * n, 0.2 + 0.1 * n) * (1.0 + along);
        let place = copy.from + (copy.place - copy.from) * smooth(begins - 0.05, begins + 0.32, along) + drift;
        let wide = (0.075 + 0.075 * copy.place) * (1.1 - 0.5 * along);
        let left = (1.0 - along / copy.ends).clamp(0.0, 1.0).powf(1.05);
        let first = if copy.index == 0 { 0.35 } else { 1.0 };
        comes * left * first * bell((up - place) / wide) * (1.0 + 0.9 * air(px + 31.0 * n, up))
    }

    /// How bright the point `x` across and `y` down the well is, from 0 to 1,
    /// with every side of the picture faded out.
    fn bright(&self, x: f64, y: f64) -> f64 {
        let (px, up) = (x - self.start, 1.0 - (y - TOP) / TALL);
        let sides = smooth(-0.10, 0.40, up) * smooth(1.10, 0.74, up) * smooth(-4.0, 14.0, px);
        if sides <= 0.0 {
            return 0.0;
        }
        1.0 - (-2.1 * self.level(self.after(x), px, up).max(0.0) * sides).exp()
    }
}

/// The decay the picture draws, in seconds, at this setting.
fn decay_of(decay: f32) -> f64 {
    f64::from(decay.clamp(0.1, 60.0))
}

/// Where the tail starts, across the well: the pre-delay on a short scale of
/// its own, so a long one never presses a short tail into a line.
fn start_of(predelay: f32) -> f64 {
    let predelay = f64::from(predelay.clamp(0.0, MOST_PREDELAY));
    let most = (f64::from(MOST_PREDELAY) / 0.1).ln_1p();
    START + GAP * (predelay / 0.1).ln_1p() / most
}

/// Shimmer's copies at these settings: each an interval past the one before,
/// from the lowest sounds up or from the highest down, as far as the picture
/// goes (rule 18).
fn copies(params: &[f32]) -> Vec<Copy> {
    // Octave up, fifth up, octave down, in the module's order.
    let (first, octaves, pace) = match Reverb::interval_of(params[Reverb::INTERVAL]) {
        0 => (300.0, 1.0, 1.0),
        1 => (300.0, 1.5f64.log2(), 0.6),
        _ => (3600.0, -1.0, 1.0),
    };
    let hz = |n: usize| first * 2f64.powf(octaves * n as f64);
    (0..8)
        .take_while(|&n| (90.0..=11_000.0).contains(&hz(n)))
        .map(|n| Copy {
            index: n,
            place: place_of(hz(n)),
            from: place_of(hz(n.saturating_sub(1))),
            begins: 0.085 * n as f64 * pace,
            // They end at different places, so there is no wall.
            ends: 1.02 - 0.035 * ((n * 3) % 5) as f64,
        })
        .collect()
}

/// The picture at these parameters.
pub(super) fn picture(params: &[f32], rate: f64) -> DecayPicture {
    let fade = Fade::new(params, rate);
    let at = |i: usize, count: usize, size: f64| i as f64 / (count - 1) as f64 * size;
    let points = (0..ROWS)
        .flat_map(|row| (0..COLUMNS).map(move |column| (column, row)))
        .map(|(column, row)| {
            let y = at(row, ROWS, WELL[1]);
            let hue = smooth(0.02, 0.95, 1.0 - (y - TOP) / TALL) * 0.97;
            [fade.bright(at(column, COLUMNS, WELL[0]), y) as f32, hue as f32]
        })
        .collect();
    DecayPicture {
        columns: COLUMNS,
        points,
        outline: outline(params, rate),
        ends: [across(fade.start), light(times(params), 1.0)],
    }
}

/// A place across the well as a share of it.
fn across(x: f64) -> f32 {
    (x / WELL[0]) as f32
}

/// The pre-delay and the decay as they are set: what [`light`] takes.
fn times(params: &[f32]) -> [f32; 2] {
    [params[Reverb::PREDELAY], params[Reverb::DECAY]]
}

/// Where the light stands when it has run `share` of the decay, at this
/// pre-delay and this decay.
pub(super) fn light([predelay, decay]: [f32; 2], share: f32) -> f32 {
    let after = f64::from(share.clamp(0.0, 1.0)) * decay_of(decay);
    across(start_of(predelay) + TAIL * spread(after) / spread(LONGEST))
}

/// The outermost line round the picture where it has faded, with the swells,
/// the bounces, and the reflections left out, so it is as calm as the shape:
/// up the start, then down the end. Empty where nothing is as bright as that.
pub(super) fn outline(params: &[f32], rate: f64) -> Vec<[f32; 2]> {
    let fade = Fade::new(params, rate).plain();
    let end = f64::from(light(times(params), 1.0)) * WELL[0];
    let from = fade.start - 4.0;
    let step = (end + 6.0 - from) / (OUTLINE_COLUMNS - 1) as f64;
    let (mut starts, mut ends) = (Vec::new(), Vec::new());
    for row in 0..OUTLINE_ROWS {
        let share = row as f64 / (OUTLINE_ROWS - 1) as f64;
        let up = OUTLINE_SPAN[0] + (OUTLINE_SPAN[1] - OUTLINE_SPAN[0]) * share;
        let y = TOP + (1.0 - up) * TALL;
        let bright: Vec<f64> = (0..OUTLINE_COLUMNS)
            .map(|i| fade.bright(from + step * i as f64, y))
            .collect();
        let over = |level: &f64| *level >= FADED;
        let (Some(first), Some(last)) = (bright.iter().position(over), bright.iter().rposition(over)) else {
            continue;
        };
        // Where the brightness passes the line between two columns.
        let cross = |dim: usize, lit: usize| {
            let part = (FADED - bright[dim]) / (bright[lit] - bright[dim]);
            from + step * (dim as f64 + (lit as f64 - dim as f64) * part)
        };
        let up = (1.0 - y / WELL[1]) as f32;
        let left = first.checked_sub(1).map_or(from, |dim| cross(dim, first));
        let right = if last + 1 < OUTLINE_COLUMNS {
            cross(last + 1, last)
        } else {
            end
        };
        starts.push([across(left), up]);
        ends.push([across(right), up]);
    }
    close_gaps(&mut ends);
    let first = starts.first().copied();
    starts.into_iter().chain(ends.into_iter().rev()).chain(first).collect()
}

/// Leaves out each point of the end past which the picture reaches both above
/// and below it, so the line goes from tip to tip round Shimmer's wisps and
/// not in between them. An end with one tip stays as it is.
fn close_gaps(ends: &mut Vec<[f32; 2]>) {
    let all = ends.clone();
    let reach = |points: &[[f32; 2]]| points.iter().fold(0.0_f32, |most, point| most.max(point[0]));
    let mut row = 0;
    ends.retain(|point| {
        let gap = point[0] < reach(&all[..row]).min(reach(&all[row + 1..]));
        row += 1;
        !gap
    });
}

#[cfg(test)]
mod tests;
