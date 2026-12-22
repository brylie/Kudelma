use super::*;
use crate::face::{Archetype, FaceView};
use loom_style::DARK;
use loom_ui::paint::packed;

/// A lamp column's layout over `rows` port rows, one row high each.
fn layout(rows: usize) -> FaceLayout {
    let row = DARK.canvas.tile.row;
    let view = FaceView {
        archetype: Archetype::Lamps {
            outputs: true,
            first: 0,
            rows: rows as u8,
        },
        width: 0,
        height: 0,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(
        Rect::new(
            Point::new(10.0, 40.0),
            Size::new(DARK.faces.lamp.cell, row * rows as f32),
        ),
        &view,
    )
}

/// Each cell sits on its port's row: centred on the row's middle, a square
/// of the token's side.
#[test]
fn each_cell_is_centred_on_its_row() {
    let row = DARK.canvas.tile.row;
    let picture = LampPicture { rows: 8, cells: 8 };
    let cells = cells(&layout(8), &picture, &DARK);
    assert_eq!(cells.len(), 8);
    for (i, cell) in cells.iter().enumerate() {
        let middle = 40.0 + row * (i as f32 + 0.5);
        assert!(
            (cell.center_y() - middle).abs() < 0.01,
            "cell {i} at {}",
            cell.center_y()
        );
        assert_eq!(cell.width, cell.height);
        assert!(cell.width <= DARK.faces.lamp.cell);
    }
}

/// A port past the count has no cell, and the cells in use keep their
/// rows: the column never moves when the count changes.
#[test]
fn no_cell_past_the_count() {
    let all = cells(&layout(8), &LampPicture { rows: 8, cells: 8 }, &DARK);
    let four = cells(&layout(8), &LampPicture { rows: 8, cells: 4 }, &DARK);
    assert_eq!(four.len(), 4);
    assert_eq!(&all[..4], &four[..]);
}

/// The still picture draws one slot for each cell in use.
#[test]
fn the_still_picture_is_one_slot_per_cell() {
    let mut shapes = Vec::new();
    build(&layout(8), &LampPicture { rows: 8, cells: 3 }, &DARK, &mut shapes);
    assert_eq!(shapes.len(), 3);
}

/// Only lit cells are filled, in the light colour at their fill, with no
/// outline; a fade lights two in part.
#[test]
fn lit_cells_fill_in_the_light_colour() {
    let picture = LampPicture { rows: 8, cells: 4 };
    let mut live = LampsLive::default();
    live.fills[1] = 1.0;
    let marks = marks(&layout(8), &picture, &live, &DARK);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].fill(), packed(DARK.lamp_fill(1.0)));
    assert_eq!(marks[0].border_width(), 0.0);
    live.fills[0] = 0.25;
    live.fills[1] = 0.75;
    let marks = marks_of(&picture, &live);
    assert_eq!(marks.len(), 2);
    assert_eq!(marks[0].fill(), packed(DARK.lamp_fill(0.25)));
    assert_eq!(marks[1].fill(), packed(DARK.lamp_fill(0.75)));
}

/// A fill on a cell past the count, as when modulation raises the count,
/// draws its lit cell in that port's row, with no slot under it.
#[test]
fn a_fill_past_the_count_draws_its_cell_in_its_row() {
    let mut live = LampsLive::default();
    live.fills[6] = 1.0;
    let marks = marks_of(&LampPicture { rows: 8, cells: 4 }, &live);
    let all = cells(&layout(8), &LampPicture { rows: 8, cells: 8 }, &DARK);
    assert_eq!(marks.len(), 1);
    let place = all[6];
    assert_eq!(marks[0].rect(), [place.x, place.y, place.width, place.height]);
    let mut slots = Vec::new();
    build(&layout(8), &LampPicture { rows: 8, cells: 4 }, &DARK, &mut slots);
    assert_eq!(slots.len(), 4);
}

/// The marks of `live` over an eight-row column.
fn marks_of(picture: &LampPicture, live: &LampsLive) -> Vec<Shape> {
    marks(&layout(8), picture, live, &DARK)
}
