//! Filling a lane face: gates that have a length, on a time axis
//! (module-faces.md, The lane form).

use super::*;

/// Sets a lane face's words and gates from `asked`, what its module
/// published, on the axis a knob's turn holds or its own (module-faces.md, The lane
/// form).
pub(crate) fn fill_lane(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &kudelma_core::Node, usize, &kudelma_core::FaceSpec),
    asked: &crate::faces::lane::Asked,
) {
    use crate::faces::lane;
    let mut face_value = lane::value(node.descriptor, face, node, asked);
    // The dashed marks are set apart, so those shown are kept.
    let shown = values.get(id.0, index).and_then(|v| v.face.as_ref());
    if let (Some(kudelma_canvas::FacePicture::Lane(old)), kudelma_canvas::FacePicture::Lane(new)) =
        (shown.map(|shown| &shown.picture), &mut face_value.picture)
    {
        new.live.clone_from(&old.live);
    }
    let live = lane::live(face, node, asked);
    let mut description: Vec<String> = face_value.parts.iter().skip(1).cloned().collect();
    description.extend(Some(lane::measured_words(face, node, asked)).filter(|words| !words.is_empty()));
    description.push(crate::faces::PRESS_S.to_string());
    let text = description.join(" ");
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
        values.set_lane_live(tile, index, live.clone());
    }
}
