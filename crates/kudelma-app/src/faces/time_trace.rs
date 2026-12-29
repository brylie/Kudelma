//! What a time trace face says, from its module's ports and parameters
//! (module-faces.md, The time trace). Its picture is its trace, which the
//! telemetry thread builds (`time_traces.rs`), so the still part is its
//! name and what its lines mean.

use super::number_line::said;
use kudelma_canvas::{FacePicture, FaceValue, LineNow, TimeTracePicture};
use kudelma_core::{
    FaceSpec, ModuleDescriptor, Node, SignalType, TRACE_SECONDS, TraceDraw, TraceFrom, TraceLine, TraceLook, TraceScale,
};

/// The room a time trace takes, and its rows of words: one where it says a
/// clock's gap, and else none, as the knobs under it show every value
/// (module-faces.md, The time trace).
pub(super) fn archetype(draw: &TraceDraw) -> (kudelma_canvas::Archetype, u8) {
    let archetype = kudelma_canvas::Archetype::TimeTrace {
        lanes: draw.lanes() as u8,
        above: draw.has_above(),
        alone: draw.is_lanes(),
        scaled: !draw.levels.is_empty(),
    };
    (archetype, u8::from(draw.gap.is_some()))
}

/// The share of the control range kept clear past each end of a plot with
/// levels, so a level at an end draws whole.
const END_ROOM: f32 = 0.04;

/// The lowest and the highest value a face's levels can take: the whole
/// control range of their parameters. `None` without levels.
fn reach(draw: &TraceDraw, node: &Node) -> Option<[f32; 2]> {
    let ends = draw.levels.iter().filter_map(|name| {
        let spec = node.control_spec(node.descriptor.param_index(name)?)?;
        Some([spec.min, spec.max])
    });
    ends.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
}

/// The values the plot of a face with levels spans, bottom first: all its
/// levels can be, with a little room past each end, so the scale stays while
/// a level moves. A line with ends of its own fixes the span, and `None` fits
/// the plot to its lines (module-faces.md, The time trace).
pub(crate) fn range(draw: &TraceDraw, node: &Node) -> Option<[f32; 2]> {
    if let Some(range) = draw.range {
        return Some(range(&node.params));
    }
    let [low, high] = draw.scale.reach(reach(draw, node)?);
    let room = END_ROOM * (high - low);
    Some([low - room, high + room])
}

/// Where `value` stands up a plot that spans `range`, from 0 to 1.
fn height(value: f32, [low, high]: [f32; 2]) -> f32 {
    ((value - low) / (high - low).max(f32::EPSILON)).clamp(0.0, 1.0)
}

/// The levels at the `live` parameter values, each `[level, height]`, where
/// it differs from the set one: what the face draws dashed in the assignment
/// colour beside the set level while one is modulated. On a plot that runs
/// both ways a moved level has two, as its set one has (module-faces.md, The
/// time trace).
pub(crate) fn live_levels(draw: &TraceDraw, node: &Node, live: &[f32]) -> Vec<[f32; 2]> {
    let Some(range) = range(draw, node) else {
        return Vec::new();
    };
    let mut moved = Vec::new();
    for (number, name) in draw.levels.iter().enumerate() {
        let Some(index) = node.descriptor.param_index(name) else {
            continue;
        };
        let (Some(&set), Some(&now)) = (node.params.get(index), live.get(index)) else {
            continue;
        };
        let places = draw.scale.places_of_level(set).zip(draw.scale.places_of_level(now));
        for (set, now) in places.map(|(set, now)| (height(set, range), height(now, range))) {
            if (set - now).abs() >= 1e-3 {
                moved.push([number as f32, now]);
            }
        }
    }
    moved
}

