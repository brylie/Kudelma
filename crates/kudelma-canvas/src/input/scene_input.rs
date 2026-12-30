//! The pointer and the keys on a Scene list (panel-widgets.md, Scene list).
//!
//! The list is one focus stop. Inside it, the keys use a step grid's cell
//! focus, as a crossing grid does: [`ROW`] is the row of the letters, "+", and
//! Store, and [`LINES`] the lines over it. While it is only browsed, the keys
//! are on the letter of the scene that is there.

use super::focus::GridFocus;
use super::overlay::marks;
use super::panel_input::KeyPress;
use super::*;
use crate::scene::WidgetViewKind;
use crate::scene_list::{SCENE_LINES, SceneListValue, ScenePart, SceneTrack, part_at, part_rect, well, words_rect};
use std::borrow::Cow;

/// A hover text: its title, its words, its value, and what it is about.
type HoverContent<'a> = (Cow<'a, str>, &'a crate::scene::HoverText, Option<Cow<'a, str>>, Rect);

/// The lane of the letters, "+", and Store.
const ROW: usize = 0;
/// The lane of the lines.
const LINES: usize = 1;
/// The lane of the icons on the lines.
const CURVES: usize = 2;
/// The lane of the words, which only the hover text knows.
const WORDS: usize = 3;

/// What the hover text of a line with no curve says after the value.
const CHANGES_AT_THE_END: &str = "changes at the end";

/// What the status line says over a letter.
const LETTER_HINT: &str = "Click to go to this scene. Right-click to name, copy, or remove it.";
/// What it says over the button of a scene on a surface.
const BUTTON_HINT: &str = "Click to go to this scene.";
/// What it says over "+".
const ADD_HINT: &str = "Click to add a scene with the values as they are now.";
/// What it says over Pick.
const PICK_HINT: &str = "Click to pick controls on the canvas.";
/// What it says over Pick while it is on.
const PICKING_HINT: &str = "Click to end picking.";
/// What it says over Store.
const STORE_HINT: &str = "Click to store the values in the scene that is there.";
/// What it says over a line.
const LINE_HINT: &str = "Click to show this control's module.";
/// What it says over the icon of a curve.
const CURVE_HINT: &str = "Click to choose how this control moves. Double-click to follow the Scene.";
/// What it says over a line of a list that scrolls.
const LINE_SCROLL_HINT: &str = "Click to show this control's module. Shift and the wheel scrolls.";
/// What it says while the keys are on the row.
const ROW_KEYS_HINT: &str = "Left and Right move, Enter presses. Up goes to the controls.";
/// What it says while the keys are on the button of a scene on a surface.
const BUTTON_KEYS_HINT: &str = "The arrows move, Enter presses.";
/// What it says while the keys are on a line.
const LINE_KEYS_HINT: &str =
    "Up and Down move. Enter shows the module. Right goes to its curve, Left back to the letters.";
/// What it says while the keys are on the icon of a curve.
const CURVE_KEYS_HINT: &str = "Enter chooses the curve. Up and Down move. Left goes back to the line.";

/// What a gesture asks of a Scene list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneAction {
    /// A letter, "+", Store, or a line was pressed.
    Press(ScenePart),
    /// This line is now the first that shows.
    Scroll(usize),
    /// The curve of a control: a choice of [`crate::SceneCurves`], where 0
    /// follows the Scene.
    Curve {
        /// The control's line, from 0.
        line: usize,
        /// The choice.
        choice: usize,
    },
    /// A scene got this name. An empty one gives it its letter again.
    Rename {
        /// The scene, from 0.
        scene: usize,
        /// Its name.
        name: String,
    },
}

/// The part that a cell of the list stands for.
pub(super) fn part_of(value: &SceneListValue, cell: (usize, usize)) -> Option<ScenePart> {
    value.part(cell)
}

/// The cell that stands for `part`.
fn cell_of(value: &SceneListValue, part: ScenePart) -> Option<(usize, usize)> {
    value.cell(part)
}

/// The cell of the icon on `line`.
pub(super) fn curve_cell(line: usize) -> GridFocus {
    GridFocus {
        lane: CURVES,
        step: line,
        grab: false,
    }
}

