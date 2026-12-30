//! What the app hears of the keyboard focus: the focus before an event is
//! compared with the focus after it, and each change is sent once, whatever
//! moved it.

use super::focus::{CurveFocus, GridFocus};
use super::typed_field::TypedField;
use super::*;

/// The keyboard focus, and what is picked inside the focused control, before
/// an event.
pub(super) struct FocusBefore {
    /// The focused control: module ID and widget index.
    control: Option<(u32, usize)>,
    /// The handle picked inside a face.
    handle: Option<FocusedHandle>,
    /// The cell inside a step grid.
    cell: Option<GridFocus>,
    /// The roving key of a Keys widget.
    key: Option<u8>,
    /// The part selected inside a curve.
    curve: Option<CurveFocus>,
    /// The value a drag of a range or an XY pad speaks through.
    part: Option<ControlPart>,
    /// True on a step grid's "+" cell.
    add_step: bool,
    /// The open value field, where the app is told of it.
    typed: Option<TypedField>,
}

impl CanvasInput {
    /// The focus as it is now, to compare with after an event.
    pub(super) fn focus_before(&self, model: &CanvasModel<'_>) -> FocusBefore {
        FocusBefore {
            control: self.focus.control(),
            handle: self.focus.face_handle().map(FocusedHandle::from),
            cell: self.focus.grid_cell(),
            key: self.focus.piano_key(),
            curve: self.focus.curve_part(),
            part: self.focus.dragged_part(),
            add_step: self.focus.on_add_step(),
            typed: model.report_typed.then(|| self.focus.typed().cloned()).flatten(),
        }
    }

    /// Tells the app what changed of the focus since `before`.
    pub(super) fn report_focus(&mut self, model: &CanvasModel<'_>, before: &FocusBefore, out: &mut Reaction) {
        let after = self.focus.control();
        let handle_after = self.focus.face_handle().map(FocusedHandle::from);
        let cell_after = self.focus.grid_cell();
        let key_after = self.focus.piano_key();
        let curve_after = self.focus.curve_part();
        // The keys on a cell make it the grid's current cell, however they
        // got there: a key, or a screen reader's Focus.
        if let (Some((module, widget)), Some(cell)) = (after, cell_after)
            && (after != before.control
                || cell_after.map(|c| (c.lane, c.step)) != before.cell.map(|c| (c.lane, c.step)))
        {
            self.grid_moved = Some((module, widget, cell.lane, cell.step));
        }
        if let Some((module, widget, lane, step)) = self.grid_moved.take()
            && model.current_cell(module, widget) != Some((lane, step))
        {
            out.emit(CanvasEvent::GridCurrent {
                module,
                widget,
                lane,
                step,
            });
        }
        let shows = self
            .focus
            .control()
            .map_or(crate::GridAttribute::Value, |(module, widget)| {
                model.grid_shows(module, widget)
            });
        let crossing =
            (self.focus.control()).is_some_and(|(module, widget)| model.crossings_of(module, widget).is_some());
        let cell = cell_after.map(|cell| FocusedCell {
            lane: cell.lane,
            step: cell.step,
            grab: cell.grab,
            shows,
            crossing,
        });
        if after != before.control {
            out.emit(CanvasEvent::FocusChanged(after));
            if handle_after.is_some() {
                out.emit(CanvasEvent::HandleFocused(handle_after));
            }
            if cell.is_some() {
                out.emit(CanvasEvent::CellFocused(cell));
            }
            if key_after.is_some() {
                out.emit(CanvasEvent::KeyFocused(key_after));
            }
            if curve_after.is_some() {
                out.emit(CanvasEvent::CurveFocused(curve_after.map(FocusedCurve::from)));
            }
        } else if key_after != before.key {
            out.emit(CanvasEvent::KeyFocused(key_after));
        } else if curve_after != before.curve {
            out.emit(CanvasEvent::CurveFocused(curve_after.map(FocusedCurve::from)));
        } else if handle_after != before.handle {
            out.emit(CanvasEvent::HandleFocused(handle_after));
        } else if cell_after != before.cell {
            out.emit(CanvasEvent::CellFocused(cell));
        } else if model.report_typed && before.typed.as_ref() != self.focus.typed() {
            out.emit(CanvasEvent::TypedFieldChanged);
        }
        let part_after = self.focus.dragged_part();
        if part_after != before.part || (after != before.control && part_after.is_some()) {
            out.emit(CanvasEvent::PartHeard(part_after));
        }
        if self.focus.on_add_step() != before.add_step {
            out.emit(CanvasEvent::AddStepFocused(!before.add_step));
        }
    }
}
