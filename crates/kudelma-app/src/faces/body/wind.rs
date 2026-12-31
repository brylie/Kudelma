//! A wind player's spoken settings and the readings on the picture.

use super::BodyNow;
use kudelma_core::{BodyShape, FaceDraw, FaceSpec, Node, WidgetKind, WindKind};

/// The canvas draws these outlines without depending on the audio engine.
pub(super) fn picture(kind: WindKind) -> kudelma_canvas::WindKind {
    use kudelma_canvas::WindKind as Picture;
    match kind {
        WindKind::Bassoon => Picture::Bassoon,
        WindKind::BassClarinet => Picture::BassClarinet,
        WindKind::Clarinet => Picture::Clarinet,
        WindKind::Duduk => Picture::Duduk,
        WindKind::Flute => Picture::Flute,
        WindKind::Horn => Picture::Horn,
        WindKind::Oboe => Picture::Oboe,
        WindKind::Ocarina => Picture::Ocarina,
        WindKind::PanFlute => Picture::PanFlute,
        WindKind::Piccolo => Picture::Piccolo,
        WindKind::Recorder => Picture::Recorder,
        WindKind::Trombone => Picture::Trombone,
        WindKind::Trumpet => Picture::Trumpet,
        WindKind::Tuba => Picture::Tuba,
        WindKind::SopranoSax => Picture::SopranoSax,
        WindKind::AltoSax => Picture::AltoSax,
        WindKind::TenorSax => Picture::TenorSax,
        WindKind::BaritoneSax => Picture::BaritoneSax,
    }
}

/// Read the player's controls in panel order, including a vent that acts
/// on the next attack. The name gives the technique. The corner reports
/// the breath that is actually in force, even when a cable leads it.
pub(super) fn settings(node: &Node, mode: Option<&'static str>) -> impl Iterator<Item = String> {
    let d = node.descriptor;
    d.panel.widgets.iter().filter_map(move |widget| {
        if !widget.kind.has_range() && !matches!(widget.kind, WidgetKind::TwoWay | WidgetKind::Select) {
            return None;
        }
        let index = d.param_index(widget.params().next()?)?;
        let spec = &d.params[index];
        if spec.options.unplugged.is_some() || Some(spec.name) == mode {
            return None;
        }
        let label = widget.caption.unwrap_or(spec.label);
        let value = crate::faces::value_words(spec, node.params[index]);
        if widget.caption.is_some() && !label.starts_with(spec.label) {
            // The first piston has a playing name on the panel and a
            // mechanical one in the inspector. Give the player both.
            Some(format!("{label}. {} {value}.", spec.label))
        } else {
            Some(format!("{label} {value}."))
        }
    })
}

/// S reads the moving marks once. The fractions describe the travel on
/// the drawing, so a slide set in millimetres still has a position in percent.
pub(crate) fn at_press(face: &FaceSpec, node: &Node, now: BodyNow) -> Option<String> {
    let player = now.wind?;
    let FaceDraw::Body { shape, .. } = face.draws else {
        return None;
    };
    let BodyShape::Wind(draw) = shape(&node.params) else {
        return None;
    };
    let part = match draw.kind {
        WindKind::Bassoon => "Vent open",
        WindKind::BassClarinet | WindKind::Clarinet => "Reed gap",
        WindKind::Duduk | WindKind::Ocarina => "Finger travel",
        WindKind::Flute | WindKind::PanFlute | WindKind::Piccolo => "Jet position",
        WindKind::Horn => "Hand in bell",
        WindKind::Oboe => "Space between blades",
        WindKind::Recorder => "Thumb lift",
        WindKind::Trombone => "Slide extended",
        WindKind::Trumpet => "First piston down",
        WindKind::Tuba => "Lip position from low to high",
        WindKind::SopranoSax => "Jaw lowered",
        WindKind::AltoSax => "Reed cushioned",
        WindKind::TenorSax => "Hum level",
        WindKind::BaritoneSax => "Share of jaw range",
    };
    Some(format!(
        "Air used {:.0}%. Mouth pressure {:.0}%. {part} {:.0}%. Length shown {:.0}%.",
        now.moves? * 100.0,
        now.swing * 100.0,
        player.movement * 100.0,
        player.length * 100.0,
    ))
}
