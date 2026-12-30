//! The split face in the app (module-faces.md, The split face): an example
//! tone on a linear frequency axis, and the difference and the sum it makes
//! with the module's own sine, from the module's own levels.

use kudelma_canvas::{FacePicture, FaceValue, SplitPicture};
use kudelma_core::{FaceDraw, FaceSpec, Graph, ModuleDescriptor, ModuleId, Node, SplitDraw};

/// Below this many Hz the ear hears the own sine as tremolo, a level that
/// moves, and not as two new tones.
const TREMOLO_HZ: f32 = 20.0;

/// The words under the axis while a cable plays in the modulator's place, so
/// a player sees why the side stems are dashed and Frequency moves nothing.
const CABLE_SPACING: &str = "Modulator sets the spacing";

/// The sentence for a cable in the modulator's place.
const CABLED: &str = "Modulator from a cable.";

/// The sentence for a difference that passed 0 Hz.
const FOLDED: &str = "The difference is folded back past 0 Hz.";

/// Where the axis ends, in Hz, for `node`'s face: twice the tone, so that
/// the tone stands in the middle, or the sum where that is higher. It starts
/// at 0 Hz, so every distance on it is true, and it follows the knob, never
/// a modulated value, so modulation does not pump it.
pub(crate) fn axis_end(node: &Node, draw: SplitDraw) -> f32 {
    (draw.tone + frequency(node.descriptor, draw, &node.params)).max(2.0 * draw.tone)
}

/// How far the difference and the sum stand from the tone, in Hz.
fn frequency(d: &ModuleDescriptor, draw: SplitDraw, params: &[f32]) -> f32 {
    d.param_index(draw.spacing).map_or(0.0, |i| params[i])
}

/// The sum at the values the module plays, `live`, to draw dashed: its
/// stem's foot and its top, in Hz and by level. Empty where it stands with
/// the sum at the knobs' values, `set`.
pub(crate) fn live_points(d: &ModuleDescriptor, draw: SplitDraw, set: &[f32], live: &[f32]) -> Vec<[f32; 2]> {
    let sum = |params: &[f32]| [draw.tone + frequency(d, draw, params), (draw.levels)(params)[1]];
    let ([from, level], [hz, height]) = (sum(set), sum(live));
    if (hz - from).abs() < from * 1e-3 && (height - level).abs() < 1e-3 {
        return Vec::new();
    }
    vec![[hz, 0.0], [hz, height]]
}

/// True when a cable takes the place of the module's own sine.
pub(crate) fn cabled(graph: &Graph, id: ModuleId, d: &ModuleDescriptor, face: &FaceSpec) -> bool {
    matches!(face.draws, FaceDraw::Split(draw) if super::is_fed(graph, id, d, draw.replaced_by))
}

/// The still picture and its words. `cabled` is true with a cable in the
/// modulator's place: the side stems stay at Frequency's spacing, dashed,
/// and no readout names Frequency.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, cabled: bool) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Split(draw) = face.draws else {
        return FaceValue::default();
    };
    let params = &node.params;
    let spacing = frequency(d, draw, params);
    let [kept, level] = (draw.levels)(params);
    let end = axis_end(node, draw);
    let folded = spacing > draw.tone;
    let tone = draw.tone / end;
    // A side stem never comes closer to the tone's than the least gap.
    let least =
        kudelma_style::DARK.chrome.space.gap / super::transfer::own_plot_width(d, face, params).max(f32::EPSILON);
    let sum = ((draw.tone + spacing) / end).max(tone + least);
    let difference = (draw.tone - spacing).abs() / end;
    let difference = match (difference - tone).abs() < least {
        false => difference,
        true if difference <= tone => tone - least,
        true => tone + least,
    };
    let tremolo = spacing < TREMOLO_HZ && level > 0.0;
    let hz = super::words::hz_words(spacing);

    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    let mut settings = super::settings(d, face, node);
    let mut readouts = super::setting_readouts(d, face, node);
    if cabled {
        // Frequency sets nothing while the cable plays.
        if let Some(at) = face.said_params().position(|param| param == draw.spacing) {
            settings.remove(at);
            readouts[at] = Default::default();
        }
        if let Some(first) = settings.first_mut() {
            *first = super::sentence_case(first);
        }
    }
    parts.push(format!("{}.", settings.join(", ")));
    let under = if cabled {
        parts.push(CABLED.to_string());
        CABLE_SPACING.to_string()
    } else if tremolo {
        parts.push(format!("Tremolo {hz}."));
        format!("Tremolo {hz}")
    } else {
        if folded && level > 0.0 {
            parts.push(FOLDED.to_string());
        }
        String::new()
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for number in [spacing, kept, level, end] {
        number.to_bits().hash(&mut hasher);
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        readouts,
        widest: super::widest_shown(d, face),
        picture: FacePicture::Split(SplitPicture {
            end,
            tone,
            kept,
            sides: [difference, sum],
            level,
            folded,
            unknown: cabled,
            names: [
                format!("In {}", super::words::hz_words(draw.tone)),
                "Difference".to_string(),
                "Sum".to_string(),
            ],
            under,
            live: Vec::new(),
        }),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
