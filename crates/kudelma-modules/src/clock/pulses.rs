//! The Clock's face: its gates in the bars after which they repeat
//! (docs/design/module-faces.md, The Clock's pulses).

use super::{NOTE_LENGTHS, RATE, SWING, SWING_MIN, WIDTH, held_swing, rate_beats, rate_index};
use crate::gate::watch::MOVING;
use crate::refresh::Refresh;
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, Handle, LaneAsk, LaneBox, LaneDraw, LaneGate, LaneLine, LaneRows, LaneScene,
    LaneState, SwingPart, TransportInfo, percent_text,
};

/// The most bars looked at for one after which the pulses repeat. A cycle and
/// a bar are ratios of small whole numbers, and the longest wait is a triplet
/// 1/2 in a bar of 1/16: 16 bars.
const MOST_BARS: u32 = 64;

/// From this many pulses on, the picture is one band: no tile is wide enough
/// to tell them apart.
const MOST_PULSES: usize = 512;

/// The most letters the words have room for beside each other.
const MOST_LETTERS: usize = 27;

/// The handles, by their place in the face's list.
const WIDTH_HANDLE: usize = 0;

/// The fewest whole bars after which cycles of `beats` quarter notes repeat.
/// Swing pairs are numbered from each bar line, so swung cycles repeat after
/// the same bars.
fn bars(beats: f64, quarters_per_bar: f64) -> u32 {
    let whole = |bars: &u32| {
        let cycles = f64::from(*bars) * quarters_per_bar / beats;
        (cycles - cycles.round()).abs() < 1e-6
    };
    (1..=MOST_BARS).find(whole).unwrap_or(1)
}

/// The note length that plays, which a cable can move away from the one the
/// knob sets, or the set one before the module's first frame. Everything in
/// the picture is on this one.
fn rate_of(ask: &LaneAsk<'_>) -> usize {
    match ask.state.mode {
        0 => rate_index(ask.params[RATE]),
        mode => rate_index(((mode - 1) / 2) as f32),
    }
}

/// What the module publishes as its mode: the note length it plays, and
/// whether the transport runs.
fn mode_of(rate: usize, playing: bool) -> u32 {
    1 + 2 * rate as u32 + u32::from(playing)
}

/// The Clock's cycles as its settings make them.
struct Pulses {
    /// The length of one cycle, in quarter notes.
    beats: f64,
    quarters_per_bar: f64,
    /// The bars in the picture.
    bars: u32,
    /// The share of a pair that its first cycle takes.
    swing: f64,
    width: f64,
}

impl Pulses {
    /// The cycles that `ask` is about.
    fn of(ask: &LaneAsk<'_>) -> Self {
        let (params, quarters_per_bar) = (ask.params, ask.tempo.quarters_per_bar);
        let beats = rate_beats(rate_of(ask), quarters_per_bar);
        Self {
            beats,
            quarters_per_bar,
            bars: bars(beats, quarters_per_bar),
            swing: f64::from(held_swing(params[SWING])),
            width: f64::from(params[WIDTH].clamp(0.01, 0.99)),
        }
    }

    /// How long the picture is, in quarter notes.
    fn window(&self) -> f64 {
        f64::from(self.bars) * self.quarters_per_bar
    }

    /// How many cycles the picture has.
    fn count(&self) -> usize {
        (self.window() / self.beats).round() as usize
    }

    /// Where cycle `index` starts and how long it is, in quarter notes.
    fn cycle(&self, index: usize) -> (f64, f64) {
        let start = index as f64 * self.beats;
        let first = 2.0 * self.swing * self.beats;
        match SwingPart::of(index as i64, self.beats, self.quarters_per_bar) {
            SwingPart::First => (start, first),
            SwingPart::Second => (start - self.beats + first, 2.0 * self.beats - first),
            SwingPart::Straight => (start, self.beats),
        }
    }

    /// True where the swing moves the second cycle.
    fn swings(&self) -> bool {
        SwingPart::of(0, self.beats, self.quarters_per_bar) == SwingPart::First
    }
}

/// The words under the pulses: the note length, then every value a handle
/// sets. Where that is too long, a dotted or a triplet length takes its short
/// form. Where that is too long as well, a swing of 50% is left out, as it is
/// even, and at last the note length.
fn words(ask: &LaneAsk<'_>, swings: bool) -> String {
    let note = NOTE_LENGTHS[rate_of(ask)];
    let width = format!("Width {}", percent_text(ask.params[WIDTH]));
    let swing = held_swing(ask.params[SWING]);
    let both = if swings {
        format!("{width}, Swing {}", percent_text(swing))
    } else {
        width.clone()
    };
    let short = note.replace(" dotted", " D").replace(" triplet", " T");
    let even = (swing == SWING_MIN).then(|| format!("{note}, {width}"));
    [Some(format!("{note}, {both}")), Some(format!("{short}, {both}")), even]
        .into_iter()
        .flatten()
        .find(|words| words.len() <= MOST_LETTERS)
        .unwrap_or(both)
}

/// "8 pulses in 1 bar", with an s where there is more than one.
fn how_many(pulses: usize, bars: u32) -> String {
    let s = |many: bool| if many { "s" } else { "" };
    format!("{pulses} pulse{} in {bars} bar{}", s(pulses != 1), s(bars != 1))
}

