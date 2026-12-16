//! A body face's picture and words, from its module's display values
//! (module-faces.md, The body form). Bars and Bells draws it.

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
}

/// What module `id`'s body face, its widget `widget`, reads now.
pub(crate) fn now(
    id: ModuleId,
    widget: usize,
    d: &ModuleDescriptor,
    face: &FaceSpec,
    readings: &FaceReadings,
) -> BodyNow {
    let FaceDraw::Body { swing, rings, .. } = face.draws else {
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
    }
}

/// The face's value: its picture, its handle, its readout, and its spoken
/// line in sentences, for a module running `voices` voices. The swing is neither
/// spoken nor in the picture: it never holds still, so the overlay draws it.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, now: BodyNow, voices: u32) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Body {
        shape: of, place, glow, ..
    } = face.draws
    else {
        return FaceValue::default();
    };
    let params = &node.params;
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    let mut handles = Vec::new();
    let mut readouts = Vec::new();
    for handle in face.handles {
        let Some(index) = d.param_index(handle.along) else {
            continue;
        };
        let spec = &d.params[index];
        let shown = d.is_shown(index, params);
        handles.push(loom_canvas::body_handle_place(place(params), shown));
        let words = super::value_words(spec, params[index]);
        if shown {
            parts.push(format!("{} {words}.", spec.label));
        }
        readouts.push((spec.label.to_string(), words));
    }
    let corner = if now.rings > 0.0 {
        format!("Rings {}", loom_core::seconds_text(f64::from(now.rings), None))
    } else {
        String::new()
    };
    if !corner.is_empty() {
        parts.push(format!("{corner}."));
    }
    if voices > 1 {
        parts.push(super::VOICE_ONE.to_string());
    }
    let picture = BodyPicture {
        shape: shape(of(params)),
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
