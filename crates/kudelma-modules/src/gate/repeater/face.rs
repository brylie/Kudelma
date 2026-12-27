//! Repeater's face: the gate that came in, and its repeats below
//! (docs/design/module-faces.md, Repeater's repeats).

use super::super::watch::MOVING;
use super::{Repeater, TimeMode};
use crate::clock::{NOTE_LENGTHS, rate_index, rate_seconds};
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, Handle, LaneAsk, LaneBox, LaneDraw, LaneGate, LaneRows, LaneScene, lane_window,
    seconds_text,
};

/// The most repeats drawn where they do not share a step. With 64 repeats of
/// 2 s there would be no room to see the first gap.
const MOST: u32 = 8;

/// How much longer than the time between gates the axis is in Fit, so the
/// next gate is in view.
const NEXT_IN_VIEW: f32 = 1.1;

/// How the repeats stand now.
struct Repeats {
    /// The time from one to the next, in seconds.
    spacing: f32,
    /// How many there are. `None` while no gate has told how long it is.
    count: Option<u32>,
    /// The time between gates, in Fit once it is measured.
    step: Option<f32>,
}

impl Repeats {
    /// The repeats by the module's own rules.
    fn of(ask: &LaneAsk<'_>) -> Self {
        let params = ask.params;
        let [heard, between] = ask.state.times;
        let count = Repeater::count(params[Repeater::COUNT]);
        let time = params[Repeater::TIME];
        let mode = TimeMode::from_value(params[Repeater::TIME_MODE]);
        let step = (mode == TimeMode::Fit && between > 0.0).then_some(between);
        let spacing = match (mode, step) {
            (TimeMode::Notes, _) => rate_seconds(
                rate_index(params[Repeater::NOTE]),
                ask.tempo.bpm,
                ask.tempo.quarters_per_bar,
            ) as f32,
            (_, Some(step)) => step / count as f32,
            _ => time,
        };
        let burst = params[Repeater::MODE] >= 0.5;
        // While high, a repeat comes at each spacing before the gate falls.
        // The hair keeps a gate of three whole spacings at three repeats.
        let held = (heard > 0.0).then(|| (heard / spacing - 1e-3).ceil().max(1.0) as u32);
        Self {
            spacing,
            count: if burst { Some(count) } else { held },
            step,
        }
    }
}

/// The words under the rows, which are what a screen reader hears of the
/// settings too.
fn words(params: &[f32], spacing: f32, measured: bool) -> String {
    let count = Repeater::count(params[Repeater::COUNT]);
    let every = match TimeMode::from_value(params[Repeater::TIME_MODE]) {
        TimeMode::Fit if measured => return format!("Fit: {count} in a step"),
        TimeMode::Fit => return "Measuring".to_string(),
        TimeMode::Notes => NOTE_LENGTHS[rate_index(params[Repeater::NOTE])].to_string(),
        TimeMode::Seconds => seconds_text(f64::from(spacing), None),
    };
    match (params[Repeater::MODE] >= 0.5, count) {
        (false, _) => format!("Every {every}"),
        (true, 1) => "1 repeat".to_string(),
        (true, _) => format!("{count} repeats, every {every}"),
    }
}

/// The picture: the gate that came last above, and its repeats below.
fn scene(ask: &LaneAsk<'_>) -> LaneScene {
    let params = ask.params;
    let [heard, _] = ask.state.times;
    let Repeats { spacing, count, step } = Repeats::of(ask);
    let burst = params[Repeater::MODE] >= 0.5;
    let high = params[Repeater::WIDTH].clamp(0.0, 1.0) * spacing;
    let at = |repeat: u32| repeat as f32 * spacing;
    let most = if step.is_some() { u32::MAX } else { MOST };
    // Before any gate, While high shows a long one's repeats.
    let count = count.unwrap_or(if step.is_some() { 0 } else { MOST + 1 });
    let mut boxes = Vec::new();
    if heard > 0.0 {
        boxes.push(LaneBox {
            kind: LaneGate::In,
            from: 0.0,
            to: heard,
        });
    }
    let window = step.map(|step| step * NEXT_IN_VIEW);
    let first = boxes.len();
    // A Fit While high repeats past the next gate only when it is late, so
    // what is past the axis is left out.
    let drawn = (0..count.min(most)).take_while(|&repeat| window.is_none_or(|window| at(repeat) < window));
    for repeat in drawn {
        // While high, the gate that falls ends the repeat.
        let end = at(repeat) + high;
        let end = if burst || heard <= 0.0 { end } else { end.min(heard) };
        boxes.push(LaneBox {
            kind: LaneGate::Out,
            from: at(repeat),
            to: end.max(at(repeat)),
        });
    }
    let last = boxes.len().max(first + 1) - 1;
    // The second repeat keeps its place, and so the handle does, where the
    // gate was too short for it.
    let kind = match count {
        _ if count > most => Some((LaneGate::More, most)),
        0 | 1 if !burst && step.is_none() => Some((LaneGate::Unplayed, 1)),
        _ => None,
    };
    let mut end = at(count.min(most).max(1) - 1) + high.max(spacing * 0.5);
    if let Some((kind, repeat)) = kind {
        end = at(repeat) + high;
        boxes.push(LaneBox {
            kind,
            from: at(repeat),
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
    // The repeat that sounds, counted from 1 with how far it has come. One
    // past those drawn sounds in the last box, which stands for it.
    let place = ask.state.place.max(1.0) - 1.0;
    let index = (first + place as usize).min(if count > most { last + 1 } else { last });
    let now = boxes
        .get(index)
        .map(|lane| (index, lane.from + place.fract() * spacing));
    let second = !burst || Repeater::count(params[Repeater::COUNT]) > 1;
    let words = words(params, spacing, step.is_some());
    LaneScene {
        window: window.unwrap_or_else(|| lane_window(end)),
        boxes,
        wait: None,
        handles: vec![second.then_some(spacing)],
        now,
        came: super::super::watch::came(heard),
        settings: vec![format!("{words}.")],
        words,
        measured: super::super::watch::measured(ask.state.times),
        ..LaneScene::default()
    }
}

/// Time is where the second repeat starts.
fn value_at(_: &LaneAsk<'_>, _: usize, at: f32) -> f32 {
    at
}

/// The face: its handle is the start of the second repeat, Time.
pub(super) static REPEATER_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Lane,
    handles: &[Handle::along("time")],
    reads: &[MOVING],
    mode: Some("time_mode"),
    draws: FaceDraw::Lane(LaneDraw {
        scene,
        rows: LaneRows::Two,
        value_at,
        swaps: &[],
        moving: MOVING,
    }),
};

#[cfg(test)]
mod tests;
