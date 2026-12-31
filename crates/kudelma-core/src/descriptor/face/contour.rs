//! The contour form of the Transfer curve archetype: the shape a gate
//! starts, laid out on a time axis, with a part that a player drags for each
//! stage, and a dot where voice 1 is (module-faces.md, The contour form). Plain
//! data and arithmetic with no allocation, so the app and the tests share
//! one picture of the shape.

use kudelma_dsp::envelope::fall;

/// Most stages one contour has: delay, attack, hold, decay, the plateau, and
/// release.
pub const CONTOUR_STAGES: usize = 6;

/// The share of the axis a sustain plateau takes, whatever the times
/// (module-faces.md, The contour form, The axis).
pub const PLATEAU_SHARE: f32 = 0.25;

/// A stage of a contour, as the module's display value `place` numbers it:
/// the stage's number plus how far through it the envelope is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContourPart {
    /// The wait before the attack.
    Delay = 1,
    /// The rise to 1.
    Attack = 2,
    /// The stay at 1.
    Hold = 3,
    /// The fall to the sustain level.
    Decay = 4,
    /// The held level while the gate is high: the plateau.
    Sustain = 5,
    /// The fall to 0 after the gate closes.
    Release = 6,
    /// The rise of a function generator, from its input to 1.
    Rise = 7,
    /// A function generator's stay at 1: a plateau while it holds, and else
    /// the corner between the rise and the fall.
    Top = 8,
    /// The fall of a function generator, back to its input.
    Fall = 9,
}

impl ContourPart {
    /// The part numbered `number` in the `place` display value, if any: 0
    /// is idle, which has none.
    pub const fn from_number(number: u32) -> Option<Self> {
        Some(match number {
            1 => Self::Delay,
            2 => Self::Attack,
            3 => Self::Hold,
            4 => Self::Decay,
            5 => Self::Sustain,
            6 => Self::Release,
            7 => Self::Rise,
            8 => Self::Top,
            9 => Self::Fall,
            _ => return None,
        })
    }

    /// The word a screen reader hears for it: "Voice 1: decay."
    pub const fn word(self) -> &'static str {
        match self {
            Self::Delay => "delay",
            Self::Attack => "attack",
            Self::Hold => "hold",
            Self::Decay => "decay",
            Self::Sustain => "sustain",
            Self::Release => "release",
            Self::Rise => "rise",
            Self::Top => "top",
            Self::Fall => "fall",
        }
    }
}

/// One stage of the drawn shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContourStage {
    /// Which stage it is.
    pub part: ContourPart,
    /// How long it lasts, in seconds. A plateau's is ignored: it takes
    /// `PLATEAU_SHARE` of the axis.
    pub seconds: f32,
    /// The level it starts at, from 0 to 1.
    pub from: f32,
    /// The level it ends at.
    pub to: f32,
    /// True for a timed stage the Curve parameter bends.
    pub bends: bool,
    /// True for a plateau: a level held for as long as something else says,
    /// so it has a share of the axis and no time.
    pub held: bool,
}

impl ContourStage {
    /// A stage of `seconds` from `from` to `to`, bent when `bends`. A
    /// sustain is a plateau.
    pub const fn new(part: ContourPart, seconds: f32, from: f32, to: f32, bends: bool) -> Self {
        Self {
            part,
            seconds,
            from,
            to,
            bends,
            held: matches!(part, ContourPart::Sustain),
        }
    }

    /// `part` as a plateau at `level`.
    pub const fn plateau(part: ContourPart, level: f32) -> Self {
        let mut stage = Self::new(part, 0.0, level, level, false);
        stage.held = true;
        stage
    }
}

/// A contour: the stages a module's parameters give, in the order they run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contour {
    stages: [ContourStage; CONTOUR_STAGES],
    count: usize,
    /// The bend of each timed stage, from `kudelma_dsp::envelope::power`.
    pub power: f32,
    /// True when its rise and its fall repeat ([`Contour::repeat`]).
    pub loops: bool,
}

/// The part of a contour that repeats, on its axes from 0 to 1. It reaches up
/// to 1 (module-faces.md, The contour form, The part that repeats).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContourRepeat {
    /// Where the first rise passes `level`.
    pub start: f32,
    /// Where the fall ends.
    pub end: f32,
    /// The level that the fall ends at, and the next round starts from.
    pub level: f32,
}

