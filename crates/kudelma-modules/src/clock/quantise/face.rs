//! Clock Quantise's face: an event waits, then goes out on a grid point
//! (docs/design/module-faces.md, Clock Quantise's wait).

use super::{Quantise, Source, steps};
use crate::clock::{NOTE_LENGTHS, rate_beats, rate_index};
use crate::gate::watch::MOVING;
use crate::refresh::Refresh;
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, LaneAsk, LaneBox, LaneDraw, LaneGate, LaneLine, LaneRows, LaneScene, LaneState,
};

/// The steps in the picture: two that have played, the one that plays, and
/// the next.
const WINDOW: f32 = 4.0;

/// Where the step that plays starts.
const STEP: f32 = 2.0;

/// What the newest event does, as the second number the module publishes: 0
/// for none in view, 1 while it waits, and from 2 on the grid points since it
/// went out.
const WAITS: f32 = 1.0;
const WENT: f32 = 2.0;

/// The grid that plays: a cable in Phase sets it in every mode, and a cable
/// can move Note length away from what its list says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Grid {
    source: Source,
    /// The note length, by its place in [`NOTE_LENGTHS`].
    note: usize,
    /// How many clocks have come, up to [`MOST_CLOCKS`].
    clocks: u32,
}

/// The most clocks counted: one for each line left of now.
const MOST_CLOCKS: u32 = STEP as u32 + 1;

impl Grid {
    /// The grid in `ask`, or the one its parameters set before the module's
    /// first frame.
    fn of(ask: &LaneAsk<'_>) -> Self {
        let Some(mode) = ask.state.mode.checked_sub(1) else {
            return Self {
                source: Source::from_value(ask.params[Quantise::SOURCE]),
                note: rate_index(ask.params[Quantise::NOTE]),
                clocks: 0,
            };
        };
        Self {
            source: Source::from_value((mode % 4) as f32),
            clocks: mode / 4 % 4,
            note: rate_index((mode / 16) as f32),
        }
    }

    /// The grid as the module publishes it: never 0, which says that no
    /// frame has played.
    fn mode(self) -> u32 {
        1 + self.source as u32 + 4 * self.clocks + 16 * self.note as u32
    }
}

/// What the newest event does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Newest {
    /// None is in view.
    None,
    /// It came in at this place and waits for the next grid point.
    Waits(f32),
    /// It came in at the first place and went out at the second.
    Went(f32, f32),
}

impl Newest {
    /// The event as the module published it, with its places on the axis.
    fn of(state: &LaneState) -> Self {
        let [arrived, what] = state.times;
        if what >= WENT {
            Self::Went(STEP + arrived, STEP - (what - WENT))
        } else if what >= WAITS {
            Self::Waits(STEP + arrived)
        } else {
            Self::None
        }
    }
}

/// How long an event has yet to wait, `left` of a step from now. Bars count
/// where a step is a bar or longer, since a player counts a shorter wait in
/// steps. It is rounded up, so it never says 0 while the event waits.
fn to_go(ask: &LaneAsk<'_>, grid: Grid, left: f32) -> String {
    let bar = ask.tempo.quarters_per_bar;
    let bars = rate_beats(grid.note, bar) / bar;
    let tenths = |wait: f64| (wait * 10.0 - 1e-3).ceil().max(1.0) / 10.0;
    match grid.source {
        Source::Clock => "Waiting for a clock".to_string(),
        Source::Notes if bars >= 1.0 => format!("Waiting, {:.1} bars to go", tenths(f64::from(left) * bars)),
        _ => format!("Waiting, {:.1} steps to go", tenths(f64::from(left))),
    }
}

/// The picture: the grid, where the newest event came in and goes out, and
/// where now is.
fn scene(ask: &LaneAsk<'_>) -> LaneScene {
    let grid = Grid::of(ask);
    let source = grid.source;
    let newest = Newest::of(&ask.state);
    // Nobody knows when the next clock comes, so no line says it.
    let next = source != Source::Clock;
    let line = match newest {
        Newest::Waits(_) => next.then_some(STEP + 1.0),
        Newest::Went(_, out) => Some(out),
        Newest::None => None,
    };
    // A clock's line stands only where a clock has come.
    let points = if next {
        0..WINDOW as u32 + 1
    } else {
        MOST_CLOCKS - grid.clocks.min(MOST_CLOCKS)..MOST_CLOCKS
    };
    let lines = points.map(|point| LaneLine {
        at: point as f32,
        lit: line == Some(point as f32),
    });
    let event = |kind, at| LaneBox { kind, from: at, to: at };
    let came = match newest {
        Newest::Waits(came) | Newest::Went(came, _) => Some(came),
        Newest::None => None,
    };
    let mut boxes: Vec<LaneBox> = came.map(|at| event(LaneGate::In, at)).into_iter().collect();
    if let Newest::Went(_, out) = newest {
        boxes.push(event(LaneGate::Out, out));
    }
    let place = ask.state.place.clamp(0.0, 1.0);
    let words = match newest {
        Newest::Waits(_) => to_go(ask, grid, 1.0 - place),
        Newest::Went(..) => "Went out on the line".to_string(),
        Newest::None => "Nothing waits".to_string(),
    };
    let setting = match source {
        Source::Notes => format!("A grid point each {}.", NOTE_LENGTHS[grid.note]),
        Source::Phase => match steps(ask.params[Quantise::STEPS]) {
            1 => "1 grid point in each cycle.".to_string(),
            steps => format!("{steps} grid points in each cycle."),
        },
        Source::Clock => "A grid point on each clock.".to_string(),
    };
    LaneScene {
        window: WINDOW,
        lines: lines.collect(),
        boxes,
        wait: came.zip(line).map(|(came, line)| [came, line]),
        playhead: Some(STEP + place),
        measured: format!("{words}."),
        words,
        settings: vec![setting],
        ..LaneScene::default()
    }
}

