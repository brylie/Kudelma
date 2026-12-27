//! The letters of phrases that take turns, and the lengths that share one place
//! under them (panel-widgets.md, Letters).

use super::PanelView;
use kudelma_canvas::{HoverText, LettersView, WidgetView, WidgetViewKind, phrase_letter};
use kudelma_core::{ModuleDescriptor, Node, Widget, WidgetKind};

/// The letters of the phrases that a module with `values` has.
pub(super) fn view(d: &ModuleDescriptor, values: &[f32]) -> WidgetViewKind {
    WidgetViewKind::Letters(LettersView {
        count: d.phrase_count(values),
        most: d.phrases().map_or(0, |(draw, ..)| draw.phrases.len()),
    })
}

/// True if `w` is the control for the length of one phrase.
fn is_length(d: &ModuleDescriptor, w: &Widget) -> bool {
    w.is_control() && d.phrase_of_length(w.bind()).is_some()
}

/// The name of the control `view`, at `widget` of `node`, for a screen reader: its
/// caption, or whose length it is.
pub(crate) fn full_name(node: Option<&Node>, widget: usize, view: &WidgetView) -> String {
    let d = node.map(|node| node.descriptor);
    let length = d.is_some_and(|d| d.panel.widgets.get(widget).is_some_and(|w| is_length(d, w)));
    if length {
        view.hover.title.clone()
    } else {
        view.label.clone()
    }
}

/// The hover text of `w`. The caption of a length is short, so the hover text and a
/// screen reader say whose length it is.
pub(super) fn hover(d: &ModuleDescriptor, w: &Widget, hover: HoverText) -> HoverText {
    match d.phrase_of_length(w.bind()).filter(|_| w.is_control()) {
        Some(phrase) => hover.titled(&format!("Length of phrase {}", phrase_letter(phrase))),
        None => hover,
    }
}

/// Puts the lengths in one place. Which of them shows follows no parameter, so the
/// hidden ones move with the shown one when their row closes up.
pub(super) fn line_up(d: &ModuleDescriptor, panel: &mut PanelView) {
    let widgets = d.panel.widgets.iter().enumerate();
    let lengths: Vec<usize> = widgets.filter(|(_, w)| is_length(d, w)).map(|(at, _)| at).collect();
    let shown = lengths.iter().map(|&at| &panel.widgets[at]).find(|w| !w.hidden);
    if let Some((x, y)) = shown.map(|w| (w.x, w.y)) {
        for at in lengths {
            (panel.widgets[at].x, panel.widgets[at].y) = (x, y);
        }
    }
}

/// What the scene follows of the letters `w` of module `id`: how many there are.
pub(super) fn key(id: u32, node: &Node, w: &Widget) -> Option<(u32, usize, i64)> {
    let count = node
        .descriptor
        .param_index(w.bind())
        .filter(|_| w.kind == WidgetKind::Letters)?;
    Some((id, count, node.params[count].round() as i64))
}
