//! The stereo field face in the app (module-faces.md, The stereo field
//! face): where a sound sits between left and right, or how wide it is, from
//! the module's settings and its display values.

use super::{FaceReadings, VOICE_ONE, voices};
use crate::chord_words::capitalised;
use kudelma_canvas::{FacePicture, FaceValue, FieldLive, FieldPicture, HandlePlace};
use kudelma_core::{Controller, FaceDraw, FaceSpec, FieldDraw, ModuleDescriptor, ModuleId, Node};

/// How far the place or the width in use must be from the set one, as a share
/// of its range, to count as moved.
const APART: f32 = 0.01;

/// The words while nothing comes in.
const SILENT: &str = "No input.";

/// The value of the face's one handle at `params`, as a share of its range.
fn share(d: &ModuleDescriptor, face: &FaceSpec, params: &[f32]) -> f32 {
    let index = face.handles.first().and_then(|handle| d.param_index(handle.along));
    index.map_or(0.0, |index| d.params[index].normalize(params[index]))
}

/// The still picture and its words: the one value the handle sets.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Field(draw) = face.draws else {
        return FaceValue::default();
    };
    let at = share(d, face, &node.params);
    let wide = matches!(draw, FieldDraw::Wide { .. });
    let settings = super::settings(d, face, node).join(", ");
    let parts = vec![
        format!("{}.", super::name(d, face, &node.params)),
        format!("{}.", capitalised(&settings)),
    ];
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    at.to_bits().hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles: vec![HandlePlace {
            x: if wide { 0.5 } else { at },
            y: at,
            shown: true,
            lifted: None,
        }],
        picture: FacePicture::Field(if wide {
            FieldPicture::Wide {
                reach: at,
                live: Vec::new(),
            }
        } else {
            FieldPicture::Place
        }),
        ..FaceValue::default()
    }
}

/// The band's edge at the modulated values, to draw dashed; empty where it
/// lies on the set one, and for a track, whose white mark says it.
pub(crate) fn live_points(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    draw: FieldDraw,
    set: &[f32],
    live: &[f32],
) -> Vec<[f32; 2]> {
    let (set, live) = (share(d, face, set), share(d, face, live));
    if matches!(draw, FieldDraw::Place { .. }) || (set - live).abs() < APART {
        return Vec::new();
    }
    vec![[0.0, live], [1.0, live]]
}

/// Display value `name` as the face read it, if it read it.
fn read(id: ModuleId, widget: usize, face: &FaceSpec, name: &str, readings: &FaceReadings) -> Option<f32> {
    let index = face.reads.iter().position(|read| *read == name)?;
    let value = readings.reads.get(&(id.0, widget, index)).copied()?;
    value.is_finite().then_some(value)
}

/// What the module does now, for the overlay.
pub(crate) fn live(
    (id, node): (ModuleId, &Node),
    widget: usize,
    face: &FaceSpec,
    draw: FieldDraw,
    readings: &FaceReadings,
) -> FieldLive {
    let level = |name| crate::live::normalise(read(id, widget, face, name, readings).unwrap_or(0.0));
    let d = node.descriptor;
    match draw {
        FieldDraw::Place { now, sides } => {
            let place = read(id, widget, face, now, readings).and_then(|value| {
                let index = d.param_index(face.handles.first()?.along)?;
                Some(d.params[index].normalize(value))
            });
            FieldLive {
                now: Some(place.unwrap_or_else(|| share(d, face, &node.params))),
                levels: sides.map(level),
                mono: false,
            }
        }
        FieldDraw::Wide { mid, side } => {
            let levels = [mid, side].map(level);
            FieldLive {
                now: None,
                levels,
                mono: levels[0] > 0.0 && levels[1] <= 0.0,
            }
        }
    }
}

/// What the module does now, in words: the place where it differs from the
/// set one, and the levels.
pub(crate) fn live_words(node: &Node, face: &FaceSpec, draw: FieldDraw, live: &FieldLive) -> String {
    let d = node.descriptor;
    let db = |level: f32| {
        if level > 0.0 {
            kudelma_core::minus_signs(&format!("{:.0} dB", crate::live::position_db(level)))
        } else {
            "silent".to_string()
        }
    };
    let mut words = Vec::new();
    let set = share(d, face, &node.params);
    if let Some(now) = live.now.filter(|now| (now - set).abs() >= APART)
        && let Some(index) = face.handles.first().and_then(|handle| d.param_index(handle.along))
    {
        let spec = &d.params[index];
        words.push(format!("Now {}.", super::value_words(spec, spec.denormalize(now))));
    }
    let [first, second] = live.levels;
    words.push(match draw {
        _ if first <= 0.0 && second <= 0.0 => SILENT.to_string(),
        FieldDraw::Place { .. } => format!("Left {}, right {}.", db(first), db(second)),
        FieldDraw::Wide { .. } if live.mono => "Mono.".to_string(),
        FieldDraw::Wide { .. } => format!("Side part {}.", db(second)),
    });
    words.join(" ")
}

/// The face's whole line: its words, what it does now, and whose voice that
/// is in a polyphonic patch.
pub(super) fn whole_line(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    (widget, face, draw): (usize, &FaceSpec, FieldDraw),
    readings: &FaceReadings,
) -> String {
    let d = node.descriptor;
    let now = live((id, node), widget, face, draw, readings);
    let mut words = vec![value(d, face, node).line, live_words(node, face, draw, &now)];
    if voices(controller, id) > 1 {
        words.push(VOICE_ONE.to_string());
    }
    words.join(" ")
}

#[cfg(test)]
mod tests;
