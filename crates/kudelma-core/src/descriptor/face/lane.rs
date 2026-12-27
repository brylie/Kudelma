//! What a lane face draws: gates that have a length, as boxes on a time axis
//! (module-faces.md, The lane form). The module publishes a [`LaneState`] as
//! its read-out (telemetry.md, Module read-outs), and says where each box
//! stands by its own sums, so the picture and the sound agree.

use super::FaceSpec;
use crate::Tempo;

/// What a module with a lane face measured, and what sounds now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LaneState {
    /// True while a gate goes out.
    pub high: bool,
    /// How many gates have gone out. It wraps round. A gate shorter than the
    /// time between two reads still moves it, so the face can show it.
    pub starts: u32,
    /// Where now is, in the module's own count: its face alone reads it.
    pub place: f32,
    /// What the module measured, in its own order: in seconds, or in the
    /// unit of its face's axis. 0 for a time not measured yet.
    pub times: [f32; 2],
    /// How the module runs now, in its own numbers, where its parameters do
    /// not say it: a transport that stands still, or a cable that decides.
    pub mode: u32,
}

impl LaneState {
    /// How many words its read-out has.
    pub const WORDS: usize = 6;

    /// Writes the state into a read-out's words. It allocates nothing, so a
    /// module calls it on the audio thread.
    pub fn write(&self, words: &mut [u32]) {
        let state = [
            u32::from(self.high),
            self.starts,
            self.place.to_bits(),
            self.times[0].to_bits(),
            self.times[1].to_bits(),
            self.mode,
        ];
        for (word, value) in words.iter_mut().zip(state) {
            *word = value;
        }
    }

    /// Reads the state back from a read-out's words. A read-out the module
    /// has not written yet is all 0, which is nothing measured.
    pub fn read(words: &[u32]) -> Self {
        let word = |at: usize| words.get(at).copied().unwrap_or(0);
        let number = |at: usize| f32::from_bits(word(at));
        Self {
            high: word(0) != 0,
            starts: word(1),
            place: number(2),
            times: [number(3), number(4)],
            mode: word(5),
        }
    }
}

/// What a box on a lane face stands for, which sets its row and its look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaneGate {
    /// A gate that came in: hollow, in the upper row.
    In,
    /// The gate expected next: hollow and dim, in the upper row.
    Next,
    /// A gate that goes out: filled, in the lower row.
    Out,
    /// A gate that did not go out, where its handle still stands: hollow and
    /// dim, in the lower row.
    Unplayed,
    /// More gates than the face draws: the next one, which fades away.
    More,
}

/// One gate on the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaneBox {
    /// What it stands for.
    pub kind: LaneGate,
    /// Where it starts, from the left end of the axis.
    pub from: f32,
    /// Where it ends, from the left end of the axis.
    pub to: f32,
}

/// How a lane face's boxes stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LaneRows {
    /// Two rows: what comes in above, what goes out below.
    #[default]
    Two,
    /// One row as high as the picture: every gate goes out.
    One,
    /// One row of events, which have no length: each is a small square with
    /// its middle where the event is.
    Events,
}

/// A line across the picture where the grid has a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaneLine {
    /// Where it stands, from the left end of the axis.
    pub at: f32,
    /// True where an event goes out on it.
    pub lit: bool,
}

/// What a module's picture is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct LaneAsk<'a> {
    /// The module's parameters.
    pub params: &'a [f32],
    /// The transport's tempo.
    pub tempo: Tempo,
    /// What the module measured, and what sounds now.
    pub state: LaneState,
}

/// The picture of a lane face.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaneScene {
    /// How long the axis is, in seconds or in the module's own unit: every
    /// other place in the picture is in the same one.
    pub window: f32,
    /// Every gate, in the order they are drawn.
    pub boxes: Vec<LaneBox>,
    /// The lines of the grid, from left to right.
    pub lines: Vec<LaneLine>,
    /// The wait before a gate goes out, as its start and its end.
    pub wait: Option<[f32; 2]>,
    /// Where each handle stands, in handle order: `None` for one that sets
    /// nothing now.
    pub handles: Vec<Option<f32>>,
    /// The length that the handles divide, where it can be too short to drag
    /// in: they show only where it is wide enough on the tile.
    pub cycle: Option<f32>,
    /// The box that sounds while [`LaneState::high`], by its index, and where
    /// now is.
    pub now: Option<(usize, f32)>,
    /// Where now is in a picture that shows it while nothing sounds too.
    pub playhead: Option<f32>,
    /// What stands beside the gate that came in: "In 84.0 ms".
    pub came: String,
    /// The words under the rows.
    pub words: String,
    /// What a screen reader hears of the settings, in sentences.
    pub settings: Vec<String>,
    /// What it hears of what the module measured, in sentences.
    pub measured: String,
}

/// What a lane face needs from its module (module-faces.md, The lane form).
#[derive(Debug, Clone, Copy)]
pub struct LaneDraw {
    /// The picture, on the control thread.
    pub scene: fn(&LaneAsk<'_>) -> LaneScene,
    /// How the boxes stand.
    pub rows: LaneRows,
    /// The value of handle `usize`'s parameter that puts the handle at a
    /// place on the axis.
    pub value_at: fn(&LaneAsk<'_>, usize, f32) -> f32,
    /// Pairs of handles of which a mode shows one, so the keyboard focus
    /// moves from one to the other.
    pub swaps: &'static [(usize, usize)],
    /// The display value that is high while the picture moves, so the app
    /// asks for frames only then.
    pub moving: &'static str,
}

impl LaneDraw {
    /// Checks a lane face: it reads what moves it, each handle is a time
    /// along the axis, and each pair names two of them.
    pub(crate) fn check(&self, face: &FaceSpec) -> Result<(), String> {
        if !face.reads.contains(&self.moving) {
            return Err(format!("a lane face moves by `{}`, so it must read it", self.moving));
        }
        if face.handles.iter().any(|h| h.across.is_some() || h.level) {
            return Err("each handle of a lane face is a time, along the axis".to_string());
        }
        let count = face.handles.len();
        if self.swaps.iter().any(|&(a, b)| a >= count || b >= count || a == b) {
            return Err("a lane face swaps two of its own handles".to_string());
        }
        Ok(())
    }
}

impl PartialEq for LaneDraw {
    /// By the display it reads, its rows, and its pairs: a function address is not a
    /// stable identity across codegen units.
    fn eq(&self, other: &Self) -> bool {
        self.moving == other.moving && self.swaps == other.swaps && self.rows == other.rows
    }
}

/// The axis for boxes that end at `last` seconds: the shortest of 1, 2, and
/// 5 times a power of ten milliseconds that leaves a tenth of itself free
/// after them (module-faces.md, The window in seconds).
pub fn lane_window(last: f32) -> f32 {
    let wanted = if last.is_finite() {
        f64::from(last.max(0.0)) / 0.9
    } else {
        0.0
    };
    // A hair of room, so a time that fits exactly is not pushed a step up by
    // the last bit of the sum.
    let step = (0..12)
        .flat_map(|power| [1.0, 2.0, 5.0].map(|step| step * 1e-3 * 10_f64.powi(power)))
        .find(|step| step * (1.0 + 1e-6) >= wanted);
    step.unwrap_or(wanted) as f32
}

#[cfg(test)]
mod tests;