impl CanvasModel<'_> {
    /// What the status line says while the keys are on `cell`.
    pub(super) fn scene_keys_hint(&self, (module, widget): (u32, usize), cell: GridFocus) -> &'static str {
        match cell.lane {
            LINES => LINE_KEYS_HINT,
            CURVES => CURVE_KEYS_HINT,
            _ if self.scenes_on_surface(module, widget) => BUTTON_KEYS_HINT,
            _ => ROW_KEYS_HINT,
        }
    }

    /// True for the scenes of a Scene on a surface, which have no menu and no
    /// lines (scene.md, On the front panel).
    fn scenes_on_surface(&self, module: u32, widget: usize) -> bool {
        self.scene_list_of(module, widget)
            .is_some_and(|(value, _)| value.still.on_surface)
    }

    /// True for a Scene list.
    pub(super) fn is_scene_list(&self, module: u32, widget: usize) -> bool {
        matches!(self.widget_kind(module, widget), Some(WidgetViewKind::Scenes))
    }

    /// True while the Scene list has the part that `cell` stands for: undo can
    /// take a scene or a line away.
    pub(super) fn has_scene_cell(&self, module: u32, widget: usize, cell: GridFocus) -> bool {
        self.scene_list_of(module, widget)
            .is_some_and(|(value, _)| part_of(value, (cell.lane, cell.step)).is_some())
    }

    /// What the Scene list `widget` of tile `module` shows, and where it is
    /// drawn. `None` for any other widget, and before the app has filled it.
    pub(super) fn scene_list_of(&self, module: u32, widget: usize) -> Option<(&SceneListValue, Rect)> {
        let tile = self.scene.module(module)?;
        if !matches!(tile.panel.widgets.get(widget)?.kind, WidgetViewKind::Scenes) {
            return None;
        }
        let value = self.values?.get(module, widget)?.scenes.as_ref()?;
        Some((value, tile.widget_bounds(widget)?))
    }

    /// The part of the Scene list under `world`.
    pub(super) fn scene_part_at(&self, module: u32, widget: usize, world: Point) -> Option<ScenePart> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        part_at(rect, value, world, self.style)
    }

    /// Where the icon on `line` is drawn, while the line shows.
    pub(super) fn scene_curve_rect(&self, (module, widget): (u32, usize), line: usize) -> Option<Rect> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        part_rect(rect, value, ScenePart::Curve(line), self.style)
    }

    /// Opens the list on the icon of `line`, for a screen reader's Expand. The
    /// control takes the keys, and the line scrolls into view.
    pub(super) fn show_line_curve(&self, state: &mut CanvasInput, at: (u32, usize), line: usize, out: &mut Reaction) {
        if state.focus.control() != Some(at) {
            state.focus.set(at.0, at.1, false);
        }
        self.go_to_scene_part(state, at, ScenePart::Curve(line), out);
        self.open_line_curve(state, at, line);
    }

    /// Sends a press on `part`, unless it is dim.
    fn press_scene_part(&self, (module, widget): (u32, usize), part: ScenePart, out: &mut Reaction) {
        let enabled = self
            .scene_list_of(module, widget)
            .is_some_and(|(value, _)| value.enabled(part));
        if enabled {
            let action = SceneAction::Press(part);
            self.emit(out, CanvasEvent::Scenes { module, widget, action });
        }
    }

    /// A press of the pointer. It selects the tile, moves the keys to the part
    /// under it, and presses that. It acts at once and not on release, because
    /// a scene is played. On an icon it opens the list of the line's curve.
    pub(super) fn press_scene_list(
        &self,
        state: &mut CanvasInput,
        (module, widget): (u32, usize),
        (world, now): (Point, Instant),
        out: &mut Reaction,
    ) {
        self.select_for_edit(module, out);
        state.focus.set(module, widget, false);
        let Some(part) = self.scene_part_at(module, widget, world) else {
            return;
        };
        self.put_scene_keys(state, (module, widget), part);
        if let ScenePart::Curve(line) = part {
            self.open_line_curve(state, (module, widget), line);
            state.last_click = Some((now, module, widget, ControlPart::Main));
        } else {
            self.press_scene_part((module, widget), part, out);
        }
        out.redraw();
    }

    /// Puts the keys on `part`. The row's place is kept, so the keys come back
    /// to it from the lines.
    fn put_scene_keys(&self, state: &mut CanvasInput, (module, widget): (u32, usize), part: ScenePart) {
        let cell = self
            .scene_list_of(module, widget)
            .and_then(|(value, _)| cell_of(value, part));
        let Some((lane, step)) = cell else {
            return;
        };
        state.focus.set_grid_cell(Some(GridFocus {
            lane,
            step,
            grab: false,
        }));
        if lane == ROW {
            state.scene_row = Some((module, widget, step));
        }
    }

    /// A key on the focused Scene list. True when the list took it.
    pub(super) fn scene_list_keys(&self, state: &mut CanvasInput, press: KeyPress<'_>, out: &mut Reaction) -> bool {
        let KeyPress {
            key, modifiers, repeat, ..
        } = press;
        let Some(at) = state.focus.control() else {
            return false;
        };
        let Some((value, _)) = self.scene_list_of(at.0, at.1) else {
            return false;
        };
        let on_icon = (state.focus.grid_cell()).and_then(|cell| match part_of(value, (cell.lane, cell.step)) {
            Some(ScenePart::Curve(line)) => Some(line),
            _ => None,
        });
        let open =
            matches!(key, Key::Enter | Key::Space) && !modifiers.alt || matches!(key, Key::Down) && modifiers.alt;
        if let Some(line) = on_icon.filter(|_| open && !modifiers.shortcut()) {
            if !repeat {
                self.open_line_curve(state, at, line);
            }
            return true;
        }
        if modifiers.alt || modifiers.shortcut() {
            return false;
        }
        let there = ScenePart::Letter(value.still.there);
        let focused = state.focus.grid_cell().map(|cell| (cell.lane, cell.step));
        let part = focused.and_then(|cell| part_of(value, cell)).unwrap_or(there);
        let row = value.row();
        // Where the keys were in the row before they went to the lines.
        let left = state
            .scene_row
            .filter(|&(module, widget, _)| (module, widget) == at)
            .and_then(|(.., step)| row.get(step).copied())
            .unwrap_or(there);
        let place = row.iter().position(|&one| one == part);
        let lines = value.still.lines.len();
        let next = match *key {
            Key::Tab => {
                state.focus.set_grid_cell(None);
                return false;
            }
            Key::Escape if focused.is_some() => {
                if !repeat {
                    state.focus.set_grid_cell(None);
                }
                return true;
            }
            Key::Enter | Key::Space => {
                if !repeat {
                    self.press_scene_part(at, part, out);
                }
                return true;
            }
            // Right on a line goes to its icon, and Left on the icon back.
            Key::Right if matches!(part, ScenePart::Line(_) | ScenePart::Curve(_)) => match part {
                ScenePart::Line(line) if value.curve(line).is_some() => ScenePart::Curve(line),
                stays => stays,
            },
            Key::Left if let ScenePart::Curve(line) = part => ScenePart::Line(line),
            // The arrows and the ends stop there: they do not wrap.
            Key::Left => place.map_or(left, |place| row[place.saturating_sub(1)]),
            Key::Right => place.map_or(left, |place| row[(place + 1).min(row.len() - 1)]),
            Key::Home if place.is_some() => row[0],
            Key::End if place.is_some() => row[row.len() - 1],
            Key::Up | Key::Down | Key::Home | Key::End | Key::PageUp | Key::PageDown
                if let ScenePart::Curve(line) = part =>
            {
                // The icons only: a line with none is passed over.
                let mut icons = (0..lines).filter(|&line| value.curve(line).is_some());
                let next = match key {
                    Key::Up => icons.rfind(|&icon| icon < line),
                    Key::Down => icons.find(|&icon| icon > line),
                    Key::Home => icons.next(),
                    Key::PageUp => icons.find(|&icon| icon + SCENE_LINES >= line),
                    Key::PageDown => icons.rfind(|&icon| icon <= line + SCENE_LINES),
                    _ => icons.next_back(),
                };
                match (next, key) {
                    (Some(icon), _) => ScenePart::Curve(icon),
                    (None, Key::Down) => left,
                    (None, _) => part,
                }
            }
            Key::Up | Key::Down | Key::Home | Key::End | Key::PageUp | Key::PageDown => {
                if let ScenePart::Letter(scene) = part
                    && let Some(next) = value.across(scene, matches!(key, Key::Down))
                    && matches!(key, Key::Up | Key::Down)
                {
                    self.go_to_scene_part(state, at, ScenePart::Letter(next), out);
                    return true;
                }
                let ScenePart::Line(line) = part else {
                    // From the row, only Up goes anywhere: to the lowest line
                    // that shows.
                    if matches!(key, Key::Up)
                        && let Some(line) = value.shown().next_back()
                    {
                        self.go_to_scene_part(state, at, ScenePart::Line(line), out);
                    }
                    return true;
                };
                match key {
                    Key::Down if line + 1 >= lines => left,
                    Key::Down => ScenePart::Line(line + 1),
                    Key::Up => ScenePart::Line(line.saturating_sub(1)),
                    Key::Home => ScenePart::Line(0),
                    Key::PageUp => ScenePart::Line(line.saturating_sub(SCENE_LINES)),
                    Key::PageDown => ScenePart::Line((line + SCENE_LINES).min(lines - 1)),
                    _ => ScenePart::Line(lines - 1),
                }
            }
            // Never the tile: a key inside the list must not delete it.
            Key::Delete | Key::Backspace => return focused.is_some(),
            _ => return false,
        };
        self.go_to_scene_part(state, at, next, out);
        true
    }

    /// Moves the keys to `part`, and scrolls the lines so that it shows.
    fn go_to_scene_part(&self, state: &mut CanvasInput, at: (u32, usize), part: ScenePart, out: &mut Reaction) {
        self.put_scene_keys(state, at, part);
        let (ScenePart::Line(line) | ScenePart::Curve(line), Some((value, _))) = (part, self.scene_list_of(at.0, at.1))
        else {
            return;
        };
        let shown = value.shown();
        if line < shown.start {
            self.scroll_scene_lines(at, line, out);
        } else if line >= shown.end {
            self.scroll_scene_lines(at, line + 1 - SCENE_LINES, out);
        }
    }

    /// Asks for `first` as the first line that shows.
    fn scroll_scene_lines(&self, (module, widget): (u32, usize), first: usize, out: &mut Reaction) {
        let action = SceneAction::Scroll(first);
        self.emit(out, CanvasEvent::Scenes { module, widget, action });
    }

    /// Shift and the wheel over the lines scrolls them by `along` lines, as in
    /// a step grid. True when the list took it.
    pub(super) fn wheel_scene_list(
        &self,
        state: &mut CanvasInput,
        (module, widget): (u32, usize),
        delta: ScrollDelta,
        out: &mut Reaction,
    ) -> bool {
        let Some((value, _)) = self.scene_list_of(module, widget) else {
            return false;
        };
        if value.last_first() == 0 {
            return false;
        }
        // Shift turns a wheel's steps sideways on some systems, so either axis
        // counts.
        let height = self.style.canvas.scene_list.line_height * state.camera.zoom;
        let along = match delta {
            ScrollDelta::Lines { x, y } => -(if y != 0.0 { y } else { x }),
            ScrollDelta::Pixels { x, y } => -(if y != 0.0 { y } else { x }) / height.max(1.0),
        };
        state.grid_wheel += along;
        let steps = state.grid_wheel.trunc();
        state.grid_wheel -= steps;
        let first = value.shown().start;
        let next = first.saturating_add_signed(steps as isize).min(value.last_first());
        if next != first {
            // The keys leave a line of this list that scrolls away.
            let shows = next..next + SCENE_LINES;
            let own = state.focus.control() == Some((module, widget));
            let cell = state.focus.grid_cell().filter(|_| own);
            if cell.is_some_and(|cell| cell.lane != ROW && !shows.contains(&cell.step)) {
                state.focus.set_grid_cell(None);
            }
            self.scroll_scene_lines((module, widget), next, out);
        }
        out.take();
        true
    }

    /// The letter under `world`, as a cell, for its menu.
    pub(super) fn scene_menu_cell(&self, module: u32, widget: usize, world: Point) -> Option<(usize, usize)> {
        match self.scene_part_at(module, widget, world)? {
            ScenePart::Letter(scene) if !self.scenes_on_surface(module, widget) => Some((ROW, scene)),
            _ => None,
        }
    }

    /// The letter that the keys are on, as a cell, and where it is drawn, for a
    /// menu that a key asks for.
    pub(super) fn scene_key_menu(
        &self,
        state: &CanvasInput,
        (module, widget): (u32, usize),
    ) -> Option<((usize, usize), Rect)> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        if value.still.on_surface {
            return None;
        }
        let part = state
            .focus
            .grid_cell()
            .map_or(Some(ScenePart::Letter(value.still.there)), |cell| {
                part_of(value, (cell.lane, cell.step))
            })?;
        let ScenePart::Letter(scene) = part else {
            return None;
        };
        Some(((ROW, scene), part_rect(rect, value, part, self.style)?))
    }

    /// The focus ring of the part that the keys are on: a whole line in the
    /// focus colour, outside the dashed green one, so a letter can have both.
    /// `px` is one screen pixel in world units.
    pub(super) fn scene_list_focus(
        &self,
        state: &CanvasInput,
        (module, widget): (u32, usize),
        px: f32,
    ) -> Option<Shape> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        let cell = state.focus.grid_cell();
        let part = cell.map_or(Some(ScenePart::Letter(value.still.there)), |cell| {
            part_of(value, (cell.lane, cell.step))
        })?;
        let (canvas, list) = (&self.style.canvas, &self.style.canvas.scene_list);
        let width = canvas.part_focus_ring_width * px;
        let area = part_rect(rect, value, part, self.style)?;
        // A line has another right under it, so its ring stays inside.
        let ring = match part {
            ScenePart::Line(_) => area,
            // Outside the box of a curve of the line's own.
            ScenePart::Curve(_) => area.expand(width),
            _ => area.expand(list.ring_gap + list.ring + width),
        };
        Some(marks::ring(
            ring,
            canvas.controls.cell_radius,
            width,
            self.style.roles.focus,
        ))
    }

    /// What the status line says over the part under `world`.
    pub(super) fn scene_list_hint(&self, module: u32, widget: usize, world: Point) -> Option<&'static str> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        let part = part_at(rect, value, world, self.style)?;
        value.enabled(part).then(|| match part {
            ScenePart::Letter(_) if value.still.on_surface => BUTTON_HINT,
            ScenePart::Letter(_) => LETTER_HINT,
            ScenePart::Add => ADD_HINT,
            ScenePart::Pick if value.still.picking => PICKING_HINT,
            ScenePart::Pick => PICK_HINT,
            ScenePart::Store => STORE_HINT,
            ScenePart::Curve(_) => CURVE_HINT,
            ScenePart::Line(_) if value.last_first() > 0 => LINE_SCROLL_HINT,
            ScenePart::Line(_) => LINE_HINT,
        })
    }

    /// The part under `world` that has hover text, as a cell: a letter, "+",
    /// Store, a line, or the words.
    pub(super) fn scene_hover_cell(&self, module: u32, widget: usize, world: Point) -> Option<(usize, usize)> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        match part_at(rect, value, world, self.style) {
            Some(part) => cell_of(value, part),
            None => words_rect(rect, self.style).contains(world).then_some((WORDS, 0)),
        }
    }

    /// The hover text of a cell: the whole of what may be cut on the tile.
    pub(super) fn scene_hover(&self, module: u32, widget: usize, cell: (usize, usize)) -> Option<HoverContent<'_>> {
        let (value, rect) = self.scene_list_of(module, widget)?;
        let none = &crate::hover::GRIP_HOVER;
        if cell.0 == WORDS {
            let words = value.words(f32::INFINITY, self.style.type_scale.body);
            return Some((words.into(), none, None, words_rect(rect, self.style)));
        }
        let part = part_of(value, cell)?;
        let place = part_rect(rect, value, part, self.style)?;
        let title: Cow<'_, str> = match part {
            ScenePart::Letter(scene) => value.still.names.get(scene)?.as_str().into(),
            ScenePart::Add => "Add a scene".into(),
            ScenePart::Pick => "Pick controls".into(),
            ScenePart::Store => "Store".into(),
            ScenePart::Line(line) => value.still.lines.get(line)?.name.as_str().into(),
            ScenePart::Curve(line) => {
                let choice = value.curve(line)?;
                let own = if choice == 0 { "" } else { ", its own" };
                format!("Curve: {}{own}", value.still.curves.words(choice)).into()
            }
        };
        let now = match part {
            ScenePart::Line(line) => {
                let text = value.live.get(line).map(|live| live.text.as_str());
                let still = value.still.lines.get(line)?;
                text.map(|text| {
                    if still.curve.is_none() && still.track != SceneTrack::Missing {
                        format!("{text}, {CHANGES_AT_THE_END}").into()
                    } else {
                        text.into()
                    }
                })
            }
            _ => None,
        };
        Some((title, none, now, place))
    }

    /// The name of the scene whose letter `cell` stands for, which its field
    /// opens with. `None` for any other part.
    pub(super) fn scene_name_shown(&self, at: (u32, usize), cell: (usize, usize)) -> Option<String> {
        let (value, _) = self.scene_list_of(at.0, at.1)?;
        match part_of(value, cell)? {
            ScenePart::Letter(scene) => value.still.names.get(scene).cloned(),
            _ => None,
        }
    }

    /// Where the part that `cell` stands for is drawn.
    pub(super) fn scene_cell_rect(&self, at: (u32, usize), cell: (usize, usize)) -> Option<Rect> {
        let (value, rect) = self.scene_list_of(at.0, at.1)?;
        part_rect(rect, value, part_of(value, cell)?, self.style)
    }

    /// True when `world` is over the lines, where the wheel scrolls.
    pub(super) fn over_scene_lines(&self, module: u32, widget: usize, world: Point) -> bool {
        self.scene_list_of(module, widget)
            .is_some_and(|(value, rect)| !value.still.on_surface && well(rect, self.style).contains(world))
    }
}

#[cfg(test)]
mod tests;
