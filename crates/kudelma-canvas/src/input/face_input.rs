//! A face's keys and handles (module-faces.md, A face as a focus stop, A
//! face as a panel widget).
//!
//! A face is one focus stop. With one handle the arrows move it; with several
//! it has an inside, as every composite widget does (panel-widgets.md, rule
//! 4). Every arrow on a handle's axis is an arrow on its knob twin: the
//! twin's `arrow_step`, and the twin's value event, so the handle and the
//! knob cannot step apart (ADR-0055). Home, End, Page Up, and Page Down are
//! not the handle's: they go on to the canvas. S reads the face's whole
//! state into the status line, once per press.

use super::focus::FaceFocus;
use super::panel_input::KeyPress;
use super::told_axis::ToldAxis;
use super::*;
use crate::face::{FaceLayout, FaceValue, FaceView, Grip};

/// Two distances this close are one: their difference is only rounding.
const SAME: f32 = 1e-3;

/// Which way an arrow moves a handle: along its main axis, or across it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    /// Left and Right: the `along` parameter.
    Along,
    /// Up and Down: the `across` parameter, or `along` on a handle with
    /// none, as on a knob.
    Across,
}

/// The pointer for a handle that moves sideways, up and down, or both.
fn axes_cursor(axes: [bool; 2]) -> Cursor {
    match axes {
        [true, false] => Cursor::ResizeHorizontal,
        [false, true] => Cursor::ResizeVertical,
        _ => Cursor::Crosshair,
    }
}

