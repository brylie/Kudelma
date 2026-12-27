//! What the mid and side meter in a port row reads and says
//! (module-faces.md, The mid and side meter).

use kudelma_canvas::WidgetViewKind;
use kudelma_core::{ModuleDescriptor, ModuleId, OutputRef, ProbeTarget, Widget};

/// What it measures: the title of its hover text, and its name to a screen
/// reader.
pub(super) const NAME: &str = "Mid and side levels";

/// The view of the meter, with the port whose row it shares.
pub(super) fn view(d: &ModuleDescriptor, w: &Widget) -> WidgetViewKind {
    let (output, port) = super::row_beside(d, w);
    WidgetViewKind::PartsMeter { output, port }
}

/// What a meter of module `module` reads: its two outputs as one reading, or
/// the parts of its one stereo output, with no `side` output named.
pub(crate) fn target(d: &ModuleDescriptor, module: ModuleId, w: &Widget, side: Option<&str>) -> Option<ProbeTarget> {
    let mid = d.output_index(w.bind())?;
    Some(match side {
        Some(side) => ProbeTarget::Both(module, [mid, d.output_index(side)?]),
        None => ProbeTarget::MidSide(OutputRef { module, port: mid }),
    })
}

/// What it says, from the places of its two bars, 0 to 1 each.
pub(super) fn words(mid: f32, side: f32) -> String {
    let level = |place: f32| {
        if place > 0.0 {
            crate::param::with_minus_signs(&format!("{:.1} dB", crate::live::position_db(place)))
        } else {
            "silent".to_string()
        }
    };
    if mid <= 0.0 && side <= 0.0 {
        return "Silent.".to_string();
    }
    let mono = if side <= 0.0 { " Mono: no Side." } else { "" };
    format!("Mid {}, Side {}.{mono}", level(mid), level(side))
}

#[cfg(test)]
mod tests;
