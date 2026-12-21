//! What a lamp column draws and says, from its module's count parameter
//! and the display values of the port in use and of a fade
//! (module-faces.md, The lamp column).

use super::FaceReadings;
use loom_canvas::{FacePicture, FaceValue, LampPicture, LampsLive, MAX_LAMPS};
use loom_core::{FaceDraw, FaceSpec, LampsDraw, ModuleDescriptor, ModuleId, Node};

/// The lamp column's drawing, if `face` is one.
fn draw_of(face: &FaceSpec) -> Option<LampsDraw> {
    match face.draws {
        FaceDraw::Lamps(draw) => Some(draw),
        _ => None,
    }
}

/// How many ports the column spans: its count parameter's top, at most
/// [`MAX_LAMPS`].
pub(crate) fn rows(d: &ModuleDescriptor, draw: &LampsDraw) -> usize {
    d.param_index(draw.count)
        .map_or(0, |i| d.params[i].max as usize)
        .min(MAX_LAMPS)
}

/// How many ports are in use now, by the count parameter, within the
/// column.
fn in_use(d: &ModuleDescriptor, draw: &LampsDraw, params: &[f32]) -> usize {
    let value = d
        .param_index(draw.count)
        .and_then(|i| params.get(i))
        .copied()
        .unwrap_or(0.0);
    // `max` first, so NaN gives 0.
    (value.round().max(0.0) as usize).min(rows(d, draw))
}

/// The still picture and its words: a cell for each port in use, and the
/// face's name and count, as "Step Select lamp column. 4 steps."
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let Some(draw) = draw_of(face) else {
        return FaceValue::default();
    };
    let picture = LampPicture {
        rows: rows(d, &draw),
        cells: in_use(d, &draw, &node.params),
    };
    let parts = vec![
        format!("{}.", super::name(d, face, &node.params)),
        format!("{} {}.", picture.cells, draw.noun),
    ];
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    picture.hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Lamps(picture),
        ..FaceValue::default()
    }
}

/// Display value `name`, as the face read it, if it read it.
fn read(id: ModuleId, widget: usize, face: &FaceSpec, name: &str, readings: &FaceReadings) -> Option<f32> {
    let index = face.reads.iter().position(|read| *read == name)?;
    let value = readings.reads.get(&(id.0, widget, index)).copied()?;
    value.is_finite().then_some(value)
}

/// A port counted from 1 as a cell's index, if it names one in use.
fn cell(port: f32, cells: usize) -> Option<usize> {
    let port = port.round();
    (port >= 1.0 && port <= cells as f32).then(|| port as usize - 1)
}

/// What the column shows now: the port in use lit whole, or, during a
/// fade, lit by how far the fade has gone and the port it fades from by
/// the rest. With motion reduced the readings already step every 250 ms,
/// and a cell holds as a readout does (lights.rs).
pub(crate) fn live(id: ModuleId, widget: usize, face: &FaceSpec, node: &Node, readings: &FaceReadings) -> LampsLive {
    let mut live = LampsLive::default();
    let Some(draw) = draw_of(face) else {
        return live;
    };
    let cells = in_use(node.descriptor, &draw, &node.params);
    let Some(lit) = read(id, widget, face, draw.lit, readings).and_then(|port| cell(port, cells)) else {
        return live;
    };
    let fade = draw.fade.and_then(|(from, mix)| {
        let from = read(id, widget, face, from, readings).and_then(|port| cell(port, cells))?;
        let mix = read(id, widget, face, mix, readings)?.clamp(0.0, 1.0);
        (from != lit && mix < 1.0).then_some((from, mix))
    });
    live.now = Some(lit);
    match fade {
        Some((from, mix)) => {
            live.fills[lit] = mix;
            live.fills[from] = 1.0 - mix;
        }
        None => live.fills[lit] = 1.0,
    }
    live
}

/// The name of the port at cell `index`, as its label: "Gate 3".
fn port_name(d: &ModuleDescriptor, draw: &LampsDraw, index: usize) -> &'static str {
    let ports = if draw.outputs { d.outputs } else { d.inputs };
    ports.get(draw.first + index).map_or("", |port| port.label)
}

/// The spoken line's live part: "Gate 3 high.", "Fading from In 1 to
/// In 2.", or with none lit, the module's own words, as "Off: Enable is
/// low." (module-faces.md, The lamp column).
pub(crate) fn live_words(d: &ModuleDescriptor, face: &FaceSpec, live: &LampsLive) -> String {
    let Some(draw) = draw_of(face) else {
        return String::new();
    };
    let Some(now) = live.now else {
        return draw.off.unwrap_or("").to_string();
    };
    match live.lit().find(|&cell| cell != now) {
        Some(from) => format!(
            "Fading from {} to {}.",
            port_name(d, &draw, from),
            port_name(d, &draw, now)
        ),
        None => format!("{} {}.", port_name(d, &draw, now), draw.verb),
    }
}

#[cfg(test)]
mod tests;