impl CanvasModel<'_> {
    /// The face at widget `widget` of `module`, with its layout and its
    /// values, if the widget is a face and is drawn.
    pub(crate) fn face_parts(&self, module: u32, widget: usize) -> Option<(&FaceView, FaceLayout, &FaceValue)> {
        let tile = self.scene.module(module)?;
        let face = tile.panel.widgets.get(widget)?.face()?;
        let rect = tile.widget_bounds(widget)?;
        let value = self.values?.get(module, widget)?.face.as_ref()?;
        Some((face, FaceLayout::new(rect, face), value))
    }

    /// True when handle `handle` of the face at `widget` has an axis shown:
    /// a handle's axis shows exactly while its knob twin does, on a face
    /// that shows (module-faces.md, Its place on a tile). A handle whose
    /// value says it has nowhere to stand is not shown either, as the Filter
    /// Bank's Spacing with one band.
    pub(crate) fn handle_shown(&self, module: u32, widget: usize, handle: usize) -> bool {
        let Some(tile) = self.scene.module(module) else {
            return false;
        };
        let shown = tile.panel.widgets.get(widget).filter(|view| !view.hidden);
        let Some(face) = shown.and_then(WidgetView::face) else {
            return false;
        };
        let stands = self
            .face_parts(module, widget)
            .and_then(|(_, _, value)| value.handles.get(handle))
            .is_none_or(|place| place.shown);
        let twin = (face.handles.get(handle))
            .is_some_and(|view| view.axes.iter().any(|axis| self.twin_shown(module, axis.twin)));
        stands && twin
    }

    /// Whether widget `twin` on tile `module` shows now: a face handle's
    /// axis moves only while its twin does.
    pub(super) fn twin_shown(&self, module: u32, twin: usize) -> bool {
        self.scene
            .module(module)
            .and_then(|tile| tile.panel.widgets.get(twin))
            .is_some_and(|widget| !widget.hidden)
    }

    /// The axis a handle moves up and down: its second, else its only one.
    fn across(view: &crate::face::HandleView) -> Option<&crate::face::AxisView> {
        view.axes.get(1).or_else(|| view.axes.first())
    }

    /// The face handle whose target holds `world` on tile `module`: the
    /// widget and the handle. Where targets overlap, the nearest handle wins,
    /// and a tie goes to the later one in the face's order, as at the corner
    /// that two parts of a line share (module-faces.md, Handles that overlap).
    pub(super) fn handle_at(&self, module: u32, world: Point) -> Option<(usize, usize)> {
        let tile = self.scene.module(module)?;
        (0..tile.panel.widgets.len()).find_map(|widget| {
            let (_, layout, value) = self.face_parts(module, widget)?;
            if !layout.fits {
                return None;
            }
            let mut best: Option<(usize, f32)> = None;
            for handle in 0..value.handles.len() {
                let grip = Grip::of(&layout, value, handle).filter(|_| self.handle_shown(module, widget, handle));
                let Some(far) = grip.and_then(|grip| grip.distance(world)) else {
                    continue;
                };
                if best.is_none_or(|(_, nearest)| far <= nearest + SAME) {
                    best = Some((handle, far));
                }
            }
            best.map(|(handle, _)| (widget, handle))
        })
    }

    /// The shown handles of the face at `widget`, in order.
    fn shown_handles(&self, module: u32, widget: usize) -> Vec<usize> {
        let count = self
            .scene
            .module(module)
            .and_then(|tile| tile.panel.widgets.get(widget))
            .and_then(WidgetView::face)
            .map_or(0, |face| face.handles.len());
        (0..count).filter(|&h| self.handle_shown(module, widget, h)).collect()
    }

    /// The knob twin an arrow on `axis` of handle `handle` moves, if that
    /// axis is shown, and which piece of it: `Second` for a range's high.
    fn axis_part(&self, module: u32, widget: usize, handle: usize, axis: Axis) -> Option<(usize, ControlPart)> {
        let twin = self.axis_twin(module, widget, handle, axis)?;
        let view = self
            .scene
            .module(module)?
            .panel
            .widgets
            .get(widget)?
            .face()?
            .handles
            .get(handle)?;
        let pick = match axis {
            Axis::Along => view.axes.first(),
            Axis::Across => Self::across(view),
        }?;
        Some((
            twin,
            if pick.second {
                ControlPart::Second
            } else {
                ControlPart::Main
            },
        ))
    }

    /// The knob twin an arrow on `axis` of handle `handle` moves, if that
    /// axis is shown.
    fn axis_twin(&self, module: u32, widget: usize, handle: usize, axis: Axis) -> Option<usize> {
        let tile = self.scene.module(module)?;
        let view = tile.panel.widgets.get(widget)?.face()?.handles.get(handle)?;
        let pick = match axis {
            Axis::Along => view.axes.first(),
            Axis::Across => Self::across(view),
        }?;
        self.twin_shown(module, pick.twin).then_some(pick.twin)
    }

    /// Moves a handle's axis as an arrow on its knob twin does: the twin's
    /// own step, Shift finer, and the twin's value event.
    fn step_handle(
        &self,
        (module, widget): (u32, usize),
        handle: usize,
        key: Key,
        shift: bool,
        now: Instant,
        out: &mut Reaction,
    ) {
        let axis = if matches!(key, Key::Left | Key::Right) {
            Axis::Along
        } else {
            Axis::Across
        };
        let Some((twin, part)) = self.axis_part(module, widget, handle, axis) else {
            return;
        };
        let Some(kind) = self.widget_kind(module, twin) else {
            return;
        };
        let up = matches!(key, Key::Up | Key::Right);
        let (low, high) = (
            self.part_position(module, twin, ControlPart::Main),
            self.part_position(module, twin, ControlPart::Second),
        );
        // An arrow on the twin: a range's piece steps as the range's own
        // arrow moves that piece, stopping at the other.
        let next = if let WidgetViewKind::Range { .. } = kind {
            Some(crate::controls::range_piece_step(part, low, high, up, shift))
        } else {
            arrow_step(kind, ControlPart::Main, low, 0.0, up, shift)
        };
        let Some((next_low, next_high)) = next else {
            return;
        };
        self.arrow_step(now, out);
        let (before, after) = if part == ControlPart::Second {
            (high, next_high)
        } else {
            (low, next_low)
        };
        if after != before {
            self.set_part(out, module, twin, part, after);
        }
    }

    /// A key on a focused face. True if the face used it. Tab leaves the face
    /// from any state and goes on to the panel's Tab; Home, End, and the
    /// Page keys go on to the canvas.
    pub(super) fn face_keys(
        &self,
        state: &mut CanvasInput,
        press: KeyPress<'_>,
        now: Instant,
        out: &mut Reaction,
    ) -> bool {
        let KeyPress {
            key,
            modifiers,
            text,
            repeat,
        } = press;
        let Some((module, widget)) = state.focus.control() else {
            return false;
        };
        if self.face_parts(module, widget).is_none() || self.touch_is_safe() {
            return false;
        }
        if modifiers.shortcut() || modifiers.alt {
            return false;
        }
        // A key acts on the handle, so a screen reader is back on it.
        if !matches!(key, Key::Modifier)
            && let Some(face) = state.focus.face_handle()
        {
            state.focus.set_face_handle(Some(FaceFocus { spoken: None, ..face }));
        }
        // S reads the face's whole state, once per press: key repeat posts
        // nothing (module-faces.md, Reading a face's whole state).
        if text.is_some_and(|t| t.eq_ignore_ascii_case("s")) {
            if !repeat {
                self.emit(out, CanvasEvent::ReadFace { module, widget });
            }
            return true;
        }
        let handles = self.shown_handles(module, widget);
        let inside = state.focus.face_handle();
        match *key {
            Key::Tab => {
                state.focus.set_face_handle(None);
                false
            }
            named @ (Key::Up | Key::Down | Key::Left | Key::Right) => {
                match (handles.as_slice(), inside) {
                    // No handle: the arrows do nothing, and the face keeps
                    // its focus.
                    ([], _) => {}
                    // One handle moves, picked by a press or not: a face
                    // with one handle has no inside. A grabbed one moves.
                    ([only], _) => self.step_handle((module, widget), *only, named, modifiers.shift, now, out),
                    (_, Some(FaceFocus { handle, grab: true, .. })) => {
                        self.step_handle((module, widget), handle, named, modifiers.shift, now, out)
                    }
                    // Inside, the arrows move between handles and stop at
                    // the ends.
                    (
                        _,
                        Some(FaceFocus {
                            handle, grab: false, ..
                        }),
                    ) => {
                        let at = handles.iter().position(|&h| h == handle).unwrap_or(0);
                        let next = if matches!(named, Key::Right | Key::Down) {
                            (at + 1).min(handles.len() - 1)
                        } else {
                            at.saturating_sub(1)
                        };
                        state.focus.set_face_handle(Some(FaceFocus::on(handles[next])));
                    }
                    // Several handles, outside: nothing moves until Enter.
                    (_, None) => {}
                }
                true
            }
            Key::Enter | Key::Space if handles.len() > 1 => {
                if !repeat {
                    match inside {
                        None if *key == Key::Enter => state.focus.set_face_handle(Some(FaceFocus::on(handles[0]))),
                        Some(face) => state.focus.set_face_handle(Some(FaceFocus {
                            grab: !face.grab,
                            ..face
                        })),
                        None => {}
                    }
                }
                true
            }
            // An accidental Space or Enter on a face never reaches Run.
            Key::Enter | Key::Space => true,
            Key::Escape => match inside {
                Some(face) if face.grab => {
                    state.focus.set_face_handle(Some(FaceFocus { grab: false, ..face }));
                    true
                }
                Some(_) if handles.len() > 1 => {
                    state.focus.set_face_handle(None);
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// The controls a face's handle moves, its knob twins: one, or two
    /// where each axis moves its own. An axis that moves the same control
    /// as the other counts once.
    pub(super) fn handle_twins(&self, module: u32, widget: usize, handle: usize) -> Vec<usize> {
        [Axis::Along, Axis::Across]
            .into_iter()
            .filter_map(|axis| self.axis_twin(module, widget, handle, axis))
            .fold(Vec::new(), |mut twins, twin| {
                if !twins.contains(&twin) {
                    twins.push(twin);
                }
                twins
            })
    }

    /// Whether a handle moves only up and down: a level handle, whose one axis
    /// follows the pointer as an across axis does.
    fn is_upright(&self, module: u32, widget: usize, handle: usize) -> bool {
        self.scene
            .module(module)
            .and_then(|tile| tile.panel.widgets.get(widget)?.face()?.handles.get(handle))
            .is_some_and(|view| view.upright)
    }

    /// The twins that a drag of handle `handle` moves now: the one that
    /// follows the pointer sideways, and the one that follows it up and down.
    fn handle_axes(&self, module: u32, widget: usize, handle: usize) -> [Option<(usize, ControlPart)>; 2] {
        let along = self.axis_part(module, widget, handle, Axis::Along);
        if self.is_upright(module, widget, handle) {
            return [None, along];
        }
        let across = self.axis_part(module, widget, handle, Axis::Across);
        [along, across.filter(|twin| Some(*twin) != along)]
    }

    /// The pointer over handle `handle`: the ways a drag moves it now. Over a
    /// reticle it is a hand, as a crosshair would look like a second one.
    pub(super) fn handle_cursor(&self, module: u32, widget: usize, handle: usize) -> Cursor {
        let parts = self.face_parts(module, widget);
        if parts.is_some_and(|(face, ..)| matches!(face.archetype, crate::face::Archetype::StateSpace { .. })) {
            return Cursor::Grab;
        }
        axes_cursor(self.handle_axes(module, widget, handle).map(|axis| axis.is_some()))
    }

    /// A press on a face's handle: the tile is selected, the face takes the
    /// focus with no ring, as a press on the twin does, and a drag moves
    /// the handle's parameters through their twins. A second press soon
    /// after resets them (panel-widgets.md, Face).
    pub(super) fn press_handle(
        &self,
        state: &mut CanvasInput,
        (module, widget, handle): (u32, usize, usize),
        screen: Point,
        now: Instant,
        out: &mut Reaction,
    ) {
        self.select_for_edit(module, out);
        state.focus.set(module, widget, false);
        state.focus.set_face_handle(Some(FaceFocus::on(handle)));
        // In learn mode a touch is safe: nothing on screen changes a value
        // (midi-learn.md). The keys on a handle stop there too. No knob moves,
        // so the focus stays on the handle, where the keys are.
        if self.kept_by_learn((module, widget), out) {
            return;
        }
        let axes = self.handle_axes(module, widget, handle);
        let told = ToldAxis::of(&axes);
        Self::speak_through(state, told.twin(&axes));
        let twins = self.handle_twins(module, widget, handle);
        // A double-click is two presses on the same handle: two handles of
        // one face are two targets.
        let double = state
            .last_handle_click
            .is_some_and(|(at, m, w, h, _)| (m, w, h) == (module, widget, handle) && now - at < DOUBLE_CLICK);
        if double {
            state.last_handle_click = None;
            for twin in twins {
                self.emit(
                    out,
                    CanvasEvent::ResetControl {
                        module,
                        widget: twin,
                        part: ControlPart::Main,
                    },
                );
            }
            return;
        }
        state.last_handle_click = Some((now, module, widget, handle, screen));
        let cursor = match self.handle_cursor(module, widget, handle) {
            Cursor::Grab => Cursor::Grabbing,
            other => other,
        };
        let axes = axes.map(|twin| twin.map(|(twin, part)| (twin, part, self.part_position(module, twin, part))));
        self.begin(
            state,
            Interaction::Handle {
                module,
                widget,
                handle,
                last: screen,
                axes,
                told,
                cursor,
            },
            out,
        );
    }

    /// Moves the face handle held by the pointer, now at `screen`, by how
    /// far the pointer moved since the last move.
    pub(super) fn move_handle(&self, state: &mut CanvasInput, screen: Point, out: &mut Reaction) {
        let fine = state.modifiers.shift;
        let Interaction::Handle {
            module,
            last,
            axes,
            told,
            ..
        } = &mut state.interaction
        else {
            return;
        };
        let moved = screen - *last;
        *last = screen;
        // A drag is no click: a quick next press must not reset the value. A
        // hand that shakes a little on a double-click drags nothing.
        let shaken = |(.., at): &(Instant, u32, usize, usize, Point)| at.distance(screen) <= CLICK_SLOP;
        state.last_handle_click = state.last_handle_click.filter(shaken);
        told.moved(self.drag_handle(*module, axes, moved, fine, out));
        let spoken = told.twin(axes);
        Self::speak_through(state, spoken);
    }

    /// The end of a drag of a handle: a value that changed while the other
    /// was spoken is said now (module-faces.md, What a drag says).
    pub(super) fn end_handle(state: &mut CanvasInput, axes: &super::HandleAxes, mut told: ToldAxis) {
        told.ends();
        Self::speak_through(state, told.twin(axes));
    }

    /// A screen reader hears the picked handle through its knob twin
    /// `spoken`.
    fn speak_through(state: &mut CanvasInput, spoken: Option<usize>) {
        if let Some(face) = state.focus.face_handle() {
            state.focus.set_face_handle(Some(FaceFocus { spoken, ..face }));
        }
    }

    /// A handle dragged by `moved` screen pixels: across moves `along`,
    /// up moves `across`, or a level handle's one axis, each through its
    /// knob twin's throw, Shift 10 times finer (module-faces.md, How a
    /// handle moves). Gives how far each axis that changed was dragged.
    pub(super) fn drag_handle(
        &self,
        module: u32,
        axes: &mut super::HandleAxes,
        moved: Vector,
        fine: bool,
        out: &mut Reaction,
    ) -> [f32; 2] {
        let mut dragged = [0.0; 2];
        for (index, axis) in axes.iter_mut().enumerate() {
            let Some((twin, part, position)) = axis else {
                continue;
            };
            // An axis shows while its knob twin does. A mode that hides the
            // twin during the drag stops that axis writing.
            if !self.twin_shown(module, *twin) {
                continue;
            }
            let delta = if index == 0 { moved.x } else { -moved.y };
            let next = ValueDrag::KNOB.moved(*position, delta, fine);
            if next != *position {
                *position = next;
                dragged[index] = delta.abs();
                self.emit(
                    out,
                    CanvasEvent::SetControl {
                        module,
                        widget: *twin,
                        part: *part,
                        position: next,
                    },
                );
            }
        }
        dragged
    }
}

#[cfg(test)]
mod tests;
