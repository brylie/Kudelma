//! What a time trace face says, from its module's ports and parameters
//! (module-faces.md, The time trace). Its picture is its trace, which the
//! telemetry thread builds (`time_traces.rs`), so the still part is its
//! name and what its lines mean.

use super::number_line::said;
use kudelma_canvas::{FacePicture, FaceValue, HandlePlace, LineNow, TimeTracePicture};
use kudelma_core::{
    FaceSpec, ModuleDescriptor, Node, SignalType, TRACE_SECONDS, TraceFrom, TraceLine, TraceLook, TraceScale,
};

/// How many places up the plot a handle's track gives the knob for.
const TRACK: usize = 64;

/// Where the first handle's middle stands across the plot, and how far each
/// next one stands from the one before: near the left, where the oldest
/// values are, and apart, so two at one level can both be taken hold of.
const HANDLES_AT: [f32; 2] = [0.08, 0.14];

/// The share of the control range kept clear past each end of a plot with
/// handles, so a level at an end draws whole.
const END_ROOM: f32 = 0.04;

/// The lowest and the highest value a face's handles can take: the whole
/// control range of their parameters. `None` without handles.
fn reach(face: &FaceSpec, node: &Node) -> Option<[f32; 2]> {
    let ends = face.handle_params().filter_map(|name| {
        let spec = node.control_spec(node.descriptor.param_index(name)?)?;
        Some([spec.min, spec.max])
    });
    ends.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
}

/// The values the plot of a face with handles spans, bottom first: all its
/// handles can reach, with a little room past each end, so a drag never
/// moves the scale under the pointer. `None`, with no handles, fits the plot
/// to its lines (module-faces.md, The time trace, Handles).
pub(crate) fn range(face: &FaceSpec, node: &Node) -> Option<[f32; 2]> {
    let [low, high] = face.time_trace()?.scale.reach(reach(face, node)?);
    let room = END_ROOM * (high - low);
    Some([low - room, high + room])
}

/// How the face's plot measures its handles' settings.
fn scale(face: &FaceSpec) -> TraceScale {
    face.time_trace().map_or(TraceScale::Even, |draw| draw.scale)
}

/// Where `value` stands up a plot that spans `range`, from 0 to 1.
fn height(value: f32, [low, high]: [f32; 2]) -> f32 {
    ((value - low) / (high - low).max(f32::EPSILON)).clamp(0.0, 1.0)
}

/// The levels of the handles at the `live` parameter values, each `[handle,
/// height]`, where it differs from the set one: what the face draws dashed in
/// the assignment colour beside the set level while one is modulated
/// (module-faces.md, The time trace, Handles).
pub(crate) fn live_levels(face: &FaceSpec, node: &Node, live: &[f32]) -> Vec<[f32; 2]> {
    let Some(range) = range(face, node) else {
        return Vec::new();
    };
    let scale = scale(face);
    let moved = face.handles.iter().enumerate().filter_map(|(place, handle)| {
        let index = node.descriptor.param_index(handle.along)?;
        let at = |params: &[f32]| Some(height(scale.of_level(*params.get(index)?), range));
        let (set, now) = (at(&node.params)?, at(live)?);
        ((set - now).abs() >= 1e-3).then_some([place as f32, now])
    });
    moved.collect()
}

/// The handles, each on the level it moves, and each one's track: its
/// knob's position at even places up the plot.
fn handles(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, range: [f32; 2]) -> (Vec<HandlePlace>, Vec<Vec<f32>>) {
    let [first, apart] = HANDLES_AT;
    let scale = scale(face);
    let each = face.handles.iter().enumerate().map(|(place, handle)| {
        let found = d
            .param_index(handle.along)
            .and_then(|index| Some((index, node.control_spec(index)?)));
        let Some((index, spec)) = found else {
            return (HandlePlace::default(), Vec::new());
        };
        let track = (0..=TRACK).map(|step| {
            let value = scale.level_at(range[0] + (range[1] - range[0]) * step as f32 / TRACK as f32);
            spec.normalize(value.clamp(spec.min, spec.max))
        });
        let place = HandlePlace {
            x: first + apart * place as f32,
            y: height(scale.of_level(node.params[index]), range),
            shown: d.is_shown(index, &node.params),
            lifted: None,
        };
        (place, track.collect())
    });
    each.unzip()
}

