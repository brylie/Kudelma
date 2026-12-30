//! What a press on a button-like part of a tile does when it is let go.

use super::*;

/// What a stationary click on a choice control does.
#[derive(Debug, Clone)]
pub(super) enum ChoiceClick {
    Set(u32, usize, f32),
    Open(u32, usize),
    /// A press on a meter's clip light, which clears it on release.
    ClearClip(u32, usize),
    /// A press on a curve's empty space, at `x` across the curve, which
    /// adds a point there on release (panel-widgets.md, Curve, Pointer).
    CurveAdd(u32, usize, f32),
    /// A press on a curve's expand mark, which opens its larger view on
    /// release (panel-widgets.md, Larger view).
    OpenLarger(u32, usize),
    /// A press on a step grid's "+" cell, which adds a step on release
    /// (panel-widgets.md, Step grid, The + cell).
    AddStep(u32, usize),
    /// A press on a button of a Letters widget, which acts on release
    /// (panel-widgets.md, Letters).
    Letter(u32, usize, crate::LetterPart),
    /// A press on a tile's name in Pick mode, which picks on release, so a
    /// drag still moves the tile (scene.md, Picking on the canvas).
    PickTile(u32),
}

impl CanvasModel<'_> {
    /// Does what `click` does, let go at `screen` and `now`.
    pub(super) fn choice_click(
        &self,
        state: &mut CanvasInput,
        click: ChoiceClick,
        (screen, now): (Option<Point>, Instant),
        out: &mut Reaction,
    ) {
        match click {
            ChoiceClick::Set(module, widget, position) => self.set_control(out, module, widget, position),
            ChoiceClick::Open(module, widget) => self.open_select(state, module, widget),
            ChoiceClick::ClearClip(module, widget) => self.emit(out, CanvasEvent::ClearClip { module, widget }),
            ChoiceClick::CurveAdd(module, widget, x) => {
                self.click_curve_space(state, (module, widget, x), screen, now, out);
            }
            ChoiceClick::OpenLarger(module, widget) => self.emit(out, CanvasEvent::OpenLarger { module, widget }),
            ChoiceClick::AddStep(module, widget) => self.emit(out, CanvasEvent::AddStep { module, widget }),
            ChoiceClick::PickTile(module) => self.emit(out, CanvasEvent::Pick { module, widget: None }),
            ChoiceClick::Letter(module, widget, part) => self.press_letter_part((module, widget), part, out),
        }
    }
}
