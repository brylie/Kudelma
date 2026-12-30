//! The copies strip's cloud, from its settings, and its live bands, from its module's read-out
//! (module-faces.md, The copies strip; telemetry.md, Module read-outs). The
//! Oscillator draws one for its unison.

use kudelma_canvas::{CopiesLive, CopiesPicture, CopyMark, FacePicture, FaceValue};
use kudelma_core::{Controller, CopiesDraw, CopiesNow, FaceDraw, ModuleId, Node};

/// What the strip's hover text says of its axis.
pub(crate) const HOVER: &str =
    "Each copy's pitch now, in cents from the pitch. The glow is how far each copy drifts from its place.";

/// The copies that module `id` plays now; none before it has run.
fn read_now(controller: &Controller, id: ModuleId) -> CopiesNow {
    let mut words = [0; CopiesNow::WORDS];
    controller.readout(id, &mut words);
    CopiesNow::read(&words)
}

/// The key of the still picture: the settings its cloud follows, and no other,
/// so the points are worked out for a turn of one of those alone (ADR-0119).
fn key(draw: &CopiesDraw, node: &Node) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for index in draw.follows.iter().filter_map(|name| node.descriptor.param_index(name)) {
        node.params[index].to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

/// The still picture, under the stable name `name`. It works the whole cloud
/// out, so it is called when [`key`] changes and at no other time.
pub(crate) fn value(name: String, draw: &CopiesDraw, node: &Node) -> FaceValue {
    let cloud = (draw.cloud)(&node.params);
    FaceValue {
        line: name.clone(),
        key: key(draw, node),
        parts: vec![name],
        picture: FacePicture::Copies(CopiesPicture::new(
            cloud.columns,
            &cloud.points,
            cloud.light,
            cloud.reach,
        )),
        ..FaceValue::default()
    }
}

/// How much of the ripples shows, at the values that play: with what is
/// assigned to them, since quick copies are quick either way.
fn ripples(controller: &Controller, (id, node): (ModuleId, &Node), draw: &CopiesDraw) -> f32 {
    let playing = draw.ripples_follow.map(|name| {
        let index = node.descriptor.param_index(name)?;
        let moved = crate::faces::band::modulated_hz(controller, id, node, index);
        Some(moved.unwrap_or(node.params[index]))
    });
    let [Some(first), Some(second)] = playing else {
        return 0.0;
    };
    (draw.ripples)([first, second])
}

/// The marks of `now`, with `ripples` of the ripples beside them.
fn live(now: &CopiesNow, ripples: f32) -> CopiesLive {
    let mut live = CopiesLive {
        ripples,
        ..CopiesLive::default()
    };
    for (mark, copy) in live.marks.iter_mut().zip(now.copies) {
        *mark = CopyMark {
            cents: copy.cents,
            level: copy.level,
        };
    }
    live
}

/// The strip's picture and marks. The light thread says when to read them, so
/// they step while motion is reduced; before it has, as in a picture drawn
/// with no window, they are read here.
pub(crate) fn fill(
    values: &mut kudelma_canvas::PanelValues,
    controller: &Controller,
    hierarchy: &kudelma_patch::Hierarchy,
    (id, node, index): (ModuleId, &Node, usize),
    (name, draw, readings): (String, &CopiesDraw, &super::FaceReadings),
) {
    let now = readings
        .copies
        .get(&id.0)
        .copied()
        .unwrap_or_else(|| read_now(controller, id));
    let live = live(&now, ripples(controller, (id, node), draw));
    let kept = values.get(id.0, index).and_then(|value| value.face.as_ref());
    let face = match kept {
        Some(kept) if kept.key == key(draw, node) => kept.clone(),
        _ => value(name, draw, node),
    };
    let value = kudelma_canvas::WidgetValue {
        face: Some(face),
        ..Default::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set(tile, index, value.clone());
        values.set_copies_live(tile, index, live);
    }
}

impl crate::App {
    /// Reads the copies of each strip that the light thread woke.
    pub(crate) fn take_copies(&mut self, woken: &[(u32, crate::lights::readouts::Wake)]) {
        if woken.is_empty() {
            return;
        }
        let controller = &self.session.controller;
        let shown = &mut self.session.copies;
        shown.retain(|id, _| controller.graph().node(ModuleId(*id)).is_some());
        for &(module, _) in woken {
            let id = ModuleId(module);
            let has_strip = controller.graph().node(id).is_some_and(|node| {
                let mut faces = node.descriptor.panel.widgets.iter().filter_map(|w| w.face_spec());
                faces.any(|face| matches!(face.draws, FaceDraw::Copies(_)))
            });
            if has_strip {
                shown.insert(module, read_now(controller, id));
            }
        }
    }
}

#[cfg(test)]
mod tests;