/// The signal colour of the face's main line, which its handles take at
/// rest.
fn signal(d: &ModuleDescriptor, lines: &[TraceLine]) -> kudelma_style::SignalRole {
    let bright = lines.iter().find(|line| line.look == TraceLook::Bright);
    let port = bright.and_then(|line| match line.from {
        TraceFrom::Input(name) => d.inputs.iter().find(|port| port.name == name),
        TraceFrom::Output(name) => d.outputs.iter().find(|port| port.name == name),
    });
    port.map_or(kudelma_style::SignalRole::Audio, |port| {
        crate::scene::signal_role(port.signal)
    })
}

/// The face's words, as parts of its spoken line: its name and mode, what
/// its plot shows over the time it spans, as "In and Out over the last 2
/// seconds", and what its lane shows, as "Gate under them".
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let mut parts = vec![format!("{}.", super::name(d, face, &node.params))];
    if let Some(draw) = face.time_trace() {
        parts.extend(lines_words(d, draw.lines));
    }
    let mut picture = TimeTracePicture {
        signal: signal(d, face.time_trace().map_or(&[], |draw| draw.lines)),
        ..TimeTracePicture::default()
    };
    if let Some(draw) = face.time_trace().filter(kudelma_core::TraceDraw::names_rows) {
        let named = |look: TraceLook| draw.lines.iter().filter(move |line| line.look == look);
        picture.above = named(TraceLook::Above)
            .map(|line| port_label(d, line.from).to_string())
            .next();
        picture.lanes = named(TraceLook::Lane)
            .map(|line| port_label(d, line.from).to_string())
            .collect();
    }
    let (mut places, mut tracks) = (Vec::new(), Vec::new());
    let mut readouts = Vec::new();
    if let (Some(range), Some(ends)) = (range(face, node), reach(face, node)) {
        (places, tracks) = handles(d, face, node, range);
        let scale = scale(face);
        let named = scale.named(ends).into_iter();
        picture.scale = named
            .map(|value| (number(value), height(scale.of_level(value), range)))
            .collect();
        let set = face.handle_params().filter_map(|name| {
            let index = d.param_index(name)?;
            let spec = node.spec(index)?;
            Some((spec.label.to_string(), super::value_words(&spec, node.params[index])))
        });
        readouts = set.collect();
        parts.push(format!("{}.", super::settings(d, face, node).join(", ")));
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for (text, height) in &picture.scale {
        (text, height.to_bits()).hash(&mut hasher);
    }
    for place in &places {
        (place.y.to_bits(), place.shown).hash(&mut hasher);
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles: places,
        tracks,
        readouts,
        picture: FacePicture::TimeTrace(picture),
        ..FaceValue::default()
    }
}

/// The label of the port a line comes from.
fn port_label(d: &ModuleDescriptor, from: TraceFrom) -> &'static str {
    let label = match from {
        TraceFrom::Input(name) => d.inputs.iter().find(|p| p.name == name).map(|p| p.label),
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
        TraceScale::Even | TraceScale::BothWays { .. } => said(value, 2),
    }
}

/// The amplitude under which a dB reading says "silent": 100 dB down.
const SILENT: f32 = 1e-5;

/// A number on the scale, as short as it reads: "1", "−0.1".
fn number(value: f32) -> String {
    format!("{value}").replace('-', "\u{2212}")
}

/// What the lines show, by their ports' labels: the plot's lines over the
/// time the trace spans, then the lane's under them, each a sentence.
pub(crate) fn lines_words(d: &ModuleDescriptor, lines: &[TraceLine]) -> Vec<String> {
    let label = |from: TraceFrom| port_label(d, from);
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
        words.push(format!("{names} under {plural}."));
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
                port.label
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

#[cfg(test)]
mod tests;
