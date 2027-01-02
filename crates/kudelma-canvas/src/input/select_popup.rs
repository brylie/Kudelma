//! The open choice list: its place on screen, and the keys and presses it
//! takes. It comes before every other canvas input, so a key or a press
//! never reaches the control behind the list. Spec:
//! `docs/design/panel-widgets.md`, Select list.

use super::*;
use crate::scene_list::ScenePart;

/// The choice list that is open above the canvas, for the focused control.
/// Its rows are fixed while it is open ([`CanvasModel::list_rows`]), so a
/// value that moves behind it moves no row under the pointer. When something
/// else changes the rows, the list closes ([`CanvasModel::sync_popup`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct SelectPopup {
    /// The line of a Scene list whose curve the list sets, or `None` for a
    /// control's own list (panel-widgets.md, Scene list).
    pub(crate) line: Option<usize>,
    /// The highlighted row, counted from the first one the list can show.
    pub(crate) highlight: usize,
    /// The option the control was at when the list opened, which has a row
    /// even when the list leaves it out otherwise.
    pub(crate) kept: usize,
    /// The app list's generation when the list opened, which a pick in it
    /// carries ([`crate::AppList::generation`]). 0 for a parameter's list.
    pub(crate) generation: u64,
    /// The choices that the control left out when the list opened
    /// ([`crate::WidgetValue::left_out`]).
    pub(crate) left_out: u16,
    /// The first row that shows, for a list longer than it can show.
    pub(crate) scroll: usize,
    /// Wheel movement that has not yet made a whole row.
    pub(super) wheel: f32,
}

/// What an open list shows, whatever it sets.
#[derive(Clone, Copy)]
pub(super) struct Choices<'a> {
    /// The names.
    pub(super) options: &'a [String],
    /// The icon of each, or none.
    pub(super) icons: &'a [kudelma_style::Icon],
    /// The words beside each from the first, or none.
    pub(super) notes: &'a [&'static str],
    /// The one that is chosen.
    pub(super) chosen: usize,
}

