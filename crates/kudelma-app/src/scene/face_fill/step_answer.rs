//! Filling a time trace that shows the answer to one step, while its input
//! has no cable (module-faces.md, The step answer).

use super::*;

/// Sets the picture and the words of a time trace that shows the answer to
/// one step, on the axis a drag `held` (module-faces.md, The step answer).
pub(super) fn fill(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &kudelma_core::FaceSpec),
    step: kudelma_core::StepDraw,
    held: Option<f32>,
) {
    use kudelma_canvas::FacePicture::Wave;
    let mut face_value = crate::faces::step::value(node.descriptor, face, step, node, held);
    // The modulated slopes are a live value, set apart: keep the ones shown.
    let shown = values.get(id.0, index).and_then(|v| v.face.as_ref());
    if let (Some(Wave(old)), Wave(new)) = (shown.map(|f| &f.picture), &mut face_value.picture) {
        new.live.clone_from(&old.live);
    }
    let text = format!("{} {}", face_value.parts[1..].join(" "), crate::faces::PRESS_S);
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
    }
}