/// Where each stage lies on the axis, from 0 at the left to 1 at the right:
/// the start of each stage, and the end of the last.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContourAxis {
    /// The seconds the timed stages span across the axis's timed share.
    pub seconds: f32,
    starts: [f32; CONTOUR_STAGES + 1],
}

impl Contour {
    /// An empty contour with the bend `power`.
    pub const fn new(power: f32) -> Self {
        Self {
            stages: [ContourStage::new(ContourPart::Delay, 0.0, 0.0, 0.0, false); CONTOUR_STAGES],
            count: 0,
            power,
            loops: false,
        }
    }

    /// Adds `stage` at the end; a stage past the most is dropped.
    pub fn push(&mut self, stage: ContourStage) {
        if let Some(slot) = self.stages.get_mut(self.count) {
            *slot = stage;
            self.count += 1;
        }
    }

    /// Its stages, in order.
    pub fn stages(&self) -> &[ContourStage] {
        &self.stages[..self.count]
    }

    /// True when it has a plateau.
    pub fn has_plateau(&self) -> bool {
        self.stages().iter().any(|s| s.held)
    }

    /// The seconds its timed stages last: what the axis spans, less the
    /// plateau's share.
    pub fn seconds(&self) -> f32 {
        let timed = self.stages().iter().filter(|s| !s.held);
        timed.map(|s| s.seconds.max(0.0)).sum()
    }

    /// Its axis, spanning `seconds` of timed stages: its own
    /// [`Contour::seconds`], or the span the face held when a drag began
    /// (module-faces.md, The contour form, The axis holds still during a
    /// drag). A contour of no time at all spreads its stages evenly.
    pub fn axis(&self, seconds: f32) -> ContourAxis {
        let plateau = if self.has_plateau() { PLATEAU_SHARE } else { 0.0 };
        let timed_share = 1.0 - plateau;
        let mut starts = [0.0; CONTOUR_STAGES + 1];
        let mut at = 0.0;
        for (i, stage) in self.stages().iter().enumerate() {
            starts[i] = at;
            at += if stage.held {
                plateau
            } else if seconds > 0.0 {
                stage.seconds.max(0.0) / seconds * timed_share
            } else {
                0.0
            };
        }
        starts[self.count] = at;
        ContourAxis { seconds, starts }
    }

    /// The level of stage `index` at `x` through it, from 0 to 1.
    pub fn level_in(&self, index: usize, x: f32) -> f32 {
        let Some(stage) = self.stages().get(index) else {
            return 0.0;
        };
        let x = x.clamp(0.0, 1.0);
        // A rise and a fall both go `1 - fall` of their way, as the sound's
        // attack and decay do (`kudelma_dsp::envelope`).
        let gone = if stage.bends { 1.0 - fall(x, self.power) } else { x };
        stage.from + (stage.to - stage.from) * gone
    }

    /// The stage of `part`, if it has one.
    fn stage(&self, part: ContourPart) -> Option<usize> {
        self.stages().iter().position(|s| s.part == part)
    }

    /// The rise and the fall of the part that repeats, for a contour that
    /// loops.
    fn round(&self) -> Option<[usize; 2]> {
        let either = |a, b| self.stage(a).or_else(|| self.stage(b));
        self.loops.then_some(())?;
        Some([
            either(ContourPart::Attack, ContourPart::Rise)?,
            either(ContourPart::Decay, ContourPart::Fall)?,
        ])
    }

    /// How far through its rise, stage `index`, the shape passes `level`. A
    /// bent rise has no simple inverse, so it halves the way until the steps
    /// are far smaller than a pixel.
    fn passes(&self, index: usize, level: f32) -> f32 {
        if level <= self.level_in(index, 0.0) {
            return 0.0;
        }
        if level >= self.level_in(index, 1.0) {
            return 1.0;
        }
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..20 {
            let middle = (low + high) * 0.5;
            if self.level_in(index, middle) < level {
                low = middle;
            } else {
                high = middle;
            }
        }
        high
    }

    /// Where stage `index` is on the axis, `progress` of the way through it.
    fn across(axis: &ContourAxis, index: usize, progress: f32) -> f32 {
        axis.starts[index] + (axis.starts[index + 1] - axis.starts[index]) * progress
    }

    /// The part that repeats, for a contour that loops: from where the first
    /// rise passes the level that the fall ends at, to the end of the fall.
    pub fn repeat(&self, axis: &ContourAxis) -> Option<ContourRepeat> {
        let [rise, fall] = self.round()?;
        let level = self.stages[fall].to;
        Some(ContourRepeat {
            start: Self::across(axis, rise, self.passes(rise, level)),
            end: axis.starts[fall + 1],
            level,
        })
    }