impl CanvasModel<'_> {
    /// What the list of the select `widget` on `module` shows, or the list of
    /// the curve of `line` on a Scene list.
    pub(super) fn choices(&self, module: u32, widget: usize, line: Option<usize>) -> Option<Choices<'_>> {
        if let Some(line) = line {
            let (value, _) = self.scene_list_of(module, widget)?;
            let curves = &value.still.curves;
            return Some(Choices {
                options: &curves.names,
                icons: &curves.icons,
                notes: &curves.notes,
                chosen: value.curve(line)?,
            });
        }
        let Some(WidgetViewKind::Select {
            options, icons, words, ..
        }) = self.widget_kind(module, widget)
        else {
            return None;
        };
        Some(Choices {
            options,
            icons,
            notes: words.notes,
            chosen: self.position(module, widget).round().max(0.0) as usize,
        })
    }

    /// Screen rectangle of the open list, kept readable at any canvas zoom.
    pub(crate) fn select_popup_bounds(&self, state: &CanvasInput, bounds: Rect) -> Option<Rect> {
        let popup = state.focus.popup()?;
        self.select_popup_bounds_for(state, bounds, state.focus.control()?, popup)
    }

    /// Screen rectangle for the open list `popup` of the control `widget` on
    /// `module`.
    pub(super) fn select_popup_bounds_for(
        &self,
        state: &CanvasInput,
        bounds: Rect,
        (module, widget): (u32, usize),
        popup: &SelectPopup,
    ) -> Option<Rect> {
        let tile = self.scene.module(module)?;
        let rect = tile.widget_bounds(widget)?;
        let box_rect = match (&tile.panel.widgets.get(widget)?.kind, popup.line) {
            (WidgetViewKind::Select { name, .. }, None) => crate::controls::control_box(rect, *name, self.style),
            // The app scrolls the line into view one step after the list
            // opens, so until then the list is at the whole widget.
            (WidgetViewKind::Scenes, Some(line)) => self.scene_curve_rect((module, widget), line).unwrap_or(rect),
            _ => return None,
        };
        let count = self.list_rows(module, widget, popup.kept).len();
        let anchor = state.camera.to_screen(box_rect.position());
        let width = (box_rect.width * state.camera.zoom)
            .max(SELECT_WIDTH_PX)
            .max(self.noted_width(module, widget, popup.line))
            .min(bounds.width);
        let height = SELECT_ROW_PX * select_rows(bounds.height, count) as f32;
        let x = anchor.x.clamp(0.0, (bounds.width - width).max(0.0));
        let below = anchor.y + box_rect.height * state.camera.zoom + 3.0;
        let y = if below + height <= bounds.height {
            below
        } else {
            anchor.y - height - 3.0
        };
        // The box can be panned off either edge. The list stays in the canvas.
        let y = y.clamp(0.0, (bounds.height - height).max(0.0));
        Some(Rect::new(Point::new(x, y), Size::new(width, height)))
    }

    /// The width the open list needs for its choices and the words beside
    /// them, in screen pixels. 0 for a list without such words.
    fn noted_width(&self, module: u32, widget: usize, line: Option<usize>) -> f32 {
        let Some(shown) = self
            .choices(module, widget, line)
            .filter(|shown| !shown.notes.is_empty())
        else {
            return 0.0;
        };
        let list = &self.style.canvas.select;
        let notes = shown.notes.iter().map(|note| crate::scene::text_width(note, list.text));
        (self.note_start(&shown) + notes.fold(0.0, f32::max) + list.note_gap).ceil()
    }

    /// Where the words beside a choice start, from the list's left edge.
    pub(super) fn note_start(&self, shown: &Choices<'_>) -> f32 {
        let list = &self.style.canvas.select;
        let names = shown
            .options
            .iter()
            .map(|name| crate::scene::text_width(name, list.text));
        let icon = if shown.icons.is_empty() {
            0.0
        } else {
            crate::tile_text::list_icon_room(self.style)
        };
        list.lead + list.mark_column + icon + names.fold(0.0, f32::max) + list.note_gap
    }

    /// Opens a select list at its current value.
    pub(super) fn open_select(&self, state: &mut CanvasInput, module: u32, widget: usize) {
        if self.values.is_some_and(|values| values.is_driven(module, widget)) {
            return;
        }
        let list = self.app_list(module, widget);
        let kept = self.position(module, widget).round().max(0.0) as usize;
        let rows = self.list_rows(module, widget, kept);
        self.open_at(
            state,
            (module, widget),
            None,
            (kept, rows),
            list.map_or(0, |list| list.generation),
        );
    }

    /// Opens the list of the curve of `line` on a Scene list.
    pub(super) fn open_line_curve(&self, state: &mut CanvasInput, (module, widget): (u32, usize), line: usize) {
        if let Some(shown) = self.choices(module, widget, Some(line)) {
            let rows = self.list_rows(module, widget, shown.chosen);
            self.open_at(state, (module, widget), Some(line), (shown.chosen, rows), 0);
        }
    }

    /// Opens a list with these `rows`, at the option `kept`.
    fn open_at(
        &self,
        state: &mut CanvasInput,
        (module, widget): (u32, usize),
        line: Option<usize>,
        (kept, rows): (usize, Vec<usize>),
        generation: u64,
    ) {
        let mut popup = SelectPopup {
            line,
            highlight: rows.iter().position(|&option| option == kept).unwrap_or(0),
            kept,
            generation,
            left_out: self.left_out(module, widget),
            scroll: 0,
            wheel: 0.0,
        };
        popup.reveal_highlight(select_rows(state.size.height, rows.len()));
        state.focus.open_popup(module, widget, popup);
    }

    /// The choices that a control leaves out now, one bit for each.
    fn left_out(&self, module: u32, widget: usize) -> u16 {
        (self.values.and_then(|values| values.get(module, widget))).map_or(0, |value| value.left_out)
    }

    /// Closes an open app list whose generation moved since it opened, as
    /// when a chord list's cell moves or the scale changes, and any list whose
    /// control leaves out other choices now, as when a Scene's bar gets another
    /// end. Its rows are no longer the ones the player opened, and a pick in
    /// them would be dropped. It closes
    /// silently, and the focus stays on the list, so the next Enter opens
    /// the new rows (panel-widgets.md, App list).
    pub(super) fn sync_popup(&self, state: &mut CanvasInput, out: &mut Reaction) {
        let (Some(popup), Some((module, widget))) = (state.focus.popup().copied(), state.focus.control()) else {
            return;
        };
        let generation = self.app_list(module, widget).map(|list| list.generation);
        if generation.is_none_or(|now| now == popup.generation) && self.left_out(module, widget) == popup.left_out {
            return;
        }
        state.focus.close_popup();
        state.last_click = None;
        out.redraw();
    }

    /// Opens or closes a choice list as something outside the canvas asked
    /// ([`CanvasModel::list_request`]).
    pub(super) fn list_requested(&self, state: &mut CanvasInput, request: ListRequest, out: &mut Reaction) {
        let (module, widget) = request.control;
        if let Some(line) = request.line.filter(|_| request.open) {
            self.show_line_curve(state, request.control, line, out);
        } else if request.open {
            let has_choices = self
                .select_options(module, widget)
                .is_some_and(|names| !names.is_empty());
            // A list that shapes the graph opens as any other, but neither
            // MIDI learn nor Pick mode takes it.
            let refused = self.touch_is_safe() && !self.scene.is_live_control(module, widget);
            if !has_choices || refused {
                return;
            }
            if self.touch_is_safe() && self.learn_takes(module, widget) {
                // Arms or picks the control, or says why not, as Space and a
                // press do (midi-learn.md; scene.md, Picking on the canvas).
                self.emit(out, self.touched(module, widget));
            } else {
                self.open_select(state, module, widget);
            }
        } else if state.focus.control() == Some(request.control) {
            state.focus.close_popup();
            state.last_click = None;
        }
        out.redraw();
    }

    /// Picks row `row` of the open list `popup` of the select `widget` on
    /// `module`: the option that row shows. On an app list the pick carries
    /// the generation the list opened at, so the app can drop it if the list
    /// changed while open.
    fn pick_in_list(&self, out: &mut Reaction, module: u32, widget: usize, popup: &SelectPopup, row: usize) {
        let Some(&choice) = self.list_rows(module, widget, popup.kept).get(row) else {
            return;
        };
        if let Some(line) = popup.line {
            let action = SceneAction::Curve { line, choice };
            self.emit(out, CanvasEvent::Scenes { module, widget, action });
            return;
        }
        match self.app_list(module, widget) {
            Some(_) => out.emit(CanvasEvent::AppListPicked {
                module,
                widget,
                choice,
                generation: popup.generation,
            }),
            None => self.set_control(out, module, widget, choice as f32),
        }
    }

    /// The choices of a select list, by module and widget.
    pub(crate) fn select_options(&self, module: u32, widget: usize) -> Option<&[String]> {
        match self.widget_kind(module, widget)? {
            WidgetViewKind::Select { options, .. } => Some(options),
            _ => None,
        }
    }

    /// The option each row of a select's list shows, while the control is at
    /// option `kept`: every option in order, but for the held ones, which
    /// have a row only while the control is at them (panels.md, Choices
    /// held back). Empty for any other widget.
    pub(crate) fn list_rows(&self, module: u32, widget: usize, kept: usize) -> Vec<usize> {
        match self.widget_kind(module, widget) {
            Some(WidgetViewKind::Select { options, held, .. }) => {
                let out = self.left_out(module, widget);
                let mut rows = crate::controls::listed_options(options.len(), held, kept);
                rows.retain(|&row| row == kept || out.checked_shr(row as u32).unwrap_or(0) & 1 == 0);
                rows
            }
            Some(WidgetViewKind::Scenes) => self
                .scene_list_of(module, widget)
                .map_or_else(Vec::new, |(value, _)| (0..value.still.curves.names.len()).collect()),
            _ => Vec::new(),
        }
    }

    /// A key while the list is open. Returns true if the list took it.
    ///
    /// The keys are the WAI-ARIA select-only combobox pattern's for an open
    /// list (<https://www.w3.org/WAI/ARIA/apg/patterns/combobox/>). Up and
    /// Down move only the highlight, Home and End go to the ends, and Page Up
    /// and Page Down move by ten. Enter, Space, and Alt with Up pick the
    /// highlighted choice and close the list. Tab does too, and goes on, so
    /// the focus moves. Escape closes it with no edit. A typed character
    /// jumps to the next choice that starts with it. Every other key without
    /// Command, Ctrl, or Alt is used up, so `a` or Backspace cannot act
    /// behind the list.
    pub(super) fn select_popup_key(
        &self,
        state: &mut CanvasInput,
        key: &Key,
        modifiers: Modifiers,
        text: Option<&str>,
        repeat: bool,
        out: &mut Reaction,
    ) -> bool {
        let (Some(mut popup), Some((module, widget))) = (state.focus.popup().copied(), state.focus.control()) else {
            return false;
        };
        let Some(Choices { options, .. }) = self.choices(module, widget, popup.line) else {
            return false;
        };
        let listed = self.list_rows(module, widget, popup.kept);
        let rows = select_rows(state.size.height, listed.len());
        let used = match *key {
            Key::Escape => {
                state.focus.close_popup();
                state.last_click = None;
                true
            }
            Key::Tab if !(modifiers.shortcut() || modifiers.control || modifiers.alt) => {
                self.pick_in_list(out, module, widget, &popup, popup.highlight);
                state.focus.close_popup();
                out.redraw();
                // The key goes on, to move the focus.
                false
            }
            Key::Up if modifiers.alt => {
                if !repeat {
                    self.pick_in_list(out, module, widget, &popup, popup.highlight);
                    state.focus.close_popup();
                }
                true
            }
            named @ (Key::Up | Key::Down | Key::Home | Key::End | Key::PageUp | Key::PageDown) => {
                let last = listed.len().saturating_sub(1);
                // The compact keyboard's Home and End: Ctrl with Up or
                // Down, Cmd on a Mac, as in the step grid.
                let command = modifiers.shortcut() && !(modifiers.alt || modifiers.shift);
                popup.highlight = match named {
                    Key::Up if command => 0,
                    Key::Down if command => last,
                    Key::Up => popup.highlight.saturating_sub(1),
                    Key::Down => popup.highlight + 1,
                    Key::Home => 0,
                    Key::End => last,
                    Key::PageUp => popup.highlight.saturating_sub(SELECT_PAGE),
                    _ => popup.highlight + SELECT_PAGE,
                }
                .min(last);
                popup.reveal_highlight(rows);
                if let Some(open) = state.focus.popup_mut() {
                    *open = popup;
                }
                true
            }
            Key::Enter | Key::Space => {
                if !repeat {
                    self.pick_in_list(out, module, widget, &popup, popup.highlight);
                    state.focus.close_popup();
                }
                true
            }
            _ if modifiers.shortcut() || modifiers.control || modifiers.alt => false,
            _ => {
                if let Some(next) = text.and_then(|text| type_ahead(options, &listed, popup.highlight, text)) {
                    popup.highlight = next;
                    popup.reveal_highlight(rows);
                    if let Some(open) = state.focus.popup_mut() {
                        *open = popup;
                    }
                }
                true
            }
        };
        if used {
            out.redraw();
            out.take();
        }
        used
    }

    /// The pointer and window events the open list takes. Returns true if
    /// the list used the event.
    ///
    /// A press outside closes it with no edit. The wheel scrolls it while
    /// the pointer is over it, and closes it elsewhere. A press on a row picks
    /// that row. A second press on the closed box is a double-click, which
    /// resets the control.
    pub(super) fn select_popup_event(
        &self,
        state: &mut CanvasInput,
        event: &Event,
        pointer: Option<Point>,
        bounds: Rect,
        now: Instant,
        out: &mut Reaction,
    ) -> bool {
        let over = pointer.is_some_and(|at| bounds.contains(at));
        let screen = relative(pointer, bounds);
        let (Some(mut popup), Some((module, widget))) = (state.focus.popup().copied(), state.focus.control()) else {
            return false;
        };
        match event {
            Event::Pointer(PointerEvent::Scrolled(delta)) if over && screen.is_some() => {
                let list = self.select_popup_bounds_for(state, bounds, (module, widget), &popup);
                if let (Some(list), Some(at)) = (list, screen)
                    && list.contains(at)
                {
                    // Stays open even when it is too short to scroll.
                    let count = self.list_rows(module, widget, popup.kept).len();
                    popup.scroll_by(*delta, count, select_rows(bounds.height, count));
                    if let Some(open) = state.focus.popup_mut() {
                        *open = popup;
                    }
                    out.redraw();
                    out.take();
                    return true;
                }
                state.focus.close_popup();
                state.last_click = None;
                out.redraw();
                out.take();
                true
            }
            Event::Pointer(PointerEvent::Pressed(_)) if !over => {
                state.last_click = None;
                // The press took the keys from the canvas, as it does with no
                // list open.
                state.focus.clear();
                out.redraw();
                true
            }
            Event::Pointer(PointerEvent::Pressed(button)) => {
                let Some(screen) = screen else {
                    return true;
                };
                state.focus.close_popup();
                let last_click = state.last_click.take();
                let left = *button == PointerButton::Left;
                // A press on a row is always a pick, even right after the
                // click that opened the list.
                if let Some(rect) = self.select_popup_bounds_for(state, bounds, (module, widget), &popup)
                    && rect.contains(screen)
                {
                    if left {
                        let row = ((screen.y - rect.y) / SELECT_ROW_PX).floor() as usize;
                        self.pick_in_list(out, module, widget, &popup, popup.scroll + row);
                    }
                } else if let Some(line) = popup.line {
                    // A second press on the icon follows the Scene again.
                    let twice = last_click.is_some_and(|(at, clicked, clicked_widget, _)| {
                        (clicked, clicked_widget) == (module, widget) && now - at < DOUBLE_CLICK
                    });
                    let world = state.camera.to_world(screen);
                    if left && twice && self.scene_part_at(module, widget, world) == Some(ScenePart::Curve(line)) {
                        let action = SceneAction::Curve { line, choice: 0 };
                        self.emit(out, CanvasEvent::Scenes { module, widget, action });
                    }
                } else if left
                    && self.hit(state, state.camera.to_world(screen)) == (Hit::Widget { module, widget })
                    && last_click.is_some_and(|(at, clicked, clicked_widget, _)| {
                        clicked == module && clicked_widget == widget && now - at < DOUBLE_CLICK
                    })
                {
                    self.emit(
                        out,
                        CanvasEvent::ResetControl {
                            module,
                            widget,
                            part: ControlPart::Main,
                        },
                    );
                }
                out.redraw();
                out.take();
                true
            }
            Event::WindowUnfocused => {
                state.focus.close_popup();
                false
            }
            _ => false,
        }
    }
}

