//! The contour form of the Transfer curve archetype: the shape a gate
//! starts, laid out on a time axis, with a part that a player drags for each
//! stage, and a dot where voice 1 is (module-faces.md, The contour form). Plain
//! data and arithmetic with no allocation, so the app and the tests share
//! one picture of the shape.

use kudelma_dsp::envelope::fall;

/// Most stages one contour has: delay, attack, hold, decay, the plateau or
/// one looped cycle of three, and release.
pub const CONTOUR_STAGES: usize = 9;

/// The share of the axis a sustain plateau takes, whatever the times
/// (module-faces.md, The contour form, The axis).
pub const PLATEAU_SHARE: f32 = 0.25;

/// The share of the axis kept for the start of the next round of a contour
/// that loops (module-faces.md, The contour form, A rise and a fall).
pub const NEXT_SHARE: f32 = 0.25;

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
    /// True for a stage of a looped cycle, drawn after the first: the
    /// handles and the dot stand on the first stage of their part.
    pub again: bool,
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
            again: false,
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
    /// True when it starts again at its end, so the start of the next round
    /// is drawn after a seam.
    pub loops: bool,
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
        let next = if self.loops { NEXT_SHARE } else { 0.0 };
        let timed_share = 1.0 - plateau - next;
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

    /// Where the next round starts on the axis, for a contour that loops.
    pub fn seam(&self, axis: &ContourAxis) -> Option<f32> {
        self.loops.then(|| axis.start(self.count))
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

    /// The first stage of `part` that is not a looped repeat.
    fn first(&self, part: ContourPart) -> Option<usize> {
        self.stages().iter().position(|s| s.part == part && !s.again)
    }

    /// The start of the next round of a contour that loops, up to the axis's
    /// end, as [`Contour::points`] gives a round. Empty for one that does not
    /// loop, and where a held axis leaves the seam past its end.
    pub fn next_points(&self, axis: &ContourAxis, per_stage: usize, out: &mut Vec<[f32; 2]>) {
        let Some(seam) = self.seam(axis).filter(|&seam| seam > 0.0 && seam < 1.0) else {
            return;
        };
        let mut round = Vec::new();
        self.points(axis, per_stage, &mut round);
        for [x, y] in round {
            let x = x + seam;
            if x <= 1.0 {
                out.push([x, y]);
                continue;
            }
            // The line stops at the edge, on its own slope.
            if let Some(&[from, level]) = out.last().filter(|p| p[0] < 1.0) {
                out.push([1.0, level + (y - level) * (1.0 - from) / (x - from)]);
            }
            return;
        }
    }

    /// Where the handle of `part` stands, `[x, y]` from 0 to 1: at the end
    /// of its stage, or for the sustain at the middle of the plateau, at its
    /// level. A contour with no plateau puts the sustain at the decay's end.
    pub fn handle(&self, axis: &ContourAxis, part: ContourPart) -> Option<[f32; 2]> {
        if part == ContourPart::Sustain
            && let Some(i) = self.first(ContourPart::Sustain)
        {
            let x = (axis.starts[i] + axis.starts[i + 1]) * 0.5;
            return Some([x, self.stages[i].from]);
        }
        let part = if part == ContourPart::Sustain {
            ContourPart::Decay
        } else {
            part
        };
        let i = self.first(part)?;
        Some([axis.starts[i + 1], self.stages[i].to])
    }

    /// Where the dot for `place` stands, `[x, y]` from 0 to 1: on the first
    /// stage of its part, `progress` of the way through it. A looped cycle has
    /// no plateau, so there the sustain's progress goes through the repeated
    /// stages, an equal share each. `None` at idle or for a stage the contour
    /// does not draw.
    pub fn dot(&self, axis: &ContourAxis, place: f32) -> Option<[f32; 2]> {
        if !place.is_finite() || place < 1.0 {
            return None;
        }
        let part = ContourPart::from_number(place as u32)?;
        let mut progress = place.fract();
        let i = match self.first(part) {
            Some(i) => i,
            None if part == ContourPart::Sustain => {
                let repeats = self.stages().iter().filter(|stage| stage.again).count();
                progress *= repeats as f32;
                let nth = progress as usize;
                progress = progress.fract();
                self.stages()
                    .iter()
                    .enumerate()
                    .filter(|(_, stage)| stage.again)
                    .nth(nth)?
                    .0
            }
            None => return None,
        };
        let x = axis.starts[i] + (axis.starts[i + 1] - axis.starts[i]) * progress;
        Some([x, self.level_in(i, progress)])
    }

    /// Points along the piece of the shape that `part` sets, as
    /// [`Contour::points`] gives the whole: the first stage of the part, or for
    /// the sustain of a looped cycle, which has no plateau, every repeat of the
    /// cycle, which goes up and down with it. None for a stage of no width.
    pub fn part(&self, axis: &ContourAxis, part: ContourPart, per_stage: usize, out: &mut Vec<[f32; 2]>) {
        let repeats = part == ContourPart::Sustain && self.first(part).is_none();
        for (i, stage) in self.stages().iter().enumerate() {
            let is_its = if repeats {
                stage.again
            } else {
                self.first(part) == Some(i)
            };
            if is_its && axis.starts[i + 1] > axis.starts[i] {
                self.stage_points(axis, i, per_stage, out);
            }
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
