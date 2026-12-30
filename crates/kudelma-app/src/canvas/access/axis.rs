//! The slider of one axis of a face's handle, for a screen reader
//! (module-faces.md, Its accessibility nodes).

use super::slider;
use crate::a11y::tree::{Detail, WidgetIds};
use crate::snapshot::{Tile, Widget};
use kudelma_ui::access::Access;

/// The slider of axis `n` of the face `widget`, counted across its
/// handles: named "Cutoff handle", with its knob twin's value, range, and
/// step, so what it says and what an arrow does cannot differ. `None` for
/// an axis the face has not, whose twin a mode hides,
/// or whose handle has nowhere to stand.
pub(super) fn access(tile: &Tile, ids: &WidgetIds, (widget, detail): (&Widget, &Detail), n: usize) -> Option<Access> {
    let axis = crate::a11y::tree::face_axes(&detail.kind).get(n).copied()?;
    let handle = crate::a11y::tree::face_handle_of_axis(&detail.kind, n)?;
    if widget.handles.get(handle).is_some_and(|target| target.width <= 0.0) {
        return None;
    }
    let twin = tile.widgets.get(axis.twin).filter(|twin| !twin.hidden)?;
    let twin_detail = ids.detail(tile.id, axis.twin);
    let kind = twin_detail.map_or(&detail.kind, |d| &d.kind);
    let spec = twin_detail.and_then(|d| d.main.as_ref());
    let name = format!("{} handle", axis.label);
    let access = slider(name, kind, spec, twin.position);
    // Its words are the face's readout with its label, as
    // its hover text's are, so a held time says where it
    // is held; a label two readouts share names neither,
    // and its twin's own text it is (module-faces.md, The
    // taps face, The handles).
    let mut named = widget.readouts.iter().filter(|(label, _)| *label == axis.label);
    let words = match (named.next(), named.next()) {
        (Some((_, words)), None) => words.as_str(),
        _ => twin.text.as_str(),
    };
    Some(if words.is_empty() {
        access
    } else {
        access.description(words)
    })
}
