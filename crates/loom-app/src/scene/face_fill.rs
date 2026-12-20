//! Filling a face's value from its module's state: each face kind's
//! fill, which the panel values' update calls for every shown face
//! (module-faces.md, A face as a panel widget).

use super::*;

/// Each parameter's modulation reaches, by module and parameter, as
/// `crate::modulation::reaches` gives them.
type Reaches = BTreeMap<(ModuleId, usize), Vec<crate::modulation::Reach>>;

/// Sets one contour face's picture, description, and live dot: the
/// picture under the axis a drag holds, the dot where voice 1 is, and the
/// stage it is in, which the description says while the voice plays
/// (module-faces.md, The contour form).
pub(super) fn fill_contour(
    values: &mut PanelValues,
    controller: &Controller,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &loom_core::Node, usize, &loom_core::FaceSpec),
    readings: &crate::faces::FaceReadings,
) {
    let held = readings.held_axes.get(&(id.0, index)).copied();
    // A few hundred points: cheap to lay out again, and the panel values
    // keep the picture when its key has not changed.
    let face_value = crate::faces::contour::value(node.descriptor, face, node, held);
    let (live, stages) = crate::faces::contour::live(id, index, face, node, readings, held);
    let mut description: Vec<String> = face_value.parts.iter().skip(1).cloned().collect();
    description.extend(crate::faces::contour::live_words(&stages));
    // Only a face that shows voice 1 alone says so.
    if !live.every_voice && crate::faces::voices(controller, id) > 1 {
        description.push(crate::faces::VOICE_ONE.to_string());
    }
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
        values.set_contour_live(tile, index, live);
    }
}

/// Sets a bar face's picture, description, and where the transport is
/// (module-faces.md, The bar form). The cells are built again only when
/// the time signature changes; where the transport is, is a live value.
pub(super) fn fill_bar(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &loom_core::Node, usize, &loom_core::FaceSpec),
    readings: &crate::faces::FaceReadings,
) {
    let face_value = crate::faces::bar::value(node.descriptor, face, node);
    let live = crate::faces::bar::live(id, index, face, node, readings);
    let beats = match &face_value.picture {
        loom_canvas::FacePicture::Bar(picture) => picture.beats(),
        _ => 0,
    };
    let mut description: Vec<String> = face_value.parts.iter().skip(1).cloned().collect();
    description.push(crate::faces::bar::live_words(&live, beats));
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
        values.set_bar_live(tile, index, live);
    }
}

/// Sets a waveform face's picture, description, and its dot
/// (module-faces.md, The Waveform face). The cycle is built again only
/// when a setting or the notes change; the dot is a live value.
pub(super) fn fill_wave(
    values: &mut PanelValues,
    controller: &Controller,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &loom_core::Node, usize, &loom_core::FaceSpec),
    readings: &crate::faces::FaceReadings,
) {
    let mut notes = crate::faces::wave::notes(id, index, face, node.descriptor, readings);
    if let loom_core::FaceDraw::Waveform(loom_core::WaveformDraw { words: Some(words), .. }) = face.draws
        && notes.is_empty()
    {
        notes = panel_text(controller, (id, node), words, None);
    }
    let captured = readings.captures.get(&(id.0, index)).map(Vec::as_slice);
    let face_value = crate::faces::wave::value(node.descriptor, face, node, &notes, captured);
    let live = crate::faces::wave::live(id, index, face, node, readings, captured);
    let mut description: Vec<String> = face_value.parts.iter().skip(1).cloned().collect();
    if captured.is_some() {
        description.push(crate::faces::wave::FOLLOWING.to_string());
    }
    if crate::faces::voices(controller, id) > 1 && face_value.parts.len() < 3 && notes.is_empty() {
        description.push(crate::faces::VOICE_ONE.to_string());
    }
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
        values.set_contour_live(tile, index, live);
    }
}

/// Sets the dashed curve of face `index` of module `id`: its shape as it
/// moves now: `points` turns the live parameters into the curve's points.
/// No modulation leaves no dashed curve. `as_live` sets it as a live value,
/// as a frame's refresh does (module-faces.md, The contour form, The
/// Waveform face).
pub(super) fn dashed_curve(
    values: &mut PanelValues,
    hierarchy: &Hierarchy,
    (id, node, index): (ModuleId, &Node, usize),
    (controller, reaches, source): (&Controller, &Reaches, &mut LiveSource<'_>),
    points: impl Fn(&[f32]) -> Vec<[f32; 2]>,
    as_live: bool,
) {
    let moved =
        (0..node.params.len()).filter(|&p| reaches.get(&(id, p)).is_some_and(|all| all.iter().any(|r| r.enabled)));
    let live = live_shape::live_params(controller, (id, node), moved, source)
        .map(|live| points(&live))
        .unwrap_or_default();
    set_contour_live_shape(values, hierarchy, (id, index), live, as_live);
}

/// Fills face `index` of module `id`, whatever its kind: the kinds with a
/// fill of their own take it, a contour or a waveform face with its dashed
/// modulated curve, and every other face the general fill from its stored
/// reading (module-faces.md, A face as a panel widget).
pub(super) fn fill_any_face(
    values: &mut PanelValues,
    (controller, hierarchy): (&Controller, &Hierarchy),
    shown: &ShownValues,
    (id, node, index, face): (ModuleId, &Node, usize, &'static loom_core::FaceSpec),
    (reduced, readings): (Option<&FaceRanges>, &crate::faces::FaceReadings),
    (reaches, source): (&Reaches, &mut LiveSource<'_>),
) {
    match face.draws {
        loom_core::FaceDraw::NumberLine { form } => {
            fill_line(values, controller, hierarchy, (id, node, index, face), &form, readings);
            return;
        }
        loom_core::FaceDraw::PhaseRing { form } => {
            fill_ring(values, controller, hierarchy, (id, node, index, face), &form, readings);
            return;
        }
        loom_core::FaceDraw::Chain { .. } => {
            fill_chain(values, controller, hierarchy, (id, node, index, face));
            return;
        }
        loom_core::FaceDraw::Body { .. } => {
            fill_body(values, controller, hierarchy, (id, node, index, face), readings);
            return;
        }
        loom_core::FaceDraw::Bar(_) => {
            fill_bar(values, hierarchy, (id, node, index, face), readings);
            return;
        }
        loom_core::FaceDraw::Waveform(draw) => {
            fill_wave(values, controller, hierarchy, (id, node, index, face), readings);
            let modulated = |live: &[f32]| crate::faces::wave::live_points(draw, &node.params, live);
            let modulation = (controller, reaches, &mut *source);
            dashed_curve(values, hierarchy, (id, node, index), modulation, modulated, false);
            return;
        }
        loom_core::FaceDraw::Contour(draw) => {
            fill_contour(values, controller, hierarchy, (id, node, index, face), readings);
            let modulated = |live: &[f32]| crate::faces::contour::live_points(draw, &node.params, live);
            let modulation = (controller, reaches, &mut *source);
            dashed_curve(values, hierarchy, (id, node, index), modulation, modulated, false);
            return;
        }
        loom_core::FaceDraw::ResponseCurve { .. }
        | loom_core::FaceDraw::Measured { .. }
        | loom_core::FaceDraw::Taps { .. } => {}
    }
    let reading = shown.get(&(id.0, index)).map(|(stored, _, _)| *stored);
    let tempo = readings.tempo.unwrap_or_else(|| tempo_now(controller));
    let face = (id, node, index, face);
    fill_face(
        values,
        controller,
        hierarchy,
        face,
        (reading, tempo, readings.ramped_from),
        reduced,
    );
}