/// How far Page Up and Page Down move the highlight, as in the runtime's
/// select (ui-layer.md, section 6, rule 12).
const SELECT_PAGE: usize = 10;

/// Most rows an open list shows at once.
const SELECT_MAX_ROWS: usize = 12;

/// How many rows of a list with `count` choices show: up to 12, and no more
/// than fit in a canvas `height` pixels tall, so the list stays inside it.
pub(crate) fn select_rows(height: f32, count: usize) -> usize {
    let room = (height / SELECT_ROW_PX).floor().max(1.0) as usize;
    count.min(SELECT_MAX_ROWS).min(room)
}

/// The next row after `highlight` whose choice starts with `text`, ignoring
/// case, wrapping round. It starts after the highlight, so pressing the same letter
/// again walks through the matches.
fn type_ahead(options: &[String], rows: &[usize], highlight: usize, text: &str) -> Option<usize> {
    if text.chars().any(char::is_control) {
        return None;
    }
    let wanted = text.to_lowercase();
    (1..=rows.len())
        .map(|step| (highlight + step) % rows.len())
        .find(|&row| options[rows[row]].to_lowercase().starts_with(&wanted))
}

impl SelectPopup {
    /// Moves the scroll by the least that shows the highlighted row.
    pub(super) fn reveal_highlight(&mut self, rows: usize) {
        if self.highlight < self.scroll {
            self.scroll = self.highlight;
        } else if self.highlight >= self.scroll + rows {
            self.scroll = self.highlight + 1 - rows;
        }
    }

    /// Scrolls for one wheel event. A mouse wheel moves whole rows, one per
    /// line. A trackpad sends small pixel steps, so they add up in `wheel`
    /// until they make a row.
    fn scroll_by(&mut self, delta: ScrollDelta, count: usize, rows: usize) {
        let rows_moved = match delta {
            ScrollDelta::Lines { y, .. } => y,
            ScrollDelta::Pixels { y, .. } => y / SELECT_ROW_PX,
        };
        self.wheel += rows_moved;
        let whole = self.wheel.trunc();
        self.wheel -= whole;
        let last = count.saturating_sub(rows) as isize;
        // Up on the wheel shows earlier rows.
        let wanted = self.scroll as isize - whole as isize;
        self.scroll = wanted.clamp(0, last) as usize;
        if rows > 0 {
            self.highlight = self.highlight.clamp(self.scroll, self.scroll + rows - 1);
        }
        // Movement past an end is lost, so it cannot delay the way back.
        if wanted != self.scroll as isize {
            self.wheel = 0.0;
        }
    }
}

#[cfg(test)]
mod tests;
