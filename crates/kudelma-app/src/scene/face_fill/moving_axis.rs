//! Filling the faces whose axis moves with their settings: a voice fan, a
//! lane face, and value bars (module-faces.md, The voice fan, The lane form, The
//! value bars).

use super::*;

/// Fills a voice fan, a lane face, or value bars, whose axis moves with its settings, and
/// its dashed marks on the axis it shows now.
pub(super) fn fill(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &'static kudelma_core::FaceSpec),
    readings: &crate::faces::FaceReadings,
    (controller, reaches, source): (&Controller, &Reaches, &mut LiveSource<'_>),
) {
    let from = (id, node, index, face);
    if matches!(face.draws, kudelma_core::FaceDraw::Lane(_)) {
        let asked = crate::faces::lane::Asked::read(controller, (id, index), readings);
        fill_lane(values, hierarchy, from, &asked);
    } else if let kudelma_core::FaceDraw::ValueBars(draw) = face.draws {
        crate::faces::value_bars::fill(values, controller, hierarchy, from, (&draw, readings));
    } else {
        let held = readings.held_axes.get(&(id.0, index)).copied();
        fill_fan(values, controller, hierarchy, from, held);
    }
    let drawn = Drawn::of(values, id, index);
    let points = |live: &[f32]| modulated(face, (id, node), (controller, None), live, drawn).unwrap_or_default();
    let modulation = (controller, reaches, source);
    dashed_curve(values, hierarchy, (id, node, index), modulation, points, false);
}

/// Sets a voice fan's picture and its description, for as many voices as its
/// cable has now, on the axis that a drag `held` (module-faces.md, The voice
/// fan).
fn fill_fan(
    values: &mut PanelValues,
    controller: &Controller,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &kudelma_core::Node, usize, &kudelma_core::FaceSpec),
    held: Option<f32>,
) {
    let voices = crate::faces::fan::count(controller, id);
    let mut face_value = crate::faces::fan::value(node.descriptor, face, node, voices, held);
    // The live line is a live value, set apart: keep the one shown.
    if let (Some(kudelma_canvas::FacePicture::Fan(old)), kudelma_canvas::FacePicture::Fan(new)) = (
        values
            .get(id.0, index)
            .and_then(|v| v.face.as_ref())
            .map(|f| &f.picture),
        &mut face_value.picture,
    ) {
        new.live.clone_from(&old.live);
    }
    let parts = face_value.parts.clone();
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set(tile, index, value.clone());
    }
    let live = crate::faces::notes::live_params(controller, id, node);
    note_words(values, hierarchy, (id, node, index, face), &parts, live.as_deref());
}
