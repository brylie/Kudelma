//! What a transfer face draws, from its module's static curve and its
//! display values: `level` and `reduction` in the level form, and the
//! signal's reach in the signal form (module-faces.md, The level form, The
//! signal form).

use super::FaceReadings;
use crate::chord_words::capitalised;
use kudelma_canvas::{FaceCurve, FacePicture, FaceValue, TransferLive, TransferPicture};
use kudelma_core::{FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node, TransferForm};

/// The points the curve is drawn with: one each dB on the usual 60 dB
/// axis, enough for a soft knee to read as round.
const CURVE_POINTS: usize = 61;

/// The points a signal's curve is drawn with: enough for the many turns of
/// Fold at a high Drive.
const SIGNAL_POINTS: usize = 181;

/// The least reach the face shows: under it, nothing comes in.
const LEAST_REACH: f32 = 0.005;

/// How many points `draw`'s curve has.
fn points_of(draw: &kudelma_core::TransferDraw) -> usize {
    match draw.form {
        TransferForm::Level(_) => CURVE_POINTS,
        TransferForm::Signal(_) => SIGNAL_POINTS,
    }
}

/// A level in dB as a place on an axis from `range[0]` to `range[1]`,
/// from 0 to 1, and past them where the level is.
fn place(db: f32, range: [f32; 2]) -> f32 {
    (db - range[0]) / (range[1] - range[0])
}

/// Where the cross stands at `params`, from 0 to 1 on the axes: the point
/// the signal rests on, on a signal-form face that has one, else `None`.
pub(crate) fn cross_at(draw: kudelma_core::TransferDraw, params: &[f32]) -> Option<[f32; 2]> {
    let TransferForm::Signal(form) = draw.form else {
        return None;
    };
    form.centre
        .map(|centre| centre(params).map(|value| place(value, draw.range)))
}

/// The curve at `params`: one point each step of the input axis, as
/// places on the face.
pub(crate) fn curve_points(draw: kudelma_core::TransferDraw, params: &[f32]) -> Vec<[f32; 2]> {
    let range = draw.range;
    let count = points_of(&draw);
    let last = (count - 1) as f32;
    (0..count)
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
pub(crate) fn live_points(draw: kudelma_core::TransferDraw, set: &[f32], live: &[f32]) -> Vec<[f32; 2]> {
    let (solid, moved) = (curve_points(draw, set), curve_points(draw, live));
    let same = solid
        .iter()
        .zip(&moved)
        .all(|(p, q)| (p[1] - q[1]).abs() < 1e-3 || (p[1].is_nan() && q[1].is_nan()));
    if same { Vec::new() } else { moved }
}

/// The still picture and its words: the curve across the axis, and the
/// name, the mode, and the values the face says.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Transfer(draw) = face.draws else {
        return FaceValue::default();
    };
    let params = &node.params;
    let range = draw.range;
    let points = curve_points(draw, params);
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    // The words beside the plot, one fact a line: the signal form's own,
    // each value in its knob's words (module-faces.md, rule 8), and the
    // values the level form says.
    // Each line starts with a capital, as it starts a line of its own; in
    // the spoken line only the first word does, mid-sentence.
    let facts: Vec<String> = match draw.form {
        TransferForm::Level(_) => super::settings(d, face, node),
        TransferForm::Signal(form) => {
            let knob = |index: usize| {
                d.spec_at(index, params)
                    .map(|spec| crate::param::format(&spec, params[index]))
                    .unwrap_or_default()
            };
            (form.words)(params, &knob)
                .iter()
                .map(|line| crate::param::with_minus_signs(line))
                .collect()
        }
    };
    let lines: Vec<String> = facts.iter().map(|line| capitalised(line)).collect();
    // The spoken line says the same facts as one sentence: the level
    // form's with only its first word capitalised, as before.
    let spoken = facts.first().map(|first| {
        let rest = facts.iter().skip(1).map(String::as_str);
        std::iter::once(capitalised(first).as_str())
            .chain(rest)
            .collect::<Vec<_>>()
            .join(", ")
    });
    if let Some(sentence) = spoken {
        parts.push(format!("{sentence}."));
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for [x, y] in &points {
        x.to_bits().hash(&mut hasher);
        y.to_bits().hash(&mut hasher);
    }
    let gain = draw.form.level().is_some_and(|form| (form.gain)(params));
    if gain {
        parts.push(GAIN_WORDS.to_string());
    }
    let picture = match draw.form {
        TransferForm::Level(_) => TransferPicture {
            unity: !gain,
            ends: [format!("{} dB", signed(range[0])), format!("{} dB", signed(range[1]))],
            // In Duck the axis across is the sidechain's: a dim last line
            // says so, since the ends stay under the square (module
            // designer, 2026-12-25).
            lines: lines
                .into_iter()
                .chain(gain.then(|| SIDECHAIN_AXIS.to_string()))
                .collect(),
            ..TransferPicture::default()
        },
        TransferForm::Signal(_) => TransferPicture {
            zero: Some(place(0.0, range)),
            cross: cross_at(draw, params),
            lines,
            ..TransferPicture::default()
        },
    };
    gain.hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        curves: vec![FaceCurve {
            hue: None,
            name: String::new(),
            output: 0,
            points,
            columns: Vec::new(),
        }],
        picture: FacePicture::Transfer(picture),
        ..FaceValue::default()
    }
}