    /// Where the handle of `part` stands, `[x, y]` from 0 to 1: at the end
    /// of its stage, or for the sustain at the middle of the plateau, at its
    /// level. A contour that loops has no plateau, so there it is the middle of
    /// the part that repeats, at the level that part goes down to.
    pub fn handle(&self, axis: &ContourAxis, part: ContourPart) -> Option<[f32; 2]> {
        if part == ContourPart::Sustain {
            if let Some(i) = self.stage(part) {
                return Some([Self::across(axis, i, 0.5), self.stages[i].from]);
            }
            if let Some(round) = self.repeat(axis) {
                return Some([(round.start + round.end) * 0.5, round.level]);
            }
        }
        let i = self.stage(part)?;
        Some([axis.starts[i + 1], self.stages[i].to])
    }

    /// Where the dot for `place` stands, `[x, y]` from 0 to 1: on the stage of
    /// its part, `progress` of the way through it. A contour that loops has no
    /// plateau, so there the sustain's progress goes through a repeated round,
    /// a third each for its rise, its stay at 1, and its fall. A repeated rise
    /// starts at the level the fall ends at, and its dot is where the first rise
    /// has the level it plays. `None` at idle or for a stage the contour does
    /// not draw.
    pub fn dot(&self, axis: &ContourAxis, place: f32) -> Option<[f32; 2]> {
        if !place.is_finite() || place < 1.0 {
            return None;
        }
        let part = ContourPart::from_number(place as u32)?;
        let progress = place.fract();
        let on = |i: usize, progress: f32| Some([Self::across(axis, i, progress), self.level_in(i, progress)]);
        if let Some(i) = self.stage(part) {
            return on(i, progress);
        }
        let [rise, fall] = self.round().filter(|_| part == ContourPart::Sustain)?;
        let through = progress * 3.0;
        match through as usize {
            0 => {
                let from = self.stages[fall].to;
                let level = from + (1.0 - from) * self.level_in(rise, through);
                Some([Self::across(axis, rise, self.passes(rise, level)), level])
            }
            1 => on(self.stage(ContourPart::Hold)?, through.fract()),
            _ => on(fall, through.fract()),
        }
    }

    /// Points along the piece of the shape that `part` sets, as
    /// [`Contour::points`] gives the whole. The sustain of a contour that loops
    /// has no plateau: its piece is the level itself, across the part that
    /// repeats. None for a piece of no width.
    pub fn part(&self, axis: &ContourAxis, part: ContourPart, per_stage: usize, out: &mut Vec<[f32; 2]>) {
        if let Some(i) = self.stage(part) {
            if axis.starts[i + 1] > axis.starts[i] {
                self.stage_points(axis, i, per_stage, out);
            }
        } else if part == ContourPart::Sustain
            && let Some(round) = self.repeat(axis).filter(|round| round.end > round.start)
        {
            out.extend([[round.start, round.level], [round.end, round.level]]);
        }
    }

    /// Points along the whole shape, `[x, y]` from 0 to 1, left to right:
    /// `per_stage` points across each stage with width, and its corners.
    pub fn points(&self, axis: &ContourAxis, per_stage: usize, out: &mut Vec<[f32; 2]>) {
        for i in 0..self.count {
            self.stage_points(axis, i, per_stage, out);
        }
    }

    /// The points of stage `i` alone, both its corners among them.
    fn stage_points(&self, axis: &ContourAxis, i: usize, per_stage: usize, out: &mut Vec<[f32; 2]>) {
        let (a, b) = (axis.starts[i], axis.starts[i + 1]);
        let steps = if self.stages[i].bends && b > a {
            per_stage.max(1)
        } else {
            1
        };
        for k in 0..=steps {
            let x = k as f32 / steps as f32;
            out.push([a + (b - a) * x, self.level_in(i, x)]);
        }
    }
}

impl ContourAxis {
    /// The seconds the timed part of the axis covers.
    pub fn seconds(&self) -> f32 {
        self.seconds
    }

    /// Where stage `index` starts on the axis, from 0 to 1.
    pub fn start(&self, index: usize) -> f32 {
        self.starts.get(index).copied().unwrap_or(1.0)
    }
}

#[cfg(test)]
mod tests;
