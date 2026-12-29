//! Scenes: a module that sets the controls of other modules (ADR-0113).
//!
//! Spec: `docs/design/scene.md`.
//!
//! The work is in four places:
//!
//! - **The module** decides when a scene starts and how much of the change is
//!   done. It answers through [`SceneDriver`].
//! - **The engine** sets the values, on the 32-frame grid (`engine/scenes.rs`).
//! - **The compiler** finds every place a value goes to (`compile/scenes.rs`),
//!   so the audio thread searches for nothing.
//! - **The controller** copies the values back into the graph
//!   (`controller/scenes.rs`), through the [`SceneTable`] of this file.
//!
//! [`SceneTable`] has one cell for each parameter a scene can set. A cell holds
//! the latest value and a count of its writes, in one atomic word. So the last
//! value of a morph is never lost, however slow the reader is. For a picked
//! parameter the cell is the one record of what plays: MIDI writes to it too,
//! and a screen edit leaves its token there, so the controller can tell which
//! came last.

mod bar;

pub use bar::{SCENE_ENDS, SceneBar};
pub(crate) use bar::{end_of, end_value};

use crate::SavedValue;
use crate::graph::ModuleId;
use crate::transport::TransportInfo;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Two values this near on the knob's travel count as the same. A value goes to
/// the knob's travel and back with a rounding error.
pub const SCENE_NEAR: f32 = 1e-4;

/// The most scenes one Scene module holds.
pub const MAX_SCENES: usize = 8;
/// The most controls one Scene module holds.
pub const MAX_SCENE_CONTROLS: usize = 64;
/// Cells in the engine's table: the controls of all Scenes of a patch, each
/// counted once, and for each Scene module its own parameters and a value of
/// "Now" for each of its controls.
pub(crate) const SCENE_CELLS: usize = 4096;

/// How a control goes along its way to the next scene (scene.md, Curves).
/// Every curve goes from 0 to 1 and only rises, so the start and the end are
/// the same with each of them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SceneCurve {
    /// The same speed all the way.
    #[default]
    Even,
    /// Slow first, then faster.
    SlowStart,
    /// Fast first, then slower.
    SlowEnd,
    /// Slow at the start and at the end.
    SlowBoth,
}

impl SceneCurve {
    /// Every curve, in the order of [`Self::NAMES`].
    pub const ALL: [Self; 4] = [Self::Even, Self::SlowStart, Self::SlowEnd, Self::SlowBoth];

    /// The names of the curves, for the module's choices and for patch files.
    pub const NAMES: &'static [&'static str] = &["Even", "Slow start", "Slow end", "Slow both ends"];

    /// Its name in [`Self::NAMES`].
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// The curve called `name`.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|curve| curve.name() == name)
    }

    /// The part of the way that is done when the part `t` of the time is gone,
    /// both from 0 to 1.
    pub fn at(self, t: f32) -> f32 {
        match self {
            Self::Even => t,
            Self::SlowStart => t * t,
            Self::SlowEnd => 1.0 - (1.0 - t) * (1.0 - t),
            Self::SlowBoth => t * t * (3.0 - 2.0 * t),
        }
    }
}

/// One control that a Scene sets, with its value in each scene.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneControl {
    /// The module whose parameter it is.
    pub target: ModuleId,
    /// Parameter index on [`Self::target`].
    pub param: usize,
    /// The stored value of each scene, as a patch file holds it: a choice by
    /// its name. So a control of a module that this build does not have keeps
    /// its values too.
    pub values: Vec<SavedValue>,
    /// Its own curve in every change. Without one it follows the module's.
    pub curve: Option<SceneCurve>,
    /// Its value at an end of the bar that is "Now". `None` before there was
    /// one.
    pub now: Option<SavedValue>,
}

/// What one Scene module stores: its scenes and its controls.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneList {
    /// The name of each scene. An empty one is called by its letter.
    pub names: Vec<String>,
    /// The controls, in the order they were picked.
    pub controls: Vec<SceneControl>,
}

impl Default for SceneList {
    /// One scene with no name, and no controls: a new Scene module.
    fn default() -> Self {
        Self {
            names: vec![String::new()],
            controls: Vec::new(),
        }
    }
}

impl SceneList {
    /// How many scenes it holds.
    pub fn count(&self) -> usize {
        self.names.len()
    }

    /// Why this list cannot be used, if it cannot. The one check for edits
    /// and for loading a patch.
    pub fn check(&self) -> Result<(), &'static str> {
        if self.names.is_empty() || self.names.len() > MAX_SCENES {
            return Err("a Scene holds 1 to 8 scenes");
        }
        if self.controls.len() > MAX_SCENE_CONTROLS {
            return Err("a Scene holds 64 controls");
        }
        for (i, control) in self.controls.iter().enumerate() {
            if control.values.len() != self.names.len() {
                return Err("a control of a Scene needs one value for each scene");
            }
            if self.controls[..i]
                .iter()
                .any(|c| c.target == control.target && c.param == control.param)
            {
                return Err("a Scene lists a control only once");
            }
        }
        Ok(())
    }
}

