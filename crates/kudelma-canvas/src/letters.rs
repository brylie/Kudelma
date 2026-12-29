//! Where the buttons of a Letters widget lie, what they draw, and what each
//! one says (panel-widgets.md, Letters): previous and next, a letter for each
//! phrase, and "+". What comes next stands at the right.

use crate::controls::{Pointing, raised, slot, wedge_in};
use crate::trace::Segment;
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// How many phrases a Letters widget has buttons for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LettersView {
    /// How many there are, from A on.
    pub count: usize,
    /// How many there can be.
    pub most: usize,
}

/// One button of a Letters widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LetterPart {
    /// Marks the phrase before.
    Previous,
    /// Marks the phrase after.
    Next,
    /// Marks this phrase, from 0, and edits it.
    Phrase(usize),
    /// Adds a phrase.
    Add,
}

/// What a Letters widget shows (panel-widgets.md, Letters).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LettersValue {
    /// The phrase that plays, or played last.
    pub plays: usize,
    /// The phrase that is marked to play next.
    pub next: Option<usize>,
    /// The phrase that is edited.
    pub edited: usize,
    /// When the marked phrase comes: "B in 2 bars". Empty with none marked.
    pub words: String,
    /// What each letter says of its phrase: "B, 4 bars, next, being edited".
    pub says: Vec<String>,
}

/// The letter of phrase `at`, from 0.
pub fn phrase_letter(at: usize) -> char {
    char::from(b'A' + at.min(25) as u8)
}

impl LettersView {
    /// Every button, from the left. "+" is there only while one more phrase fits.
    pub fn parts(self) -> impl Iterator<Item = LetterPart> {
        [LetterPart::Previous, LetterPart::Next]
            .into_iter()
            .chain((0..self.count).map(LetterPart::Phrase))
            .chain(self.has_room().then_some(LetterPart::Add))
    }

    /// The number the keyboard and a screen reader know `part` by. That of "+"
    /// stays when a phrase is added, so the keyboard stays on it.
    pub fn number(self, part: LetterPart) -> usize {
        match part {
            LetterPart::Previous => 0,
            LetterPart::Next => 1,
            LetterPart::Phrase(phrase) => 2 + phrase,
            LetterPart::Add => 2 + self.most,
        }
    }

    /// The button of `number`. One that is gone, of a phrase or "+", is the last
    /// letter.
    pub fn part(self, number: usize) -> LetterPart {
        match number {
            0 => LetterPart::Previous,
            1 => LetterPart::Next,
            _ if number >= 2 + self.most && self.has_room() => LetterPart::Add,
            _ => LetterPart::Phrase((number - 2).min(self.count.saturating_sub(1))),
        }
    }

    /// The button one step `forward` or back from `part`. It stops at the ends.
    pub(crate) fn step(self, part: LetterPart, forward: bool) -> LetterPart {
        let parts: Vec<LetterPart> = self.parts().collect();
        let at = parts.iter().position(|p| *p == part).unwrap_or(0);
        let to = if forward { at + 1 } else { at.saturating_sub(1) };
        parts[to.min(parts.len() - 1)]
    }

    /// The last button: "+", or the last letter where no more phrases fit.
    pub(crate) fn last(self) -> LetterPart {
        self.part(2 + self.most)
    }

    /// True while one more phrase fits.
    fn has_room(self) -> bool {
        self.count < self.most
    }

    /// Where `part` is drawn in the widget's `rect`.
    pub fn place(self, rect: Rect, part: LetterPart, style: &Style) -> Rect {
        let controls = &style.canvas.controls;
        let side = controls.letter;
        let at = match part {
            LetterPart::Previous => 0,
            LetterPart::Next => 1,
            LetterPart::Phrase(phrase) => 2 + phrase,
            LetterPart::Add => 2 + self.count,
        };
        // Previous and next stand a little apart from the letters.
        let apart = if at < 2 {
            0.0
        } else {
            controls.letter_apart - controls.letter_gap
        };
        let line = controls.letter_line + controls.letter_line_gap;
        Rect::new(
            Point::new(
                rect.x + controls.box_inset[0] + at as f32 * (side + controls.letter_gap) + apart,
                rect.y + (rect.height - side - line) * 0.5,
            ),
            Size::new(side, side),
        )
    }

    /// The button under `at`.
    pub fn part_at(self, rect: Rect, at: Point, style: &Style) -> Option<LetterPart> {
        self.parts().find(|&part| self.place(rect, part, style).contains(at))
    }