/// What the axis across reads on a face that draws the gain: the level
/// the ducker reads, from its sidechain, as the last line beside the plot
/// (module-faces.md, Gain against the key).
const SIDECHAIN_AXIS: &str = "Across: Sidechain";

/// The words that say a face draws the gain, after the values it says.
const GAIN_WORDS: &str = "Gain against the sidechain level.";

/// The width of `face`'s plot at its own size on its module's panel, in
/// world units; 0 where the panel has no such face.
pub(super) fn own_plot_width(d: &ModuleDescriptor, face: &FaceSpec, params: &[f32]) -> f32 {
    let Some(layout) = super::own_layout(d, face, params) else {
        return 0.0;
    };
    layout.plot.width
}

/// The input whose level a transfer face's dot shows while it is patched.
pub(crate) const SIDECHAIN: &str = "sidechain";

/// The words that say so, after the live words.
pub(crate) const SIDECHAIN_WORDS: &str = "Level from the sidechain.";

/// Display value `name`, as the face read it, if it read it.
fn read(id: ModuleId, widget: usize, face: &FaceSpec, name: &str, readings: &FaceReadings) -> Option<f32> {
    let index = face.reads.iter().position(|read| *read == name)?;
    let value = readings.reads.get(&(id.0, widget, index)).copied()?;
    value.is_finite().then_some(value)
}

/// What the module does now, if the face has read it: the input level and
/// the gain it takes off, in dB, or in the signal form, how far the input
/// reaches, and 0.
pub(crate) fn now(id: ModuleId, widget: usize, face: &FaceSpec, readings: &FaceReadings) -> Option<[f32; 2]> {
    let FaceDraw::Transfer(draw) = face.draws else {
        return None;
    };
    let form = match draw.form {
        TransferForm::Level(form) => form,
        TransferForm::Signal(form) => return Some([read(id, widget, face, form.reach, readings)?, 0.0]),
    };
    let level = read(id, widget, face, form.level, readings)?;
    let reduction = read(id, widget, face, form.reduction, readings).unwrap_or(0.0);
    Some([level, reduction.min(0.0)])
}

/// Where the input lands, for the overlay: the level across, and up, the
/// level plus the gain taken off now plus the make-up, or on a face of the
/// gain, the gain taken off now. No dot while the
/// input is below the axis, as at rest.
pub(crate) fn live(face: &FaceSpec, node: &Node, now: Option<[f32; 2]>) -> TransferLive {
    let FaceDraw::Transfer(draw) = face.draws else {
        return TransferLive::default();
    };
    let range = draw.range;
    let form = match draw.form {
        TransferForm::Level(form) => form,
        TransferForm::Signal(_) => {
            let reach = now
                .map(|[reach, _]| reach)
                .filter(|reach| *reach >= LEAST_REACH)
                .map(|reach| [-reach, reach].map(|end| place(end, range).clamp(0.0, 1.0)));
            return TransferLive { dot: None, reach };
        }
    };
    let gain = (form.gain)(&node.params);
    let dot = now.filter(|[level, _]| *level >= range[0]).map(|[level, reduction]| {
        // On a face of the gain, the dot stands at the gain taken off now.
        let output = if gain {
            reduction
        } else {
            level + reduction + (form.makeup)(&node.params)
        };
        [place(level, range).min(1.0), place(output, range).clamp(0.0, 1.0)]
    });
    TransferLive { dot, reach: None }
}

/// A whole number of dB with a true minus sign, as the designer asks for
/// spoken and shown levels.
fn signed(db: f32) -> String {
    format!("{db:.0}").replace('-', "\u{2212}")
}

/// The spoken line's live part: "Input −12 dB, reduced by 3 dB." or, in
/// the signal form, "The input reaches 40%.", and with nothing coming in,
/// "No input." (module-faces.md, The level form, The signal form).
pub(crate) fn live_words(face: &FaceSpec, now: Option<[f32; 2]>) -> String {
    let FaceDraw::Transfer(draw) = face.draws else {
        return String::new();
    };
    if let TransferForm::Signal(_) = draw.form {
        return match now.filter(|[reach, _]| *reach >= LEAST_REACH) {
            None => "No input.".to_string(),
            Some([reach, _]) => format!("The input reaches {:.0}%.", reach * 100.0),
        };
    }
    match now.filter(|[level, _]| *level >= draw.range[0]) {
        None => "No input.".to_string(),
        Some([level, reduction]) if reduction > -0.5 => format!("Input {} dB.", signed(level)),
        Some([level, reduction]) => format!("Input {} dB, reduced by {:.0} dB.", signed(level), -reduction),
    }
}

#[cfg(test)]
mod tests;