/// What a Scene module asks the engine to do at one grid point. The engine does
/// it in the order of the fields.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SceneStep {
    /// The scene at each end of the bar, or `None` for "Now".
    pub ends: [Option<usize>; 2],
    /// The bar was put somewhere by an edit. No control moves in this step.
    pub placed: bool,
    /// This end holds the values as they are now, from here on.
    pub hold: Option<usize>,
    /// A timed change starts, with the bar at this place.
    pub start: Option<f32>,
    /// The bar left an end with no timed change: by hand, MIDI, or a cable.
    pub left: bool,
    /// The module's curve, read when the bar leaves an end. A control with a
    /// curve of its own keeps that.
    pub curve: SceneCurve,
    /// How much of a timed change's time is gone, from 0 to 1.
    pub travel: Option<f32>,
    /// Where the bar is, from 0 to 1.
    pub place: f32,
    /// The bar reached this end: the choices take its values.
    pub arrived: Option<usize>,
}

/// What a Scene is doing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SceneDoing {
    /// The bar is at an end, and nothing comes.
    #[default]
    Rests,
    /// A scene waits for its beat or bar.
    WaitsForLine,
    /// A timed change runs.
    Morphs,
    /// A hand or a cable holds the bar between its ends.
    Held,
    /// A cable holds the bar between its ends, and a scene waits until it comes
    /// to one.
    WaitsForEnd,
}

impl SceneDoing {
    /// Every state, in the order of the module's display value.
    pub const ALL: [Self; 5] = [
        Self::Rests,
        Self::WaitsForLine,
        Self::Morphs,
        Self::Held,
        Self::WaitsForEnd,
    ];
}

/// Where a Scene module is, for the engine, and for the copies that follow it
/// in a stacked sub-patch.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SceneState {
    /// How many scenes there are.
    pub count: usize,
    /// The scene that is there.
    pub there: usize,
    /// The scene at each end of the bar, or `None` for "Now".
    pub ends: [Option<usize>; 2],
    /// Where the bar is, before modulation.
    pub base: f32,
    /// The end the bar is at, or `None` between them.
    pub at: Option<usize>,
    /// The scene that comes, if any.
    pub coming: Option<usize>,
    /// How much of a timed change is done, from 0 to 1.
    pub travel: f32,
    /// What it is doing.
    pub doing: SceneDoing,
    /// How many scenes have arrived, so a follower sees each arrival.
    pub arrivals: u32,
}

impl SceneState {
    /// The values of the module's own parameters, in the order of
    /// [`SceneParams::all`].
    pub fn own(&self) -> [f32; SCENE_PARAMS] {
        [
            self.there as f32,
            end_value(self.ends[0]),
            self.base,
            end_value(self.ends[1]),
        ]
    }
}

/// How many parameters of its own a Scene moves.
pub const SCENE_PARAMS: usize = 4;

/// The parameters that a Scene moves by itself, by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneParams {
    /// The scene that is there.
    pub scene: usize,
    /// The left end of the bar, one of [`SCENE_ENDS`].
    pub from: usize,
    /// The place of the bar, from 0 to 1.
    pub position: usize,
    /// The right end of the bar.
    pub to: usize,
}

impl SceneParams {
    /// All of them.
    pub const fn all(self) -> [usize; SCENE_PARAMS] {
        [self.scene, self.from, self.position, self.to]
    }
}

/// The engine's side of a module with the role
/// [`ModuleRole::Scene`](crate::ModuleRole::Scene). Every call is on the audio
/// thread, so the rules for [`Module::process`](crate::Module::process) apply.
pub trait SceneDriver {
    /// How many scenes there are. Called when a schedule starts to play. A
    /// module that followed another one stops doing so.
    fn set_count(&mut self, count: usize);

    /// Asks for a scene: a press, or a MIDI control on the Scene parameter.
    fn ask(&mut self, scene: usize);

    /// The next frame, at or after `frame`, at which [`Self::step`] has work,
    /// or `None` while there is none. A multiple of
    /// [`TRANSPORT_GRID`](crate::TRANSPORT_GRID). `transport` is the transport
    /// at `frame`. `cabled` is true while an input has a cable or
    /// Position is modulated, which the module then reads on every grid point.
    fn wake(&self, frame: u64, transport: &TransportInfo, cabled: bool) -> Option<u64>;

    /// Moves on to `frame`, a multiple of the grid, and says what to do.
    /// `changed` is true when a control differs from the end that the bar is
    /// at.
    fn step(&mut self, frame: u64, transport: &TransportInfo, changed: bool) -> SceneStep;

    /// A hand or a MIDI control moves the bar to `place`. To put it there
    /// without a change, as an undo does, set the module's parameter.
    fn hold(&mut self, place: f32);

    /// A MIDI control chooses the scene at an end of the bar.
    fn choose(&mut self, side: usize, end: Option<usize>);

    /// Where it is now.
    fn state(&self) -> SceneState;

    /// Shows the state of another Scene and stops reading its own inputs: a
    /// copy in a stacked sub-patch follows the first one.
    fn follow(&mut self, state: &SceneState);
}

