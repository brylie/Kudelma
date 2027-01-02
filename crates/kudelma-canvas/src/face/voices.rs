//! The voice cells: a cell for each note that is held, with its name or its
//! voice's number (module-faces.md, The voice cells). The still picture is
//! an empty well: the cells, the ring on a new note, the bars, and the words
//! are live, drawn by the overlay and the paint list, so a note builds no
//! tile again.

use super::FaceLayout;
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The most voices a face shows: as many as a bundle carries.
pub const MAX_VOICE_CELLS: usize = 16;

/// The voices in one row while they fit in two rows of these, and the
/// voices in one row past that.
const WIDE_ROW: usize = 4;
const TIGHT_ROW: usize = 8;

/// The still picture: how many voices there are, which says where each
/// voice's cell stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct VoicesPicture {
    /// The voices, each with a place, at most [`MAX_VOICE_CELLS`].
    pub count: usize,
}

impl VoicesPicture {
    /// How many cells one row holds. A lone voice has the whole row.
    fn row(&self) -> usize {
        if self.count == 1 {
            1
        } else if self.count <= 2 * WIDE_ROW {
            WIDE_ROW
        } else {
            TIGHT_ROW
        }
    }
}

/// One voice's live marks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VoiceMark {
    /// Whether it has a cell: its note is held, or has just started.
    pub shown: bool,
    /// True for a moment after a note starts.
    pub new: bool,
    /// Whether it goes to the module's output.
    pub carried: bool,
}

/// What the cells show now, which the overlay and the paint list draw.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoicesLive {
    /// Each voice's marks, first to last.
    pub voices: [VoiceMark; MAX_VOICE_CELLS],
    /// What each voice's cell says: its note's name, or its number for a
    /// module that reads no pitch.
    pub names: Vec<String>,
    /// The words at the bottom right, such as "Out: voice 4".
    pub words: String,
}

/// Each voice's place in `layout`'s plot, in reading order: a lone voice's
/// over the whole width, four across for up to eight voices, and eight
/// across past that. Two rows fit at every
/// count, so a wider cable never resizes the tile.
pub fn cells(layout: &FaceLayout, picture: &VoicesPicture, style: &Style) -> Vec<Rect> {
    let look = &style.faces.voices;
    let row = picture.row();
    let plot = layout.plot;
    let width = ((plot.width - (row - 1) as f32 * look.gap) / row as f32).max(0.0);
    (0..picture.count.min(MAX_VOICE_CELLS))
        .map(|voice| {
            let x = plot.x + (voice % row) as f32 * (width + look.gap);
            let y = plot.y + (voice / row) as f32 * (look.cell + look.row_gap);
            Rect::new(Point::new(x, y), Size::new(width, look.cell))
        })
        .collect()
}

/// The corner radius of a cell: a slot's.
fn radius(style: &Style) -> f32 {
    style.canvas.controls.track_radius
}

/// The live marks: the filled cell of each voice that has one, the bar under
/// each that goes to the output, and the ring round a new note, on top.
pub(crate) fn marks(layout: &FaceLayout, picture: &VoicesPicture, live: &VoicesLive, style: &Style) -> Vec<Shape> {
    let look = &style.faces.voices;
    let r = radius(style);
    let gate = style.roles.gate;
    let mut shapes = Vec::new();
    let mut rings = Vec::new();
    let places = cells(layout, picture, style).into_iter().zip(live.voices);
    for (cell, voice) in places.filter(|(_, voice)| voice.shown) {
        shapes.push(Shape::new(cell, r, gate, Color::TRANSPARENT, 0.0));
        if voice.carried {
            let bar = Rect::new(
                Point::new(cell.x, cell.y + cell.height + look.bar_gap),
                Size::new(cell.width, look.bar),
            );
            shapes.push(Shape::new(
                bar,
                look.bar * 0.5,
                style.surfaces.text,
                Color::TRANSPARENT,
                0.0,
            ));
        }
        if voice.new {
            let out = look.ring;
            let round = Rect::new(
                Point::new(cell.x - out, cell.y - out),
                Size::new(cell.width + 2.0 * out, cell.height + 2.0 * out),
            );
            rings.push(Shape::new(
                round,
                r + out,
                Color::TRANSPARENT,
                style.faces.now,
                look.ring,
            ));
        }
    }
    shapes.append(&mut rings);
    shapes
}

/// What each cell says, with its middle.
pub fn names<'a>(
    layout: &FaceLayout,
    picture: &VoicesPicture,
    live: &'a VoicesLive,
    style: &Style,
) -> Vec<(&'a str, Point)> {
    let cells = cells(layout, picture, style);
    (live.names.iter().zip(cells).zip(live.voices))
        .filter(|(_, voice)| voice.shown)
        .map(|((name, cell), _)| (name.as_str(), cell.center()))
        .collect()
}

#[cfg(test)]
mod tests;