    /// Where the words end at the right, in line with the picture over them, and how
    /// wide they can be.
    pub(crate) fn words_place(self, rect: Rect, style: &Style) -> (Point, f32) {
        let controls = &style.canvas.controls;
        let last = self.place(rect, self.last(), style);
        let right = rect.x + rect.width - style.faces.well.inset;
        let left = last.x + last.width + controls.letter_apart;
        (Point::new(right, last.center_y()), (right - left).max(0.0))
    }
}

/// The outline of `rect` with corners of `radius`, as points along it.
fn outline(rect: Rect, radius: f32) -> Vec<Point> {
    /// How many pieces a corner has.
    const PIECES: usize = 4;
    let corners = [
        (rect.x + rect.width - radius, rect.y + radius, -0.25),
        (rect.x + rect.width - radius, rect.y + rect.height - radius, 0.0),
        (rect.x + radius, rect.y + rect.height - radius, 0.25),
        (rect.x + radius, rect.y + radius, 0.5),
    ];
    let mut points = Vec::with_capacity(corners.len() * (PIECES + 1) + 1);
    for (x, y, from) in corners {
        for piece in 0..=PIECES {
            let angle = (from + 0.25 * piece as f32 / PIECES as f32) * std::f32::consts::TAU;
            points.push(Point::new(x + radius * angle.cos(), y + radius * angle.sin()));
        }
    }
    points.push(points[0]);
    points
}

/// The buttons: the phrase that plays lit green, the marked one in a dashed
/// green ring, and a line under the one that is edited, where there are two or
/// more. They go on `shapes` and `lines`. The letters themselves are text.
pub(crate) fn shapes(
    rect: Rect,
    view: LettersView,
    value: Option<&crate::WidgetValue>,
    style: &Style,
    shapes: &mut Vec<Shape>,
    lines: &mut Vec<Segment>,
) {
    let controls = &style.canvas.controls;
    let radius = controls.button_radius;
    let empty = LettersValue::default();
    let value = value.and_then(|value| value.letters.as_ref()).unwrap_or(&empty);
    let bar = |centre: Point, wide: f32, high: f32, colour: Color| {
        let at = Point::new(centre.x - wide * 0.5, centre.y - high * 0.5);
        Shape::new(
            Rect::new(at, Size::new(wide, high)),
            0.0,
            colour,
            Color::TRANSPARENT,
            0.0,
        )
    };
    for part in view.parts() {
        let place = view.place(rect, part, style);
        match part {
            LetterPart::Previous | LetterPart::Next => {
                let pointing = if part == LetterPart::Next {
                    Pointing::Right
                } else {
                    Pointing::Left
                };
                shapes.extend(raised(place, radius, style.surfaces.cap, style));
                shapes.extend(wedge_in(
                    place.center(),
                    pointing,
                    controls.letter_wedge,
                    style.surfaces.text,
                    style,
                ));
            }
            LetterPart::Phrase(phrase) => {
                shapes.push(if phrase == value.plays {
                    Shape::new(place, radius, style.roles.light_on, Color::TRANSPARENT, 0.0)
                } else {
                    slot(place, radius, style)
                });
                if value.next == Some(phrase) {
                    let width = controls.letter_line;
                    // Outside a lit letter, whose own green would hide it.
                    let ring = if phrase == value.plays {
                        place.expand(width)
                    } else {
                        place.expand(-width * 0.5)
                    };
                    let dashes = crate::controls::live_dashes(&outline(ring, radius), style);
                    lines.extend(dashes.into_iter().map(|(from, to)| {
                        let min_px = style.canvas.trace.min_px;
                        Segment::with_width(from, to, style.roles.light_on, rect, width, min_px)
                    }));
                }
                if phrase == value.edited && view.count > 1 {
                    let under = place.y + place.height + controls.letter_line_gap + controls.letter_line * 0.5;
                    let centre = Point::new(place.center_x(), under);
                    shapes.push(bar(centre, place.width, controls.letter_line, style.surfaces.text));
                }
            }
            LetterPart::Add => {
                let colour = style.surfaces.text_dim;
                shapes.push(Shape::new(
                    place,
                    radius,
                    Color::TRANSPARENT,
                    colour,
                    controls.curve_expand_width,
                ));
                let [across, _] = controls.letter_wedge;
                shapes.push(bar(place.center(), across, controls.letter_line, colour));
                shapes.push(bar(place.center(), controls.letter_line, across, colour));
            }
        }
    }
}

#[cfg(test)]
mod tests;