/// The key of a parameter in the table: its module and its index.
pub(crate) fn scene_key(module: ModuleId, param: usize) -> u64 {
    (u64::from(module.0) << 32) | param as u64
}

/// The key of the value of "Now" for control `index` of the Scene `module`.
/// No module has this many parameters.
pub(crate) fn now_key(module: ModuleId, index: usize) -> u64 {
    scene_key(module, 0x1_0000 + index)
}

/// The key of a cell with no parameter. No module has this ID
/// ([`ModuleId::MAX`]).
const NO_OWNER: u64 = u64::MAX;
/// "No cell", for a parameter the table has no room for.
pub(crate) const NO_SCENE_CELL: u32 = u32::MAX;

/// One cell of the [`SceneTable`].
struct Cell {
    owner: AtomicU64,
    /// `sequence << 32 | value bits`. 0 is never written: sequences start
    /// at 1.
    word: AtomicU64,
    /// The last screen edit the engine applied: `token << 32 | sequence`.
    edit: AtomicU64,
}

/// The latest value of each parameter that a scene can set. See the module
/// docs. The engine writes, and the controller reads.
pub(crate) struct SceneTable {
    cells: Box<[Cell]>,
    /// The sequence number of the latest write, so a watcher can sleep.
    written: AtomicU32,
}

/// The latest write to a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SceneWrite {
    pub value: f32,
    pub sequence: u32,
}

impl SceneTable {
    pub fn new(cells: usize) -> Self {
        Self {
            cells: (0..cells)
                .map(|_| Cell {
                    owner: AtomicU64::new(NO_OWNER),
                    word: AtomicU64::new(0),
                    edit: AtomicU64::new(0),
                })
                .collect(),
            written: AtomicU32::new(0),
        }
    }

    /// Engine: gives `cell` to the parameter with `key`, unless it has it.
    pub fn claim(&self, cell: u32, key: u64) {
        let Some(cell) = self.cells.get(cell as usize) else {
            return;
        };
        if cell.owner.load(Ordering::Relaxed) == key {
            return;
        }
        cell.owner.store(NO_OWNER, Ordering::Release);
        cell.word.store(0, Ordering::Release);
        cell.edit.store(0, Ordering::Release);
        cell.owner.store(key, Ordering::Release);
    }

    /// Engine: marks `cell` as empty.
    pub fn release(&self, cell: u32) {
        if let Some(cell) = self.cells.get(cell as usize) {
            cell.owner.store(NO_OWNER, Ordering::Release);
        }
    }

    /// Engine: the parameter in `cell` took `value`.
    pub fn write(&self, cell: u32, sequence: u32, value: f32) {
        if let Some(cell) = self.cells.get(cell as usize) {
            let word = (u64::from(sequence) << 32) | u64::from(value.to_bits());
            cell.word.store(word, Ordering::Release);
            self.written.store(sequence, Ordering::Release);
        }
    }

    /// Changes with each [`Self::write`].
    pub fn written(&self) -> u32 {
        self.written.load(Ordering::Acquire)
    }

    /// Engine: the screen edit with `token` reached the parameter in `cell`.
    pub fn write_edit(&self, cell: u32, sequence: u32, token: u32) {
        if let Some(cell) = self.cells.get(cell as usize) {
            let word = (u64::from(token) << 32) | u64::from(sequence);
            cell.edit.store(word, Ordering::Release);
        }
    }

    /// Controller: the latest write for the parameter with `key`, or `None`
    /// when the cell is another's or was never written.
    pub fn read(&self, cell: u32, key: u64) -> Option<SceneWrite> {
        let word = self.guarded(cell, key, |cell| &cell.word)?;
        (word != 0).then_some(SceneWrite {
            value: f32::from_bits(word as u32),
            sequence: (word >> 32) as u32,
        })
    }

    /// Controller: the last edit applied for `key`, as `(token, sequence)`.
    /// Tokens start at 1.
    pub fn read_edit(&self, cell: u32, key: u64) -> Option<(u32, u32)> {
        let word = self.guarded(cell, key, |cell| &cell.edit)?;
        (word != 0).then_some(((word >> 32) as u32, word as u32))
    }

    /// Reads one word of a cell, and nothing if the cell is not `key`'s
    /// before and after.
    fn guarded(&self, cell: u32, key: u64, word: impl Fn(&Cell) -> &AtomicU64) -> Option<u64> {
        let cell = self.cells.get(cell as usize)?;
        if cell.owner.load(Ordering::Acquire) != key {
            return None;
        }
        let value = word(cell).load(Ordering::Acquire);
        (cell.owner.load(Ordering::Acquire) == key).then_some(value)
    }
}

/// True when sequence number `a` came after `b`. They wrap, so "after" means
/// less than half the range ahead. At one write on each grid point that is
/// more than two weeks.
pub(crate) fn later(a: u32, b: u32) -> bool {
    let ahead = a.wrapping_sub(b);
    ahead != 0 && ahead < 0x8000_0000
}

#[cfg(test)]
mod tests;
