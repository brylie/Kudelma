//! A chord keyboard: whole octaves of keys with a chord's notes lit and R
//! above the root (module-faces.md, The chord keyboard). Chord draws it.
//! The app works out the width and the first octave; this file only places
//! and colours the keys.

use super::FaceLayout;
use super::chain::Side;
use crate::keys::{self, KEYS, Place};
use kudelma_style::{SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The mark above the root's key.
pub(crate) const ROOT_MARK: &str = "R";

/// What a chord keyboard draws. Keys are counted from the face's first C,
/// 12 to an octave.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ChordKeysPicture {
    /// How many octaves wide it is, 2 to 6.
    pub octaves: u8,
    /// Its first C, in semitones from middle C: for the C labels, and for
    /// the app, which keeps the keyboard where it is until a note leaves.
    pub first: i32,
    /// The keys that hold a note of the chord.
    pub lit: Vec<usize>,
    /// The root's key, if it is on the face.
    pub root: Option<usize>,
    /// The name of each octave's C, "C3" first, for the row under the keys.
    pub c_names: Vec<String>,
}

/// The names of the Cs of a keyboard `octaves` wide whose first C is
/// `first` semitones from middle C: "C3", "C4", with the octave. The
/// octave under C0 is written with a true minus, U+2212: "C\u{2212}1".
pub fn c_names(first: i32, octaves: u8) -> Vec<String> {
    (0..i32::from(octaves))
        .map(|octave| {
            let number = (first + octave * 12).div_euclid(12) + 4;
            if number < 0 {
                format!("C\u{2212}{}", -number)
            } else {
                format!("C{number}")
            }
        })
        .collect()
}

/// The keys' area: the plot less a row at its top, for R, and a row at its
/// foot, for the C names, since text on the grey keys would be under 4.5:1.
pub fn keys_area(layout: &FaceLayout, style: &Style) -> Rect {
    let plot = layout.plot;
    let row = style.faces.readout_row.min(plot.height * 0.5);
    Rect::new(
        Point::new(plot.x, plot.y + row),
        Size::new(plot.width, plot.height - 2.0 * row),
    )
}

/// The rectangle key `key` is drawn in, in `area`, on a keyboard
/// `octaves` wide. A white key is the Keys widget's, in its octave; a black
/// key scales with the white keys' pitch, since six octaves leave no room
/// for the widget's fixed black key.
pub fn key_rect(area: Rect, octaves: u8, key: usize, style: &Style) -> Rect {
    let octaves = octaves.max(1);
    let width = area.width / f32::from(octaves);
    let octave = (key / KEYS).min(usize::from(octaves) - 1);
    let span = Rect::new(
        Point::new(area.x + octave as f32 * width, area.y),
        Size::new(width, area.height),
    );
    let in_octave = key % KEYS;
    match keys::place(in_octave) {
        Place::White(_) => keys::key_rect(span, in_octave, style),
        Place::Black(n) => {
            let shares = &style.faces.keys;
            let pitch = width / 7.0;
            let wide = pitch * shares.chord_black_width;
            Rect::new(
                Point::new(span.x + n as f32 * pitch - wide * 0.5, span.y),
                Size::new(wide, area.height * shares.chord_black_height),
            )
        }
    }
}

/// The keys, white first so the black keys stand over them, each lit in
/// pitch orange when it holds a note.
pub(crate) fn build(layout: &FaceLayout, picture: &ChordKeysPicture, style: &Style, shapes: &mut Vec<Shape>) {
    let area = keys_area(layout, style);
    let count = usize::from(picture.octaves.max(1)) * KEYS;
    let lit = style.signal(SignalRole::Pitch);
    let (white, black): (Vec<usize>, Vec<usize>) = (0..count).partition(|&key| !keys::is_black(key % KEYS));
    for key in white.into_iter().chain(black) {
        let colour = if picture.lit.contains(&key) {
            lit
        } else if keys::is_black(key % KEYS) {
            style.surfaces.slot
        } else {
            style.faces.keys.chord_white
        };
        let rect = key_rect(area, picture.octaves, key, style);
        shapes.push(Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0));
    }
}

/// Where a chord keyboard's words go: R centred over the root's key, in the
/// row above the keys, and each C's name centred under its key, in the row
/// under them. The first C's name starts at the keys' left end, so it
/// never leaves the well.
pub fn labels<'a>(layout: &FaceLayout, style: &Style, picture: &'a ChordKeysPicture) -> Vec<(&'a str, Point, Side)> {
    let area = keys_area(layout, style);
    // A word is drawn centred on its point's height, so each sits in the
    // middle of its row.
    let half = (area.y - layout.plot.y) * 0.5;
    let mut out = Vec::new();
    if let Some(root) = picture.root {
        let rect = key_rect(area, picture.octaves, root, style);
        out.push((
            ROOT_MARK,
            Point::new(rect.x + rect.width * 0.5, layout.plot.y + half),
            Side::Centre,
        ));
    }
    let foot = area.y + area.height + half;
    for (octave, name) in picture.c_names.iter().enumerate() {
        let rect = key_rect(area, picture.octaves, octave * KEYS, style);
        let (x, side) = if octave == 0 {
            (area.x, Side::Start)
        } else {
            (rect.x + rect.width * 0.5, Side::Centre)
        };
        out.push((name.as_str(), Point::new(x, foot), side));
    }
    out
}

#[cfg(test)]
mod tests;