/// The face's words, as parts of its spoken line: its name and mode, what
/// its plot shows over the time it spans, as "In and Out over the last 2
/// seconds", and what its lane shows, as "Gate under them".
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let mut parts = vec![format!("{}.", super::name(d, face, &node.params))];
    if let Some(draw) = face.time_trace() {
        parts.extend(lines_words(d, draw.lines, &node.params));
    }
    let mut picture = TimeTracePicture::default();
    if let Some(draw) = face.time_trace().filter(kudelma_core::TraceDraw::names_rows) {
        let named = |look: TraceLook| draw.lines.iter().filter(move |line| line.look == look);
        picture.above = named(TraceLook::Above)
            .map(|line| port_label(d, line.from, &node.params).to_string())
            .next();
        picture.lanes = named(TraceLook::Lane)
            .map(|line| port_label(d, line.from, &node.params).to_string())
            .collect();
    }
    if let Some(draw) = face.time_trace()
        && let (Some(range), Some(ends)) = (range(&draw, node), reach(&draw, node))
    {
        let named = draw.scale.named(ends).into_iter();
        picture.scale = named
            .map(|value| (number(value), height(draw.scale.of_level(value), range)))
            .collect();
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for (text, height) in &picture.scale {
        (text, height.to_bits()).hash(&mut hasher);
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::TimeTrace(picture),
        ..FaceValue::default()
    }
}

/// The label of the port a line comes from, as the tile shows it: an input's
/// can depend on a choice in `params`, as Memory's do on its mode.
fn port_label(d: &ModuleDescriptor, from: TraceFrom, params: &[f32]) -> &'static str {
    let label = match from {
        TraceFrom::Input(name) => (d.inputs.iter().position(|p| p.name == name)).map(|i| d.input_label(i, params)),
        TraceFrom::Output(name) => d.outputs.iter().find(|p| p.name == name).map(|p| p.label),
    };
    label.unwrap_or(from.port())
}

/// A line's value as its scale reads it: "minus 13.0 dB" for an amplitude on a
/// dB scale, or "silent" where it has none, and else the number.
fn reading(value: f32, scale: TraceScale) -> String {
    match scale {
        TraceScale::Decibels if value.abs() < SILENT => "silent".to_string(),
        TraceScale::Decibels => format!("{} dB", said(scale.of_line(value), 1)),
        TraceScale::Even => said(value, 2),
        TraceScale::BothWays { least } => said(value, decimals(value, least)),
    }
}

/// The decimals that say `value` on a scale over many decades: two, or as
/// many as its first two digits need where it is small. A size under `least`
/// stands on the middle line, so it reads as 0.
fn decimals(value: f32, least: f32) -> usize {
    let size = value.abs();
    if size < least || !size.is_finite() {
        return 2;
    }
    (1.0 - size.log10().floor()).max(2.0) as usize
}

/// The amplitude under which a dB reading says "silent": 100 dB down.
const SILENT: f32 = 1e-5;

/// A number on the scale, as short as it reads: "1", "−0.1".
fn number(value: f32) -> String {
    format!("{value}").replace('-', "\u{2212}")
}

/// What the lines show, by their ports' labels: the plot's lines over the
/// time the trace spans, then the lane's under them, each a sentence.
pub(crate) fn lines_words(d: &ModuleDescriptor, lines: &[TraceLine], params: &[f32]) -> Vec<String> {
    let label = |from: TraceFrom| port_label(d, from, params);
    let join = |names: Vec<&str>| match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let (lane, rest): (Vec<&TraceLine>, Vec<&TraceLine>) = lines.iter().partition(|line| line.look == TraceLook::Lane);
    let (above, plot): (Vec<&TraceLine>, Vec<&TraceLine>) =
        rest.into_iter().partition(|line| line.look == TraceLook::Above);
    let mut words = Vec::new();
    let plural = if plot.len() == 1 { "it" } else { "them" };
    if !plot.is_empty() {
        let names = join(plot.iter().map(|line| line_label(line, label(line.from))).collect());
        words.push(format!("{names} over the last {TRACE_SECONDS} seconds."));
    }
    for line in above {
        words.push(format!("{} above {plural}.", label(line.from)));
    }
    if !lane.is_empty() {
        let names = join(lane.iter().map(|line| label(line.from)).collect());
        words.push(if plot.is_empty() {
            format!("{names} over the last {TRACE_SECONDS} seconds.")
        } else {
            format!("{names} under {plural}.")
        });
    }
    words
}