/// Nothing here is set by a drag.
fn value_at(_: &LaneAsk<'_>, _: usize, _: f32) -> f32 {
    0.0
}

/// The face: it has no handles.
pub(super) static QUANTISE_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Lane,
    handles: &[],
    reads: &[MOVING],
    mode: Some("source"),
    draws: FaceDraw::Lane(LaneDraw {
        scene,
        rows: LaneRows::Events,
        value_at,
        swaps: &[],
        moving: MOVING,
    }),
};

/// The newest event, in steps from the last grid point.
#[derive(Debug, Clone, Copy)]
struct Event {
    /// Where it came in: below 0 before that point.
    arrived: f32,
    /// The grid points since the one it went out on, or `None` while it
    /// waits.
    out: Option<u32>,
}

/// What happened on one frame.
#[derive(Debug, Clone, Copy)]
pub(super) struct Heard {
    /// An event came in.
    pub(super) rose: bool,
    /// The reset dropped what waited.
    pub(super) reset: bool,
    /// The frame is a grid point.
    pub(super) grid: bool,
    /// How far the step has come, from 0 up to 1.
    pub(super) place: f32,
}

/// What the module publishes for its face. It only looks.
#[derive(Debug, Clone)]
pub(super) struct Shown {
    refresh: Refresh,
    /// Something changed since the last version.
    stirred: bool,
    event: Option<Event>,
    /// How many events have gone out.
    starts: u32,
    place: f32,
    /// The grid on the last frame.
    grid: Option<Grid>,
    /// How many clocks have come, up to [`MOST_CLOCKS`].
    clocks: u32,
    /// The frames since the last clock, and between the two before now. The
    /// first is `None` before a clock came.
    since: Option<u64>,
    between: Option<u64>,
}

impl Shown {
    /// Nothing heard yet, at `sample_rate` frames a second.
    pub(super) fn new(sample_rate: f32) -> Self {
        Self {
            refresh: Refresh::new(sample_rate),
            stirred: false,
            event: None,
            starts: 0,
            place: 0.0,
            grid: None,
            clocks: 0,
            since: None,
            between: None,
        }
    }

    /// Counts a frame of the clock, and gives how far the step from one clock
    /// to the next has come: 0 before two have come, and 1 while the next one
    /// is late.
    #[inline]
    pub(super) fn clock(&mut self, rose: bool) -> f32 {
        let since = self.since.map(|since| since.saturating_add(1));
        if rose {
            self.between = since;
            self.since = Some(0);
            self.clocks = (self.clocks + 1).min(MOST_CLOCKS);
        } else {
            self.since = since;
        }
        match (self.since, self.between) {
            (Some(since), Some(between)) => (since as f64 / between.max(1) as f64).min(1.0) as f32,
            _ => 0.0,
        }
    }

    /// Takes one frame, in the order the module does: the reset, the event,
    /// then the grid.
    #[inline]
    pub(super) fn frame(&mut self, (source, note): (Source, usize), heard: Heard) {
        let grid = Grid {
            source,
            note,
            clocks: self.clocks,
        };
        if heard.reset {
            self.event = None;
        }
        if heard.grid
            && let Some(event) = &mut self.event
        {
            event.arrived -= 1.0;
            event.out = Some(event.out.map_or(0, |out| out + 1));
            self.starts = self.starts.wrapping_add(u32::from(event.out == Some(0)));
        }
        if heard.rose {
            self.starts = self.starts.wrapping_add(u32::from(heard.grid));
            self.event = Some(Event {
                arrived: if heard.grid { 0.0 } else { heard.place },
                out: heard.grid.then_some(0),
            });
        }
        // Past the picture's left end.
        self.event = self
            .event
            .filter(|event| event.out.is_none_or(|out| out as f32 <= STEP));
        self.stirred |= heard.rose || heard.reset || heard.grid || heard.place != self.place;
        self.stirred |= self.grid != Some(grid);
        self.place = heard.place;
        self.grid = Some(grid);
        let stirred = &mut self.stirred;
        self.refresh.tick(|| std::mem::take(stirred));
    }

    /// True while the picture moves.
    pub(super) fn moving(&self) -> bool {
        self.stirred || self.refresh.moving()
    }

    /// What the module's `readout_version` gives.
    pub(super) fn version(&self) -> u32 {
        self.refresh.version()
    }

    /// The state for the face.
    pub(super) fn state(&self) -> LaneState {
        let times = self.event.map_or([0.0; 2], |event| {
            [event.arrived, event.out.map_or(WAITS, |out| WENT + out as f32)]
        });
        LaneState {
            high: false,
            starts: self.starts,
            place: self.place,
            times,
            mode: self.grid.map_or(0, Grid::mode),
        }
    }

    /// Back to nothing heard, for `Module::reset`.
    pub(super) fn clear(&mut self) {
        self.stirred = false;
        self.event = None;
        self.starts = 0;
        self.place = 0.0;
        self.grid = None;
        self.clocks = 0;
        self.since = None;
        self.between = None;
        self.refresh.touch();
    }
}

#[cfg(test)]
mod tests;
