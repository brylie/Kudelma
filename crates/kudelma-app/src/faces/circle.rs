//! The circle face in the app (module-faces.md, The circle face): two outputs
//! a quarter cycle apart, as a dot on a circle as wide as the sound is loud,
//! from the module's display values.

use super::{FaceReadings, VOICE_ONE, voices};
use kudelma_canvas::{CircleLive, FacePicture, FaceValue};
use kudelma_core::{CircleDraw, Controller, FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node};

/// Where the dot stands with reduced motion: halfway between the two axes, so
/// both its lines show.
const STILL_TURN: f32 = 0.125;

/// The least level that is not silence: one step of a light.
const LEAST: f32 = 1.0 / 255.0;

/// The still picture and its words: no parameter changes them.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    let FaceDraw::Circle(draw) = face.draws else {
        return FaceValue::default();
    };
    let [across, up, size] = draw.names;
    let parts = vec![
        format!("{}.", super::name(d, face, &node.params)),
        format!("{across} goes across and {up} goes up. The circle's size is {size}."),
    ];
    FaceValue {
        line: parts.join(" "),
        key: 1,
        parts,
        picture: FacePicture::Circle(draw.names),
        ..FaceValue::default()
    }
}

/// What the module does now, for the overlay. With reduced motion the dot
/// stays in its place, and the circle still follows the level.
pub(crate) fn live(
    id: ModuleId,
    widget: usize,
    face: &FaceSpec,
    draw: CircleDraw,
    readings: &FaceReadings,
) -> CircleLive {
    let read = |name: &str| {
        let index = face.reads.iter().position(|read| *read == name)?;
        let value = readings.reads.get(&(id.0, widget, index)).copied()?;
        value.is_finite().then_some(value.clamp(0.0, 1.0))
    };
    let level = read(draw.level).filter(|level| *level >= LEAST).unwrap_or(0.0);
    let turn = if readings.reduced {
        STILL_TURN
    } else {
        read(draw.turn).unwrap_or(STILL_TURN)
    };
    CircleLive { level, turn }
}

/// What the module does now, in words: how loud the sound is. The turning is
/// not said, as it never holds still.
pub(crate) fn live_words(live: &CircleLive) -> String {
    if live.level > 0.0 {
        format!("Level {:.0}%.", live.level * 100.0)
    } else {
        "No input.".to_string()
    }
}

/// The face's whole line: its words, what it does now, and whose voice that
/// is in a polyphonic patch.
pub(super) fn whole_line(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    (widget, face, draw): (usize, &FaceSpec, CircleDraw),
    readings: &FaceReadings,
) -> String {
    let now = live(id, widget, face, draw, readings);
    let mut words = vec![value(node.descriptor, face, node).line, live_words(&now)];
    if voices(controller, id) > 1 {
        words.push(VOICE_ONE.to_string());
    }
    words.join(" ")
}

#[cfg(test)]
mod tests;
