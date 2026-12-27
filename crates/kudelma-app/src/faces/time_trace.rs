//! What a time trace face says, from its module's ports and parameters
//! (module-faces.md, The time trace). Its picture is its trace, which the
//! telemetry thread builds (`time_traces.rs`), so the still part is its
//! name and what its lines mean.

use super::Port;
use super::number_line::said;
use kudelma_canvas::{FacePicture, FaceValue, HandlePlace, LineNow};
use kudelma_core::{
    FaceSpec, MarkLook, ModuleDescriptor, Node, PortDefault, SignalType, TRACE_SECONDS, TraceDraw, TraceFrom,
    TraceLine, TraceLook, TraceMark,
};

/// The face's words, as parts of its spoken line: its name and mode, what
/// its plot shows over the time it spans, as "In and Out over the last 2
/// seconds", and what its lane shows, as "Gate under them". Its handles stand
/// on an axis that goes `side` to each side of 0, or, before a trace has come,
/// on the one it would start with.
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    node: &Node,
    patched: &dyn Fn(Port<'_>) -> bool,
    side: Option<f32>,
) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let mut parts = vec![format!("{}.", super::name(d, face, &node.params))];
    if let Some(draw) = face.time_trace() {
        parts.extend(lines_words(d, draw.lines));
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    let mut value = FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::TimeTrace,
        readouts: readouts(d, face, node, patched),
        ..FaceValue::default()
    };
    if let Some(draw) = face.time_trace() {
        let side = side.unwrap_or_else(|| first_side(&draw, node));
        for handle in face.handles {
            place(&mut value, node, &draw, handle.along, (patched, side));
        }
    }
    value
}

/// The value of line `line` of `draw` with no cable: its input's normal and
/// the set value of the parameter it adds. `None` for a line that adds none.
fn set_level(draw: &TraceDraw, node: &Node, line: usize) -> Option<(usize, f32)> {
    let d = node.descriptor;
    let line = draw.lines.get(line)?;
    let TraceFrom::Input(name) = line.from else {
        return None;
    };
    let port = d.inputs.iter().position(|port| port.name == name)?;
    let PortDefault::Value(normal) = d.inputs[port].default else {
        return None;
    };
    Some((port, normal + node.params.get(d.param_index(line.plus?)?)?))
}

/// Each handle's readout, in its knob's words. The level's own says which input
/// it is added to while that has a cable, as "Threshold +0.50 over B".
fn readouts(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    node: &Node,
    patched: &dyn Fn(Port<'_>) -> bool,
) -> Vec<(String, String)> {
    let mut readouts = super::handle_readouts(d, face, node);
    let lines = face.time_trace().map_or(&[][..], |draw| draw.lines);
    let adds = added_by_cable(d, lines, node, |port| patched(Port::In(d.inputs[port].name)));
    for (line, added) in lines.iter().zip(adds) {
        let (Some(_), Some(name)) = (added, line.plus) else {
            continue;
        };
        let Some(at) = face.handles.iter().position(|handle| handle.along == name) else {
            continue;
        };
        let port = d.inputs.iter().find(|port| port.name == line.from.port());
        if let (Some((_, value)), Some(port)) = (readouts.get_mut(at), port) {
            // The knob's words have their own sign, above 0 too.
            *value = format!("{value} over {}", port.label);
        }
    }
    readouts
}

/// How far the axis goes to each side of 0 before a trace has come: the
/// least step that holds the set levels and their marks.
pub(crate) fn first_side(draw: &TraceDraw, node: &Node) -> f32 {
    let reach = |mark: &TraceMark| {
        let level = mark.follows.and_then(|line| set_level(draw, node, line));
        let level = level.map_or(0.0, |(_, level)| level);
        mark.reach().map(|end| (level + end).abs())
    };
    let marks = (draw.marks)(&node.params);
    let most = marks.iter().flat_map(reach).fold(0.0, f32::max);
    crate::time_traces::step_range(0.0, most)
}

/// Adds the handle on `param` to `value`, at its mark's level on an axis that
/// goes `side` to each side of 0. A drag follows the pointer along that axis. A
/// cable in the input that the level is measured from takes the handle away:
/// the line then moves by itself (module-faces.md, The time trace, Handles).
fn place(
    value: &mut FaceValue,
    node: &Node,
    draw: &TraceDraw,
    param: &str,
    (patched, side): (&dyn Fn(Port<'_>) -> bool, f32),
) {
    let marks = (draw.marks)(&node.params);
    let found = marks.iter().find_map(|mark| match mark.look {
        MarkLook::Handle {
            param: name,
            falls,
            place,
        } if name == param => Some((mark, falls, place)),
        _ => None,
    });
    let index = node.descriptor.param_index(param);
    let set = found.and_then(|(mark, ..)| set_level(draw, node, mark.follows?));
    let (Some((mark, falls, place)), Some(index), Some((port, level))) = (found, index, set) else {
        value.handles.push(HandlePlace::default());
        value.falls.push(false);
        value.travel.push(None);
        return;
    };
    let at = level + mark.level;
    let shown = node.descriptor.is_shown(index, &node.params) && !patched(Port::In(node.descriptor.inputs[port].name));
    value.handles.push(HandlePlace {
        x: f32::from(place),
        y: ((at + side) / (2.0 * side)).clamp(0.0, 1.0),
        shown,
        lifted: None,
    });
    value.falls.push(falls);
    // The parameter's values at the plot's two ends: at the foot and the
    // top, or the other way round where the handle falls.
    let now = node.params[index];
    let ends = if falls {
        [now + at - side, now + at + side]
    } else {
        [now - at - side, now - at + side]
    };
    let spec = node.control_spec(index);
    value
        .travel
        .push(spec.map(|spec| ends.map(|end| (end - spec.min) / (spec.max - spec.min))));
}

/// What the lines show, by their ports' labels: the plot's lines over the
/// time the trace spans, then the lane's under them, each a sentence.
pub(crate) fn lines_words(d: &ModuleDescriptor, lines: &[TraceLine]) -> Vec<String> {
    let label = |from: TraceFrom| {
        let label = match from {
            TraceFrom::Input(name) => d.inputs.iter().find(|p| p.name == name).map(|p| p.label),
            TraceFrom::Output(name) => d.outputs.iter().find(|p| p.name == name).map(|p| p.label),
        };
        label.unwrap_or(from.port())
    };
    let join = |names: Vec<&str>| match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let (lane, plot): (Vec<&TraceLine>, Vec<&TraceLine>) = lines.iter().partition(|line| line.look == TraceLook::Lane);
    let mut words = Vec::new();
    if !plot.is_empty() {
        let names = join(plot.iter().map(|line| line_label(line, label(line.from))).collect());
        words.push(format!("{names} over the last {TRACE_SECONDS} seconds."));
    }
    if !lane.is_empty() {
        let names = join(lane.iter().map(|line| label(line.from)).collect());
        words.push(format!("{names} under them."));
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
    lines: &[TraceLine],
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
                values.push(format!("{} peak {}", port.label, said(peak, 2)));
            }
        } else if let Some(value) = now.value {
            values.push(format!("{} {}", line_label(line, port.label), said(value, 2)));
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
