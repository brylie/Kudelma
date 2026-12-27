//! Gate Shaper's face: the gate that came in, and the shaped gate below
//! (docs/design/module-faces.md, Gate Shaper's gate).

use super::super::watch::{MOVING, came, measured};
use super::{DelayMode, LengthMode, Shaper};
use crate::clock::{NOTE_LENGTHS, rate_index, rate_seconds};
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, Handle, LaneAsk, LaneBox, LaneDraw, LaneGate, LaneRows, LaneScene, lane_window,
    percent_text, seconds_text,
};

/// How much longer than the time between gates the axis is in Percent, so the
/// next gate is in view.
const NEXT_IN_VIEW: f32 = 1.1;

/// The handles, by their place in the face's list.
const DELAY: usize = 0;
const LENGTH: usize = 1;
const PERCENT: usize = 2;

/// A note length in seconds at the asked tempo.
fn note_seconds(ask: &LaneAsk<'_>, param: usize) -> f32 {
    rate_seconds(rate_index(ask.params[param]), ask.tempo.bpm, ask.tempo.quarters_per_bar) as f32
}

/// How late the gate starts, in seconds, and its words: none for Off.
fn delay(ask: &LaneAsk<'_>) -> (f32, Option<String>) {
    match DelayMode::from_value(ask.params[Shaper::DELAY_MODE]) {
        DelayMode::Seconds => {
            let seconds = ask.params[Shaper::DELAY];
            (seconds, Some(seconds_text(f64::from(seconds), None)))
        }
        DelayMode::Notes => (
            note_seconds(ask, Shaper::DELAY_NOTE),
            Some(NOTE_LENGTHS[rate_index(ask.params[Shaper::DELAY_NOTE])].to_string()),
        ),
        DelayMode::Off => (0.0, None),
    }
}

/// How long the gate lasts, in seconds, and its words. `None` for a length
/// that a gate has yet to tell.
fn length(ask: &LaneAsk<'_>) -> (Option<f32>, String) {
    let [heard, between] = ask.state.times;
    let text = |seconds: f32| seconds_text(f64::from(seconds), None);
    match LengthMode::from_value(ask.params[Shaper::LENGTH_MODE]) {
        LengthMode::Seconds => {
            let seconds = ask.params[Shaper::LENGTH];
            (Some(seconds), format!("Length {}", text(seconds)))
        }
        LengthMode::Notes => (
            Some(note_seconds(ask, Shaper::LENGTH_NOTE)),
            format!("Length {}", NOTE_LENGTHS[rate_index(ask.params[Shaper::LENGTH_NOTE])]),
        ),
        LengthMode::FromInput => ((heard > 0.0).then_some(heard), "Length from input".to_string()),
        LengthMode::Percent if between > 0.0 => {
            let share = ask.params[Shaper::PERCENT];
            let seconds = share * between;
            (
                Some(seconds),
                format!("Length {}, {}", percent_text(share), text(seconds)),
            )
        }
        // The first gate lasts the Seconds length, so a share would be
        // untrue.
        LengthMode::Percent => (Some(ask.params[Shaper::LENGTH]), "Measuring".to_string()),
    }
}

/// The picture: the gate that came last above, and the shaped gate below.
fn scene(ask: &LaneAsk<'_>) -> LaneScene {
    let [heard, between] = ask.state.times;
    let percent = LengthMode::from_value(ask.params[Shaper::LENGTH_MODE]) == LengthMode::Percent;
    let step = (percent && between > 0.0).then_some(between);
    let (start, delay_words) = delay(ask);
    let (length, length_words) = length(ask);
    let end = start + length.unwrap_or(0.0);
    let mut boxes = Vec::new();
    if heard > 0.0 {
        boxes.push(LaneBox {
            kind: LaneGate::In,
            from: 0.0,
            to: heard,
        });
    }
    let out = boxes.len();
    if length.is_some() {
        boxes.push(LaneBox {
            kind: LaneGate::Out,
            from: start,
            to: end,
        });
    }
    if let Some(step) = step {
        boxes.push(LaneBox {
            kind: LaneGate::Next,
            from: step,
            to: step + heard,
        });
    }
    let words = match delay_words {
        Some(delay) => format!("Delay {delay}, {length_words}"),
        None => length_words,
    };
    // The measured part is live, so what a cable never moves is said apart.
    let settings = match (percent, words.rsplit_once(", ")) {
        (true, Some((set, _))) if step.is_some() => set.to_string(),
        _ => words.clone(),
    };
    LaneScene {
        window: match step {
            // A delay past the next gate still shows the gate it moves.
            Some(step) => step.max(end) * NEXT_IN_VIEW,
            None => lane_window(end),
        },
        now: length.map(|_| (out, start + ask.state.place)),
        boxes,
        wait: (start > 0.0).then_some([0.0, start]),
        handles: vec![Some(start), Some(end), step.map(|_| end)],
        came: came(heard),
        words,
        settings: vec![format!("{settings}.")],
        measured: measured(ask.state.times),
        ..LaneScene::default()
    }
}

/// The delay up to the gate's start, or its length from there to its end, as
/// a time or as a share of the time between gates.
fn value_at(ask: &LaneAsk<'_>, handle: usize, at: f32) -> f32 {
    let (start, _) = delay(ask);
    match handle {
        DELAY => at,
        PERCENT => (at - start) / ask.state.times[1].max(f32::EPSILON),
        _ => at - start,
    }
}

/// The face: its handles are the shaped gate's start, Delay, and its end,
/// Length in Seconds and in Percent.
pub(super) static SHAPER_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Lane,
    handles: &[
        Handle::along("delay"),
        Handle::along("length"),
        Handle::along("percent"),
    ],
    reads: &[MOVING],
    mode: Some("length_mode"),
    draws: FaceDraw::Lane(LaneDraw {
        scene,
        rows: LaneRows::Two,
        value_at,
        swaps: &[(LENGTH, PERCENT), (PERCENT, LENGTH)],
        moving: MOVING,
    }),
};

#[cfg(test)]
mod tests;
