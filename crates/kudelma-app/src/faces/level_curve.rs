//! What a level curve draws, from the function its module uses and each
//! voice's level (module-faces.md, The level curve in a port row).

use super::FaceReadings;
use super::contour::VOICE_READS;
use kudelma_canvas::{FaceCurve, FacePicture, FaceValue, LevelCurvePicture, LevelsLive, MAX_LEVELS};
use kudelma_core::{Controller, FaceSpec, LevelCurveDraw, MAX_VOICE_VALUES, ModuleDescriptor, ModuleId, Node};

const _: () = assert!(MAX_LEVELS == MAX_VOICE_VALUES, "a dot for each voice value");

/// The face's hover text: what the picture says, and what its dots are,
/// since they can be read as a part of the line.
pub(crate) const HOVER: &str = "How Level sets the loudness, with one white dot for each note that sounds";

/// The points of the curve: enough for the exponential response to read as
/// round.
const POINTS: usize = 61;

/// The least level that has a dot: under it a voice is silent.
const LEAST: f32 = 0.005;

/// The archetype: the row of the input the level comes in at.
pub(crate) fn archetype(d: &ModuleDescriptor, draw: &LevelCurveDraw) -> kudelma_canvas::Archetype {
    let port = d.inputs.iter().position(|port| port.name == draw.port).unwrap_or(0);
    kudelma_canvas::Archetype::LevelCurve {
        port: u8::try_from(port).unwrap_or(u8::MAX),
    }
}

/// The curve at `params`: the level across, and what the signal is
/// multiplied by up, as shares of the plot.
fn points(draw: &LevelCurveDraw, params: &[f32]) -> Vec<[f32; 2]> {
    (0..POINTS)
        .map(|i| {
            let level = i as f32 / (POINTS - 1) as f32;
            [level, (draw.curve)(params, level) / draw.top]
        })
        .collect()
}

/// The curve at the values the module plays, `live`, to draw dashed over the
/// curve at the knobs', `set`; empty where the two are too close to tell
/// apart, under a thousandth of the plot.
pub(crate) fn live_points(draw: &LevelCurveDraw, set: &[f32], live: &[f32]) -> Vec<[f32; 2]> {
    let (solid, moved) = (points(draw, set), points(draw, live));
    let same = solid.iter().zip(&moved).all(|(p, q)| (p[1] - q[1]).abs() < 1e-3);
    if same { Vec::new() } else { moved }
}

/// The still picture and its words: "Amplifier level curve, Linear response.
/// Gain +0.0 dB."
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, draw: &LevelCurveDraw, node: &Node) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let mut parts = vec![format!("{}.", super::name(d, face, &node.params))];
    if let Some(gain) = d.param_index(draw.gain) {
        let spec = &d.params[gain];
        parts.push(format!(
            "{} {}.",
            spec.label,
            crate::param::words(spec, node.params[gain])
        ));
    }
    let points = points(draw, &node.params);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for [_, y] in &points {
        y.to_bits().hash(&mut hasher);
    }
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
        picture: FacePicture::LevelCurve(LevelCurvePicture {
            unity: 1.0 / draw.top,
            live: Vec::new(),
        }),
        ..FaceValue::default()
    }
}

/// Each voice's level now, or `None` with no cable in the input: a dot
/// would then stand still at the input's normal and say nothing. A voice
/// under the least level has none.
pub(crate) fn live(
    controller: &Controller,
    (id, node, widget, face): (ModuleId, &Node, usize, &FaceSpec),
    draw: &LevelCurveDraw,
    readings: &FaceReadings,
) -> Option<LevelsLive> {
    if !super::is_fed(controller.graph(), id, node.descriptor, draw.port) {
        return None;
    }
    let read = |index: usize| {
        let value = readings.reads.get(&(id.0, widget, index)).copied();
        value.filter(|level| level.is_finite())
    };
    let mut live = LevelsLive::default();
    let sounds = |level: &f32| *level > LEAST;
    let voices = read(VOICE_READS + MAX_VOICE_VALUES).map_or(0, |count| count.max(0.0) as usize);
    if voices == 0 {
        // Before any voice values come, voice 1's own reading.
        let first = face.reads.iter().position(|read| *read == draw.level);
        live.levels[0] = first.and_then(read).filter(sounds);
    }
    for (voice, level) in live.levels.iter_mut().enumerate().take(voices) {
        *level = read(VOICE_READS + voice).filter(sounds);
    }
    Some(live)
}

/// The spoken line's live part, at the values the module plays, `params`:
/// "3 notes, the loudest at −6 dB.", "1 note at −6 dB.", "No level." while
/// every voice is silent, and with no cable "Level reads 1.".
pub(crate) fn live_words(draw: &LevelCurveDraw, params: &[f32], live: Option<&LevelsLive>) -> String {
    let Some(live) = live else {
        return "Level reads 1.".to_string();
    };
    let factors = live.levels.iter().flatten().map(|&level| (draw.curve)(params, level));
    let (count, loudest) = factors.fold((0, 0.0_f32), |(count, most), factor| (count + 1, most.max(factor)));
    if count == 0 {
        return "No level.".to_string();
    }
    let db = if loudest > 0.0 {
        // A whole number of dB, with no "−0".
        let db = (20.0 * loudest.log10()).round() + 0.0;
        crate::param::with_minus_signs(&format!("{db:.0} dB"))
    } else {
        "−∞ dB".to_string()
    };
    if count == 1 {
        format!("1 note at {db}.")
    } else {
        format!("{count} notes, the loudest at {db}.")
    }
}

#[cfg(test)]
mod tests;
