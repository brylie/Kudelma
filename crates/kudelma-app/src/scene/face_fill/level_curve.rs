//! Filling a level curve's picture, words, and dots.

use super::*;

/// Sets a level curve's dashed curve at the modulated values, then its
/// picture, which keeps that curve, its words, and each voice's level. The
/// levels and the words' last
/// sentence are live values (module-faces.md, The level curve in a port
/// row).
pub(super) fn fill(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &kudelma_core::FaceSpec),
    (draw, readings): (&kudelma_core::LevelCurveDraw, &crate::faces::FaceReadings),
    modulation: (&Controller, &Reaches, &mut LiveSource<'_>),
) {
    use crate::faces::level_curve;
    let controller = modulation.0;
    let points = |live: &[f32]| level_curve::live_points(draw, &node.params, live);
    dashed_curve(values, hierarchy, (id, node, index), modulation, points, true);
    let mut face_value = level_curve::value(node.descriptor, face, draw, node);
    let shown = values.get(id.0, index).and_then(|value| value.face.as_ref());
    if let (Some(kudelma_canvas::FacePicture::LevelCurve(old)), kudelma_canvas::FacePicture::LevelCurve(new)) =
        (shown.map(|face| &face.picture), &mut face_value.picture)
    {
        new.live.clone_from(&old.live);
    }
    let live = level_curve::live(controller, (id, node, index, face), draw, readings);
    let played = crate::faces::notes::live_params(controller, id, node);
    let played = played.as_deref().unwrap_or(&node.params);
    // It takes no focus, so its words do not say to press S.
    let text = format!(
        "{} {}",
        face_value.parts[1..].join(" "),
        level_curve::live_words(draw, played, live.as_ref())
    );
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|slot| slot.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
        values.set_levels_live(tile, index, live.unwrap_or_default());
    }
}
