//! Which of the widgets that share one place shows, as the app works it out.

use super::{Scene, next_generation};

impl Scene {
    /// Shows or hides `widget` on tile `module`. For widgets that share a place and
    /// follow no parameter: the lengths of phrases (panel-widgets.md, Letters).
    pub fn set_widget_hidden(&mut self, module: u32, widget: usize, hidden: bool) {
        let Some(&at) = self.index.get(&module) else {
            return;
        };
        let Some(view) = self.modules[at].panel.widgets.get_mut(widget) else {
            return;
        };
        if view.hidden != hidden {
            view.hidden = hidden;
            self.generation = next_generation();
        }
    }
}
