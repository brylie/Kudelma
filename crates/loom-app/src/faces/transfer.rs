//! What a transfer face in its level form draws, from its module's static
//! curve and its `level` and `reduction` display values (module-faces.md,
//! The level form).

use super::FaceReadings;
use loom_canvas::{FaceCurve, FacePicture, FaceValue, HandlePlace, TransferLive, TransferPicture};
use loom_core::{FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node};

/// The points the curve is drawn with: one each dB on the usual 60 dB
/// axis, enough for a soft knee to read as round.
const CURVE_POINTS: usize = 61;

/// A level in dB as a place on an axis from `range[0]` to `range[1]`,
/// from 0 to 1, and past them where the level is.
fn place(db: f32, range: [f32; 2]) -> f32 {
    (db - range[0]) / (range[1] - range[0])
}

/// The curve at `params`: one point each step of the input axis, as
/// places on the face.
pub(crate) fn curve_points(draw: loom_core::TransferDraw, params: &[f32]) -> Vec<[f32; 2]> {
    let range = draw.range_db;
    let last = (CURVE_POINTS - 1) as f32;
    (0..CURVE_POINTS)
        .map(|i| {
            let input = range[0] + (range[1] - range[0]) * i as f32 / last;
            [place(input, range), place((draw.curve)(params, input), range)]
        })
        .collect()
}

/// The curve at the values the module plays, `live`, to draw dashed over
/// the curve at the knobs', `set`; empty where the two are too close to
/// tell apart, under a thousandth of the face (module-faces.md, The level
/// form).
pub(crate) fn live_points(draw: loom_core::TransferDraw, set: &[f32], live: &[f32]) -> Vec<[f32; 2]> {
    let (solid, moved) = (curve_points(draw, set), curve_points(draw, live));
    let same = solid
        .iter()
        .zip(&moved)
        .all(|(p, q)| (p[1] - q[1]).abs() < 1e-3 || (p[1].is_nan() && q[1].is_nan()));
    if same { Vec::new() } else { moved }
}

/// The still picture and its words: the curve across the axis, each
/// handle's place on it, and the name, the mode, and the handles' values.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Transfer(draw) = face.draws else {
        return FaceValue::default();
    };
    let params = &node.params;
    let range = draw.range_db;
    let points = curve_points(draw, params);
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    let mut said = Vec::new();
    let mut handles = Vec::new();
    let mut falling = Vec::new();
    for (index, handle) in face.handles.iter().enumerate() {
        let [input, output] = (draw.places)(params, index);
        let param = d.param_index(handle.along);
        let shown = param.is_some_and(|p| d.is_shown(p, params));
        falling.push(handle.level && param.is_some_and(|p| falls(draw, &d.params[p], params, p, index)));
        handles.push(HandlePlace {
            x: place(input, range),
            y: place(output, range),
            shown,
        });
        if let Some(p) = param.filter(|_| shown) {
            let spec = &d.params[p];
            said.push(format!(
                "{} {}",
                spec.label.to_lowercase(),
                super::value_words(spec, params[p])
            ));
        }
    }
    if let Some(first) = said.first_mut() {
        // The first word of the sentence takes its capital again.
        let mut letters = first.chars();
        if let Some(c) = letters.next() {
            *first = c.to_uppercase().chain(letters).collect();
        }
        parts.push(format!("{}.", said.join(", ")));
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for [x, y] in &points {
        x.to_bits().hash(&mut hasher);
        y.to_bits().hash(&mut hasher);
    }
    for handle in &handles {
        handle.x.to_bits().hash(&mut hasher);
        handle.y.to_bits().hash(&mut hasher);
        handle.shown.hash(&mut hasher);
    }
    falling.hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles,
        curves: vec![FaceCurve {
            name: String::new(),
            output: 0,
            points,
        }],
        picture: FacePicture::Transfer(TransferPicture::default()),
        falls: falling,
        ..FaceValue::default()
    }
}

/// The input whose level a transfer face's dot shows while it is patched.
pub(crate) const SIDECHAIN: &str = "sidechain";

/// The words that say so, after the live words.
pub(crate) const SIDECHAIN_WORDS: &str = "Level from the sidechain.";

/// Whether a level handle goes down as its parameter rises now: its place
/// at a step above the value against its place at the value, the step
/// taken below at the top of the range. Which way the Dynamics' Ratio
/// handle moves depends on the mode and the make-up, so a drag takes it at
/// the press (module-faces.md, The level form).
fn falls(
    draw: loom_core::TransferDraw,
    spec: &loom_core::ParamSpec,
    params: &[f32],
    param: usize,
    handle: usize,
) -> bool {
    let step = (spec.max - spec.min) * 1e-3;
    let value = params[param];
    let (from, to) = if value + step <= spec.max {
        (value, value + step)
    } else {
        (value - step, value)
    };
    let mut moved = params.to_vec();
    moved[param] = from;
    let low = (draw.places)(&moved, handle)[1];
    moved[param] = to;
    let high = (draw.places)(&moved, handle)[1];
    high < low
}

/// Display value `name`, as the face read it, if it read it.
fn read(id: ModuleId, widget: usize, face: &FaceSpec, name: &str, readings: &FaceReadings) -> Option<f32> {
    let index = face.reads.iter().position(|read| *read == name)?;
    let value = readings.reads.get(&(id.0, widget, index)).copied()?;
    value.is_finite().then_some(value)
}

/// What the module does now: the input level and the gain it takes off, in
/// dB, if the face has read them.
pub(crate) fn now(id: ModuleId, widget: usize, face: &FaceSpec, readings: &FaceReadings) -> Option<[f32; 2]> {
    let FaceDraw::Transfer(draw) = face.draws else {
        return None;
    };
    let level = read(id, widget, face, draw.level, readings)?;
    let reduction = read(id, widget, face, draw.reduction, readings).unwrap_or(0.0);
    Some([level, reduction.min(0.0)])
}

/// Where the input lands, for the overlay: the level across, and up, the
/// level plus the gain taken off now plus the make-up. No dot while the
/// input is below the axis, as at rest.
pub(crate) fn live(face: &FaceSpec, node: &Node, now: Option<[f32; 2]>) -> TransferLive {
    let FaceDraw::Transfer(draw) = face.draws else {
        return TransferLive::default();
    };
    let range = draw.range_db;
    let dot = now.filter(|[level, _]| *level >= range[0]).map(|[level, reduction]| {
        let output = level + reduction + (draw.makeup)(&node.params);
        [place(level, range).min(1.0), place(output, range).clamp(0.0, 1.0)]
    });
    TransferLive { dot }
}

/// A whole number of dB with a true minus sign, as the designer asks for
/// spoken and shown levels.
fn signed(db: f32) -> String {
    format!("{db:.0}").replace('-', "\u{2212}")
}

/// The spoken line's live part: "Input −12 dB, reduced by 3 dB." or,
/// with nothing coming in, "No input." (module-faces.md, The level form).
pub(crate) fn live_words(face: &FaceSpec, now: Option<[f32; 2]>) -> String {
    let FaceDraw::Transfer(draw) = face.draws else {
        return String::new();
    };
    match now.filter(|[level, _]| *level >= draw.range_db[0]) {
        None => "No input.".to_string(),
        Some([level, reduction]) if reduction > -0.5 => format!("Input {} dB.", signed(level)),
        Some([level, reduction]) => format!("Input {} dB, reduced by {:.0} dB.", signed(level), -reduction),
    }
}

#[cfg(test)]
mod tests;
