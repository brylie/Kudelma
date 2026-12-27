//! Fills the faces of two outputs measured together: the circle face of a
//! quarter-cycle pair, and the stereo field face of a left and a right side
//! (module-faces.md, The circle face, The stereo field face).

use super::*;

/// Sets a circle face's picture, its words, and what it shows now
/// (module-faces.md, The circle face).
pub(super) fn fill_circle(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &kudelma_core::FaceSpec),
    (draw, readings): (kudelma_core::CircleDraw, &crate::faces::FaceReadings),
) {
    use crate::faces::circle;
    let face_value = circle::value(node.descriptor, face, node);
    let live = circle::live(id, index, face, draw, readings);
    let now = circle::live_words(&live);
    let text = format!("{} {now}", face_value.parts[1..].join(" "));
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
        values.set_circle_live(tile, index, live);
    }
}

/// Sets a stereo field face's picture, its words, and what it shows now
/// (module-faces.md, The stereo field face).
pub(super) fn fill_field(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &kudelma_core::FaceSpec),
    (draw, readings): (kudelma_core::FieldDraw, &crate::faces::FaceReadings),
) {
    use crate::faces::field;
    use kudelma_canvas::{FacePicture, FieldPicture};
    let mut face_value = field::value(node.descriptor, face, node);
    // The modulated band is a live value, set apart: keep the one shown.
    let shown = values.get(id.0, index).and_then(|v| v.face.as_ref());
    if let (
        Some(FacePicture::Field(FieldPicture::Wide { live: old, .. })),
        FacePicture::Field(FieldPicture::Wide { live: new, .. }),
    ) = (shown.map(|f| &f.picture), &mut face_value.picture)
    {
        new.clone_from(old);
    }
    let live = field::live((id, node), index, face, draw, readings);
    let now = field::live_words(node, draw, &live);
    let text = format!("{} {now}", face_value.parts[1..].join(" "));
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
        values.set_field_live(tile, index, live);
    }
}
