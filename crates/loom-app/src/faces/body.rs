//! A body face's picture and words, from its module's display values
//! (module-faces.md, The body form).

use super::FaceReadings;
use loom_canvas::{BodyPicture, FacePicture, FaceValue};
use loom_core::{FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node};

/// What a body face reads now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct BodyNow {
    /// How far it swings, from 0 to 1.
    pub swing: f32,
    /// How long its note rings, in seconds; 0 before the module has run.
    pub rings: f32,
    /// How far the wires under a skin are thrown, from 0 to 1.
    pub rattle: f32,
    /// Where the hand or the stick is, from 0 at the left to 1 at the right. `None`
    /// before the module has run, and on one that no hand moves.
    pub moves: Option<f32>,
}

/// What module `id`'s body face, its widget `widget`, reads now.
pub(crate) fn now(
    id: ModuleId,
    widget: usize,
    d: &ModuleDescriptor,
    face: &FaceSpec,
    readings: &FaceReadings,
) -> BodyNow {
    let FaceDraw::Body {
        swing,
        rings,
        rattle,
        moves,
        ..
    } = face.draws
    else {
        return BodyNow::default();
    };
    let read = |name: &str| {
        let index = face.reads.iter().position(|read| *read == name)?;
        d.display_index(name)?;
        let value = readings.reads.get(&(id.0, widget, index)).copied()?;
        value.is_finite().then_some(value)
    };
    BodyNow {
        swing: read(swing).unwrap_or(0.0),
        rings: read(rings).unwrap_or(0.0),
        rattle: rattle.and_then(read).unwrap_or(0.0),
        moves: moves.and_then(read),
    }
}

/// The shape the canvas draws for `shape`.
fn shape(shape: loom_core::BodyShape) -> loom_canvas::BodyShape {
    match shape {
        loom_core::BodyShape::Bar => loom_canvas::BodyShape::Bar,
        loom_core::BodyShape::Tube => loom_canvas::BodyShape::Tube,
        loom_core::BodyShape::Bowl => loom_canvas::BodyShape::Bowl,
        loom_core::BodyShape::Tine => loom_canvas::BodyShape::Tine,
        loom_core::BodyShape::String => loom_canvas::BodyShape::String,
        loom_core::BodyShape::Skin { wires } => loom_canvas::BodyShape::Skin { wires },
        loom_core::BodyShape::Shell { beads } => loom_canvas::BodyShape::Shell { beads },
        loom_core::BodyShape::Notches { count } => loom_canvas::BodyShape::Notches { count },
        loom_core::BodyShape::Bowed { bows, weight, turns } => loom_canvas::BodyShape::Bowed { bows, weight, turns },
    }
}

/// The face's value: its picture, its handle, its readout, and its spoken
/// line in sentences, for a module running `voices` voices. The swing, the rattle,
/// and the hand are neither spoken nor in the picture: they never hold still, so
/// the overlay draws them.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, now: BodyNow, voices: u32) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Body {
        shape: of,
        place,
        glow,
        words,
        ..
    } = face.draws
    else {
        return FaceValue::default();
    };
    let params = &node.params;
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    let shape = shape(of(params));
    let mut handles = Vec::new();
    let mut readouts = Vec::new();
    for handle in face.handles {
        let Some(index) = d.param_index(handle.along) else {
            continue;
        };
        let spec = &d.params[index];
        let shown = d.is_shown(index, params);
        handles.push(loom_canvas::body_handle_place(shape, place(params), shown));
        let words = super::value_words(spec, params[index]);
        if shown {
            parts.push(format!("{} {words}.", spec.label));
        }
        readouts.push((spec.label.to_string(), words));
    }
    let corner = match words(params) {
        loom_core::BodyWords::Time(word) if now.rings > 0.0 => {
            let time = loom_core::seconds_text(f64::from(now.rings), None);
            format!("{word} {time}")
        }
        loom_core::BodyWords::Time(_) => String::new(),
        loom_core::BodyWords::Says(word) => word.to_string(),
        loom_core::BodyWords::Counts(count, what) => format!("{count} {what}"),
    };
    if !corner.is_empty() {
        parts.push(format!("{corner}."));
    }
    if voices > 1 {
        parts.push(super::VOICE_ONE.to_string());
    }
    let picture = BodyPicture {
        shape,
        place: place(params),
        glow: glow
            .and_then(|name| d.param_index(name))
            .map_or(0.0, |index| d.params[index].normalize(params[index])),
        corner,
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    format!("{picture:?}").hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles,
        readouts,
        picture: FacePicture::Body(picture),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
