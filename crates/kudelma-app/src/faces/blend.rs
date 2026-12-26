//! The blend face in the app (module-faces.md, The blend face): the two gains
//! of a module that blends two inputs, at every place of its control.

use super::{VOICE_ONE, voices};
use kudelma_canvas::{BlendPicture, FaceCurve, FacePicture, FaceValue, HandlePlace};
use kudelma_core::{BlendDraw, Controller, FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node};

/// Pieces of a curve: enough that equal power's bend is smooth at the largest
/// face's width.
const PIECES: u8 = 48;

/// The spaces between the beads on the second curve.
const BEADS: u8 = 8;

/// How far apart the set control and the one in use are when they show as
/// two, as a share of the control.
const APART: f32 = 1e-3;

/// Input `n`'s gain at even places of the control, `pieces` apart.
fn points(draw: BlendDraw, params: &[f32], n: usize, pieces: u8) -> Vec<[f32; 2]> {
    (0..=pieces)
        .map(|i| f32::from(i) / f32::from(pieces))
        .map(|x| [x, (draw.gains)(params, x)[n]])
        .collect()
}

/// The control's place at `params`, from 0 to 1.
fn place(d: &ModuleDescriptor, draw: BlendDraw, params: &[f32]) -> f32 {
    let value = d.param_index(draw.mix).and_then(|i| params.get(i)).copied();
    value.unwrap_or(0.0).clamp(0.0, 1.0)
}

/// The upright line where the parameters `live` put the control, to draw
/// dashed; empty where it stands on the one at `set`.
pub(crate) fn live_points(d: &ModuleDescriptor, draw: BlendDraw, set: &[f32], live: &[f32]) -> Vec<[f32; 2]> {
    let now = place(d, draw, live);
    if (now - place(d, draw, set)).abs() < APART {
        return Vec::new();
    }
    vec![[now, 0.0], [now, 1.0]]
}

/// "A 70%, B 30%", the two gains at the control's place `x`.
fn shares(d: &ModuleDescriptor, draw: BlendDraw, params: &[f32], x: f32) -> String {
    let gains = (draw.gains)(params, x);
    let one = |n: usize| {
        let name = draw.inputs[n];
        let label = d.inputs.iter().find(|p| p.name == name).map_or(name, |p| p.label);
        format!("{label} {:.0}%", gains[n] * 100.0)
    };
    format!("{}, {}", one(0), one(1))
}

/// The face's whole line: its words, then "Now A 20%, B 80%." and whose voice
/// that is while a modulation moves the control.
pub(super) fn whole_line(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    face: &FaceSpec,
    draw: BlendDraw,
) -> String {
    let d = node.descriptor;
    let mut words = vec![value(d, face, node).line];
    let position = d.param_index(draw.mix).and_then(|i| controller.modulated(id, i));
    // The control's range is 0 to 1, so its position is its value.
    if let Some(now) = position.filter(|now| (now - place(d, draw, &node.params)).abs() >= APART) {
        words.push(format!("Now {}.", shares(d, draw, &node.params, now)));
        if voices(controller, id) > 1 {
            words.push(VOICE_ONE.to_string());
        }
    }
    words.join(" ")
}

/// The still picture and its words: "Mix 0.50, curve Linear. A 50%, B 50%."
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Blend(draw) = face.draws else {
        return FaceValue::default();
    };
    let params = &node.params;
    let mix = place(d, draw, params);
    let mut settings = super::settings(d, face, node);
    if let Some((spec, &law)) = d
        .param_index(draw.law)
        .and_then(|i| Some((&d.params[i], params.get(i)?)))
    {
        settings.push(format!(
            "{} {}",
            spec.label.to_lowercase(),
            super::value_words(spec, law)
        ));
    }
    let parts = vec![
        format!("{}.", super::name(d, face, params)),
        format!("{}.", settings.join(", ")),
        format!("{}.", shares(d, draw, params, mix)),
    ];
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for param in params {
        param.to_bits().hash(&mut hasher);
    }
    let names = draw.inputs.map(|name| {
        let port = d.inputs.iter().find(|p| p.name == name);
        port.map_or(name, |p| p.label).to_string()
    });
    let gains = (draw.gains)(params, mix);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles: vec![HandlePlace {
            x: mix,
            y: 0.0,
            shown: true,
            lifted: None,
        }],
        curves: vec![FaceCurve {
            name: String::new(),
            output: 0,
            points: points(draw, params, 0, PIECES),
            columns: Vec::new(),
        }],
        picture: FacePicture::Blend(BlendPicture {
            second: points(draw, params, 1, PIECES),
            beads: points(draw, params, 1, BEADS),
            crossings: gains.map(|gain| [mix, gain]),
            names,
            live: Vec::new(),
        }),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
