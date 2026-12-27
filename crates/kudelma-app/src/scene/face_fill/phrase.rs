//! The fill of a phrase picture (module-faces.md, The phrase picture).

use super::*;

/// Sets a phrase picture's notes, words, and where it is at `state`, what its
/// module published (module-faces.md, The phrase picture).
pub(crate) fn fill_phrase(
    values: &mut PanelValues,
    (hierarchy, tempo): (&Hierarchy, kudelma_core::Tempo),
    (id, node, index, face): (ModuleId, &kudelma_core::Node, usize, &kudelma_core::FaceSpec),
    state: &kudelma_core::PhraseState,
) {
    let face_value = crate::faces::phrase::value(node.descriptor, face, node, tempo, state);
    let mut description: Vec<String> = face_value.parts.iter().skip(1).cloned().collect();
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
    }
    move_phrase(values, hierarchy, (id, index), state);
}

/// Moves a phrase picture's live marks to `state`, over the notes it has.
pub(crate) fn move_phrase(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, index): (ModuleId, usize),
    state: &kudelma_core::PhraseState,
) {
    let still = values.get(id.0, index).and_then(|value| value.face.as_ref());
    let Some(live) = still.map(|still| crate::faces::phrase::live(still, state)) else {
        return;
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set_phrase_live(tile, index, live.clone());
    }
}
