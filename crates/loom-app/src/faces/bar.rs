//! What a bar face draws, from the Transport's parameters and its `place`
//! and `running` display values (module-faces.md, The bar form).

use super::FaceReadings;
use loom_canvas::{BarLive, BarPicture, FacePicture, FaceValue};
use loom_core::{FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node};

/// The time signature a bar face's module plays: the Transport's own
/// settings, as the engine takes them.
fn signature(node: &Node) -> loom_core::TimeSignature {
    loom_modules::transport::settings_of(&node.params).1
}

/// The still picture and its words: one cell for each beat, grouped as the
/// time signature counts them, and the face's name.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let signature = signature(node);
    let starts: Vec<bool> = (0..signature.numerator)
        .map(|beat| signature.starts_group(beat))
        .collect();
    let parts = vec![format!("{}.", super::name(d, face, &node.params))];
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    starts.hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Bar(BarPicture { starts }),
        ..FaceValue::default()
    }
}

/// Display value `name`, as the face read it, if it read it.
fn read(id: ModuleId, widget: usize, face: &FaceSpec, name: &str, readings: &FaceReadings) -> Option<f32> {
    let index = face.reads.iter().position(|read| *read == name)?;
    let value = readings.reads.get(&(id.0, widget, index)).copied()?;
    value.is_finite().then_some(value)
}

/// Where the transport is, for the overlay: the bar from 1, the beat from
/// 0 at most the last cell, and how far through it. With motion reduced
/// the beat is filled whole. Before any reading it stands at bar 1, beat 1.
pub(crate) fn live(id: ModuleId, widget: usize, face: &FaceSpec, node: &Node, readings: &FaceReadings) -> BarLive {
    let FaceDraw::Bar(draw) = face.draws else {
        return BarLive::default();
    };
    let beats = signature(node).numerator.max(1) as usize;
    let place = read(id, widget, face, draw.place, readings).unwrap_or(0.0).max(0.0);
    let running = read(id, widget, face, draw.running, readings).is_some_and(|value| value >= 0.5);
    let bar = place.floor();
    let into_bar = f64::from(place - bar) * beats as f64;
    let beat = (into_bar.floor() as usize).min(beats - 1);
    // With motion reduced the beat is drawn whole, so only a new beat, at
    // the first 250 ms step after it starts, changes what the row shows.
    let fill = if readings.reduced {
        1.0
    } else {
        (into_bar - beat as f64).clamp(0.0, 1.0) as f32
    };
    BarLive {
        bar: bar as u32 + 1,
        beat,
        fill,
        running,
        whole: readings.reduced,
    }
}

/// The spoken line's live part: "Bar 12, beat 3 of 4." or, stopped,
/// "Stopped at bar 12, beat 3 of 4." (module-faces.md, The bar form).
pub(crate) fn live_words(live: &BarLive, beats: usize) -> String {
    let beat = live.beat + 1;
    if live.running {
        format!("Bar {}, beat {beat} of {beats}.", live.bar)
    } else {
        format!("Stopped at bar {}, beat {beat} of {beats}.", live.bar)
    }
}

#[cfg(test)]
mod tests;