/// The picture: every gate from bar 1 to where they repeat.
fn scene(ask: &LaneAsk<'_>) -> LaneScene {
    let pulses = Pulses::of(ask);
    let (window, count, swings) = (pulses.window(), pulses.count(), pulses.swings());
    let out = |from: f64, to: f64| LaneBox {
        kind: LaneGate::Out,
        from: from as f32,
        to: to as f32,
    };
    let boxes: Vec<LaneBox> = if count > MOST_PULSES {
        vec![out(0.0, window)]
    } else {
        let gate = |index| {
            let (start, length) = pulses.cycle(index);
            out(start, start + length * pulses.width)
        };
        (0..count).map(gate).collect()
    };
    let at = f64::from(ask.state.place.clamp(0.0, 1.0)) * window;
    let index = boxes.partition_point(|gate| f64::from(gate.from) <= at).max(1) - 1;
    // One bar has its edges at the picture's own.
    let last = if pulses.bars > 1 { pulses.bars } else { 0 };
    let lines = (0..=last).filter(|_| last > 0).map(|bar| LaneLine {
        at: (f64::from(bar) * pulses.quarters_per_bar) as f32,
        lit: false,
    });
    let (_, first) = pulses.cycle(0);
    let mut settings = format!("Width {}", percent_text(ask.params[WIDTH]));
    if swings {
        settings += &format!(", swing {}", percent_text(held_swing(ask.params[SWING])));
    }
    LaneScene {
        window: window as f32,
        lines: lines.collect(),
        handles: vec![Some((first * pulses.width) as f32), swings.then_some(first as f32)],
        cycle: Some(pulses.beats as f32),
        now: Some((index, at as f32)),
        words: words(ask, swings),
        settings: vec![format!("{}.", how_many(count, pulses.bars)), format!("{settings}.")],
        measured: match ask.state.mode {
            // An odd mode is one of a transport that stands still.
            mode if mode == 0 || mode % 2 == 1 => "Stopped.".to_string(),
            _ if count > MOST_PULSES => "Running.".to_string(),
            _ => format!("Pulse {} of {count}.", index + 1),
        },
        boxes,
        ..LaneScene::default()
    }
}

/// Width is the end of the first gate as a share of its cycle. Swing is the
/// start of the second cycle as a share of the pair.
fn value_at(ask: &LaneAsk<'_>, handle: usize, at: f32) -> f32 {
    let pulses = Pulses::of(ask);
    let whole = match handle {
        WIDTH_HANDLE => pulses.cycle(0).1,
        _ => 2.0 * pulses.beats,
    };
    (f64::from(at) / whole) as f32
}

/// The face: its handles are the first gate's end, Width, and the second
/// one's start, Swing.
pub(super) static CLOCK_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Lane,
    handles: &[Handle::along("width"), Handle::along("swing")],
    reads: &[MOVING],
    mode: Some("note"),
    draws: FaceDraw::Lane(LaneDraw {
        scene,
        rows: LaneRows::One,
        value_at,
        swaps: &[],
        moving: MOVING,
    }),
};

/// What the Clock publishes for its face. It only looks.
#[derive(Debug, Clone)]
pub(super) struct Shown {
    refresh: Refresh,
    /// Something changed since the last version.
    stirred: bool,
    /// How many gates have gone out.
    starts: u32,
    /// The last frame's position and bar, in quarter notes.
    position: f64,
    quarters_per_bar: f64,
    playing: bool,
    /// The note length that played last.
    rate: Option<usize>,
}

impl Shown {
    /// Nothing played yet, at `sample_rate` frames a second.
    pub(super) fn new(sample_rate: f32) -> Self {
        Self {
            refresh: Refresh::new(sample_rate),
            stirred: false,
            starts: 0,
            position: 0.0,
            quarters_per_bar: 4.0,
            playing: false,
            rate: None,
        }
    }

    /// Counts one frame, on which a gate rose or not.
    #[inline]
    pub(super) fn tick(&mut self, rose: bool, playing: bool) {
        self.starts = self.starts.wrapping_add(u32::from(rose));
        self.stirred |= playing;
        let stirred = &mut self.stirred;
        self.refresh.tick(|| std::mem::take(stirred));
    }

    /// Keeps where the transport was on frame `last` of a call at note length
    /// `rate`. A jump and a new length show while it stands still too.
    pub(super) fn end(&mut self, transport: &TransportInfo, last: usize, rate: usize) {
        self.stirred |= transport.jumped() || self.rate != Some(rate);
        self.rate = Some(rate);
        self.position = transport.position_at(last);
        self.quarters_per_bar = transport.quarters_per_bar();
        self.playing = transport.playing();
    }

    /// True while the picture moves.
    pub(super) fn moving(&self) -> bool {
        self.stirred || self.refresh.moving()
    }

    /// What the module's `readout_version` gives.
    pub(super) fn version(&self) -> u32 {
        self.refresh.version()
    }

    /// The state: where the transport is in the bars of the picture, from its
    /// position and never added up.
    pub(super) fn state(&self, high: bool) -> LaneState {
        let Some(rate) = self.rate else {
            return LaneState::default();
        };
        let beats = rate_beats(rate, self.quarters_per_bar);
        let window = f64::from(bars(beats, self.quarters_per_bar)) * self.quarters_per_bar;
        LaneState {
            high,
            starts: self.starts,
            place: ((self.position / window).rem_euclid(1.0) as f32).min(1.0_f32.next_down()),
            times: [0.0; 2],
            mode: mode_of(rate, self.playing),
        }
    }

    /// Back to nothing played, for `Module::reset`.
    pub(super) fn clear(&mut self) {
        self.stirred = false;
        self.starts = 0;
        self.position = 0.0;
        self.playing = false;
        self.rate = None;
        self.refresh.touch();
    }
}

#[cfg(test)]
mod tests;