/// What the lines read now, for the face's description and S
/// (module-faces.md, The time trace). Each line on the plot gives its newest
/// value, or, for audio, its peak in the window, since an audio value
/// changes too fast to mean anything. Each lane says whether its gate is
/// high and how many times it rose in the window, or that it did not. A line with no reading
/// yet says nothing.
///
/// A line in `adds` with a value adds a parameter to an input that has a
/// cable, so it also says what it adds, as "Level 0.80, B plus Threshold
/// 0.50" (module-faces.md, The time trace).
pub(crate) fn live_words(
    d: &ModuleDescriptor,
    (lines, scale): (&[TraceLine], TraceScale),
    now: &[LineNow],
    adds: &[Option<f32>],
    params: &[f32],
) -> Vec<String> {
    let port = |from: TraceFrom| match from {
        TraceFrom::Input(name) => d.inputs.iter().find(|p| p.name == name),
        TraceFrom::Output(name) => d.outputs.iter().find(|p| p.name == name),
    };
    let mut values = Vec::new();
    let mut lanes = Vec::new();
    for (i, (line, now)) in lines.iter().zip(now).enumerate() {
        let Some(port) = port(line.from) else {
            continue;
        };
        if line.look == TraceLook::Lane {
            let Some(value) = now.value else {
                continue;
            };
            let state = if value > kudelma_core::signal::GATE_HIGH {
                "high"
            } else {
                "low"
            };
            let rose = match now.rises {
                0 => "did not rise".to_string(),
                1 => "rose once".to_string(),
                n => format!("rose {n} times"),
            };
            lanes.push(format!(
                "{} {state}, {rose} in the last {TRACE_SECONDS} seconds.",
                port_label(d, line.from, params)
            ));
        } else if port.signal == SignalType::Audio {
            if let Some(peak) = now.peak {
                values.push(format!("{} peak {}", port.label, reading(peak, scale)));
            }
        } else if let Some(value) = now.value {
            // The row above has its own even scale.
            let scale = if line.look == TraceLook::Above {
                TraceScale::Even
            } else {
                scale
            };
            values.push(format!("{} {}", line_label(line, port.label), reading(value, scale)));
            let added = line.plus.zip(adds.get(i).copied().flatten());
            if let Some((name, offset)) = added {
                let label = d.params.iter().find(|p| p.name == name).map_or(name, |p| p.label);
                values.push(format!("{} plus {label} {}", port.label, said(offset, 2)));
            }
        }
    }
    let mut words = Vec::new();
    if !values.is_empty() {
        words.push(format!("{}.", values.join(", ")));
    }
    words.extend(lanes);
    words
}

/// For each line, the set value of the parameter it adds, when the input
/// it adds it to has a cable (`patched` says, by input index); `None` for
/// any other line. With no cable the line is the set value alone, which
/// its own reading already says.
pub(crate) fn added_by_cable(
    d: &ModuleDescriptor,
    lines: &[TraceLine],
    node: &Node,
    patched: impl Fn(usize) -> bool,
) -> Vec<Option<f32>> {
    lines
        .iter()
        .map(|line| {
            let name = line.plus?;
            let TraceFrom::Input(input) = line.from else {
                return None;
            };
            let port = d.inputs.iter().position(|p| p.name == input)?;
            let index = d.params.iter().position(|p| p.name == name)?;
            patched(port).then(|| node.params.get(index).copied()).flatten()
        })
        .collect()
}

/// The name a line goes by: its port's label, or "Level" for a line that
/// adds a parameter to its port, as Compare's B plus Threshold, since it
/// shows the level the module uses, not the port.
fn line_label<'a>(line: &TraceLine, port: &'a str) -> &'a str {
    if line.plus.is_some() { "Level" } else { port }
}

/// The gap a module publishes: seconds, 0 while no clock runs, and below 0
/// while it measures (module-faces.md, A clock's gap).
pub(crate) fn gap(seconds: f32) -> kudelma_canvas::time_trace::Gap {
    use kudelma_canvas::time_trace::Gap;
    if seconds > 0.0 {
        Gap::Every(kudelma_core::seconds_text(f64::from(seconds), None))
    } else if seconds < 0.0 {
        Gap::Measuring
    } else {
        Gap::Stopped
    }
}

#[cfg(test)]
mod tests;
