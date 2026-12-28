//! The pointer and the keys on a Letters widget (panel-widgets.md, Letters).
//!
//! A button acts at its release. The widget is one Tab stop after the WAI-ARIA
//! APG toolbar pattern, as the Keys widget: Left and Right move a roving
//! button, which the focus keeps as it keeps a Keys widget's key, and Space or
//! Enter presses it.

use super::overlay::marks;
use super::paint::one_line;
use super::panel_input::KeyPress;
use super::*;
use crate::letters::{LetterPart, LettersValue, LettersView, phrase_letter};
use crate::scene::WidgetViewKind;
use kudelma_ui::paint::{Align, TextPainter, Weight};

/// What the button before the letters says.
pub const PREVIOUS_PHRASE: &str = "Previous phrase";
/// What the one after it says.
pub const NEXT_PHRASE: &str = "Next phrase";
/// What "+" says.
pub const ADD_PHRASE: &str = "Add a phrase";

impl CanvasModel<'_> {
    /// The Letters widget at `widget` of tile `module`, and where it is.
    pub(super) fn letters_of(&self, module: u32, widget: usize) -> Option<(LettersView, Rect)> {
        let tile = self.scene.module(module)?;
        let view = tile.panel.widgets.get(widget)?;
        match view.kind {
            WidgetViewKind::Letters(letters) if !view.hidden && !view.inert => {
                Some((letters, tile.widget_bounds(widget)?))
            }
            _ => None,
        }
    }

    /// The button the keyboard is on.
    fn roving_letter(&self, state: &CanvasInput, (module, widget): (u32, usize), view: LettersView) -> LetterPart {
        view.part(usize::from(self.roving_key(state, module, widget)))
    }

    /// Keeps the keyboard on the last letter once the button it was on is gone: "+" at
    /// the last phrase that fits, or a letter. So it does not go back to that button
    /// when the button comes back.
    pub(super) fn settle_letter(&self, state: &mut CanvasInput) {
        let Some(at) = state.focus.control() else {
            return;
        };
        let Some((view, _)) = self.letters_of(at.0, at.1) else {
            return;
        };
        let part = self.roving_letter(state, at, view);
        if view.number(part) != usize::from(self.roving_key(state, at.0, at.1)) {
            Self::rove_to_letter(state, at, view, part);
        }
    }

    /// Puts the keyboard on `part`.
    fn rove_to_letter(state: &mut CanvasInput, at: (u32, usize), view: LettersView, part: LetterPart) {
        let number = view.number(part) as u8;
        state.focus.set_piano_key(number);
        state.keys_last.insert(at, number);
    }

    /// Does what a press of `part` does.
    pub(super) fn press_letter_part(&self, (module, widget): (u32, usize), part: LetterPart, out: &mut Reaction) {
        self.emit(out, CanvasEvent::LetterPressed { module, widget, part });
    }

    /// The letters, dark on the green one, and when the next phrase comes. They show
    /// where the captions do. `canvas` is its state, its bounds, and the part of
    /// them that the tile covers.
    pub(super) fn paint_letters(
        &self,
        (module, widget): (u32, usize),
        letters: Option<&LettersValue>,
        (state, bounds, clip): (&CanvasInput, Rect, Rect),
        painter: &mut dyn TextPainter,
    ) {
        let (Some(letters), Some((view, rect))) = (letters, self.letters_of(module, widget)) else {
            return;
        };
        let zoom = state.camera.zoom;
        // As the captions are, so a zoom does not lay out new text on each frame.
        let size = (self.style.canvas.text.label * zoom * 2.0).round() / 2.0;
        let to_screen = |world: Point| {
            let at = state.camera.to_screen(world);
            Point::new(bounds.x + at.x, bounds.y + at.y)
        };
        let surfaces = &self.style.surfaces;
        for phrase in 0..view.count {
            let place = view.place(rect, LetterPart::Phrase(phrase), self.style);
            let plays = phrase == letters.plays;
            let colour = if plays { surfaces.canvas } else { surfaces.text };
            let letter = phrase_letter(phrase).to_string();
            let (centre, width) = (to_screen(place.center()), place.width * zoom);
            let mut run = one_line(&letter, size, width, Align::Center, centre, colour, clip);
            if letters.next == Some(phrase) {
                run.style.weight = Weight::Bold;
            }
            painter.text(&run);
        }
        let (end, width) = view.words_place(rect, self.style);
        let (end, width) = (to_screen(end), width * zoom);
        painter.text(&one_line(
            &letters.words,
            size,
            width,
            Align::Right,
            end,
            surfaces.text,
            clip,
        ));
    }

    /// Asks for the menu of the phrase whose letter is under the pointer.
    pub(super) fn letter_menu(
        &self,
        (module, widget, number): (u32, usize, u8),
        (screen, area): (Point, Rect),
        out: &mut Reaction,
    ) {
        let menu = CanvasEvent::TileMenu {
            module,
            widget: Some(widget),
            at: Point::new(area.x + screen.x, area.y + screen.y),
            area,
            cell: self.letter_cell((module, widget), number).map(|(cell, _)| cell),
            point: None,
            by_key: false,
        };
        self.emit(out, menu);
    }

    /// A press on a button: the focus goes there, and the release acts. It never
    /// moves the tile.
    pub(super) fn press_letter(
        &self,
        state: &mut CanvasInput,
        (module, widget, number): (u32, usize, u8),
        out: &mut Reaction,
    ) {
        let Some((view, _)) = self.letters_of(module, widget) else {
            return;
        };
        self.select_for_edit(module, out);
        state.focus.set(module, widget, false);
        state.last_click = None;
        let part = view.part(usize::from(number));
        Self::rove_to_letter(state, (module, widget), view, part);
        self.begin(
            state,
            Interaction::Moving {
                ids: Vec::new(),
                start: state.cursor.unwrap_or_default(),
                applied: Vector::ZERO,
                click: Some(ChoiceClick::Letter(module, widget, part)),
            },
            out,
        );
        out.redraw();
    }

    /// A key on focused letters. True if the widget used it.
    pub(super) fn letter_keys(&self, state: &mut CanvasInput, press: KeyPress<'_>, out: &mut Reaction) -> bool {
        let KeyPress {
            key, modifiers, repeat, ..
        } = press;
        let Some((at, view)) = state.focus.control().and_then(|at| {
            let (view, _) = self.letters_of(at.0, at.1)?;
            Some((at, view))
        }) else {
            return false;
        };
        if modifiers.alt || modifiers.shortcut() {
            return false;
        }
        let part = self.roving_letter(state, at, view);
        let to = match *key {
            Key::Left => view.step(part, false),
            Key::Right => view.step(part, true),
            Key::Home => LetterPart::Previous,
            Key::End => view.last(),
            // An arrow on the letters never moves the tile.
            Key::Up | Key::Down => part,
            Key::Space | Key::Enter => {
                Self::rove_to_letter(state, at, view, part);
                if !repeat {
                    self.press_letter_part(at, part, out);
                }
                return true;
            }
            _ => return false,
        };
        Self::rove_to_letter(state, at, view, to);
        // The hover text goes to the focused button, until the pointer moves.
        state.focus_first = true;
        true
    }

    /// The ring round the button the keyboard is on, inside the widget's own;
    /// none at the reduced zoom step. `px` is one pixel there.
    pub(super) fn letter_ring(&self, state: &CanvasInput, at: (u32, usize), px: f32) -> Option<Shape> {
        let (view, rect) = self.letters_of(at.0, at.1)?;
        if self.steps(state).of(at.0) != Detail::Full {
            return None;
        }
        let canvas = &self.style.canvas;
        let width = canvas.part_focus_ring_width * px;
        let part = self.roving_letter(state, at, view);
        Some(marks::ring(
            view.place(rect, part, self.style).expand(width),
            canvas.controls.button_radius + width,
            width,
            canvas.part_focus_ring,
        ))
    }

    /// The phrase the menu is for, as the cell of a menu, and where it is: the
    /// letter of `number`, or `None` for another button.
    pub(super) fn letter_cell(&self, (module, widget): (u32, usize), number: u8) -> Option<((usize, usize), Rect)> {
        let (view, rect) = self.letters_of(module, widget)?;
        match view.part(usize::from(number)) {
            part @ LetterPart::Phrase(phrase) => Some(((0, phrase), view.place(rect, part, self.style))),
            _ => None,
        }
    }

    /// The hover text of the button of `number`.
    pub(super) fn letter_hover(
        &self,
        (module, widget): (u32, usize),
        number: usize,
    ) -> Option<super::hover_text::HoverContent<'_>> {
        let (view, rect) = self.letters_of(module, widget)?;
        let part = view.part(number);
        let value = self.values.and_then(|values| values.get(module, widget));
        let text = match part {
            LetterPart::Previous => PREVIOUS_PHRASE.into(),
            LetterPart::Next => NEXT_PHRASE.into(),
            LetterPart::Phrase(phrase) => value.and_then(|v| v.letters.as_ref())?.says.get(phrase)?.into(),
            LetterPart::Add => ADD_PHRASE.into(),
        };
        // The grip's empty lines serve it too.
        Some((
            text,
            &crate::hover::GRIP_HOVER,
            None,
            view.place(rect, part, self.style),
        ))
    }
}

#[cfg(test)]
mod tests;
