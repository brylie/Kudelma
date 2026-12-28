//! The copies strip's picture and live marks, from its module's read-out
//! (module-faces.md, The copies strip; telemetry.md, Module read-outs). The
//! Oscillator draws one for its unison.

use kudelma_canvas::{CopiesLive, CopyMark, FacePicture, FaceValue};
use kudelma_core::{Controller, CopiesNow, FaceDraw, ModuleId};

/// What the strip's hover text says of its axis.
pub(crate) const HOVER: &str = "Each copy's pitch now, in cents from the pitch.";

/// The copies that module `id` plays now; none before it has run.
fn read_now(controller: &Controller, id: ModuleId) -> CopiesNow {
    let mut words = [0; CopiesNow::WORDS];
    controller.readout(id, &mut words);
    CopiesNow::read(&words)
}

/// The still picture, under the stable name `name`: it never changes.
pub(crate) fn value(name: String) -> FaceValue {
    FaceValue {
        line: name.clone(),
        parts: vec![name],
        picture: FacePicture::Copies,
        ..FaceValue::default()
    }
}

/// The marks of `now`.
fn live(now: &CopiesNow) -> CopiesLive {
    let mut live = CopiesLive::default();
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
    (id, index): (ModuleId, usize),
    (name, readings): (String, &super::FaceReadings),
) {
    let now = readings
        .copies
        .get(&id.0)
        .copied()
        .unwrap_or_else(|| read_now(controller, id));
    let live = live(&now);
    let value = kudelma_canvas::WidgetValue {
        face: Some(value(name)),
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
                faces.any(|face| matches!(face.draws, FaceDraw::Copies))
            });
            if has_strip {
                shown.insert(module, read_now(controller, id));
            }
        }
    }
}

#[cfg(test)]
mod tests;
