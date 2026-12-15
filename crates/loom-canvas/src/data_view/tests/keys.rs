//! Tests for a step grid's keys layout: where its keys are, and the root's
//! bar (panel-widgets.md, Step grid, Layouts, Keys).

use super::*;
use crate::data_view::keys::{KEYS_UNITS, passed};

/// One gate lane as the keys of an octave.
fn keys() -> GridView {
    GridView {
        layout: GridLayout::Keys,
        lanes: vec![lane("Scale", LaneForm::Gates)],
        across: 12,
        steps: 12,
        larger: false,
        names: crate::data_view::LABEL_UNITS,
        scrolls: false,
        picker: false,
    }
}

/// The 12 keys, all off, with `root` marked.
fn key_data(root: Option<usize>) -> GridData {
    GridData {
        lanes: vec![vec![GridCell::new(false, 0.0); 12]],
        notes: Some(GridNotes {
            names: Vec::new(),
            root,
        }),
        ..GridData::default()
    }
}

/// Every key is a whole rectangle of at least 24 px each way that no other
/// key lies over, inside the layout's 14 by 7 units, and is found anywhere
/// in it. The keys rise from left to right in pitch order.
#[test]
fn every_key_is_a_whole_target_in_pitch_order() {
    let (view, data) = (keys(), key_data(None));
    let place = GridPlace::new(Point::new(40.0, 25.0), 0);
    let room = Rect::new(
        place.origin,
        Size::new(f32::from(KEYS_UNITS.0) * GRID, f32::from(KEYS_UNITS.1) * GRID),
    );
    let rects: Vec<Rect> = (0..12).map(|key| view.cell_rect(place, 0, key)).collect();
    for (key, rect) in rects.iter().enumerate() {
        assert!(rect.width >= 24.0 && rect.height >= 24.0, "{key}: {rect:?}");
        assert!(rect.x >= room.x && rect.x + rect.width <= room.x + room.width, "{key}");
        assert!(rect.y >= room.y + GRID, "{key}: a row of marks over the keys");
        assert!(
            rect.y + rect.height <= room.y + room.height - GRID,
            "{key}: and under them"
        );
        for corner in [(0.5, 0.5), (rect.width - 0.5, 0.5), (0.5, rect.height - 0.5)] {
            let at = Point::new(rect.x + corner.0, rect.y + corner.1);
            assert_eq!(view.cell_at(place, &data, at), Some((0, key)));
        }
        let over = rects[..key].iter().any(|other| {
            let across = rect.x < other.x + other.width && other.x < rect.x + rect.width;
            across && rect.y < other.y + other.height && other.y < rect.y + rect.height
        });
        assert!(!over, "{key} lies over another key");
        if key > 0 {
            assert!(
                rect.center_x() > rects[key - 1].center_x(),
                "{key} is right of the one before"
            );
        }
    }
    assert_eq!(view.cell_at(place, &data, Point::new(room.x + 1.0, room.y + 1.0)), None);
    assert_eq!(view.beside(place, room.x - 50.0), 0, "it never scrolls");
    assert_eq!(view.size(), (14, 8), "with the caption's row");
    assert_eq!(view.enlarged().larger_size(), Some(room.size()));
}

/// The root's bar is on the outer side of its key, over an upper one and
/// under a lower one, 6 px away, inside the grid's rows of marks, and it is
/// there when the root is off.
#[test]
fn the_root_s_bar_is_on_the_key_s_outer_side() {
    let view = keys();
    let place = GridPlace::new(Point::ORIGIN, 0);
    let bars = |root| {
        let with = grid_picture(&view, &key_data(root), place, &DARK).shapes;
        with.last().map(|shape| (with.len(), shape.rect()))
    };
    let plain = bars(None).unwrap().0;
    for root in 0..12 {
        let (count, [x, y, width, height]) = bars(Some(root)).unwrap();
        assert_eq!(count, plain + 1, "one bar");
        let drawn = view.cell_rect(place, 0, root).expand(-DARK.canvas.controls.cell_inset);
        assert_eq!((width, height), (15.0, 4.0));
        assert!((x + width / 2.0 - drawn.center_x()).abs() < 1e-3);
        let gap = if [1, 3, 6, 8, 10].contains(&root) {
            drawn.y - (y + height)
        } else {
            y - (drawn.y + drawn.height)
        };
        assert!((gap - 6.0).abs() < 1e-3, "{root}: {gap}");
        assert!(y >= 0.0 && y + height <= f32::from(KEYS_UNITS.1) * GRID, "{root}");
    }
}

/// A drag takes the keys under its way and no others: along the lower row
/// it takes no upper key, and a fast one skips none.
#[test]
fn a_drag_passes_the_keys_under_its_way() {
    let view = keys();
    let place = GridPlace::new(Point::ORIGIN, 0);
    let at = |key| view.cell_rect(place, 0, key).center();
    assert_eq!(passed(&view, place, at(0), at(11)), [0, 2, 4, 5, 7, 9, 11]);
    assert_eq!(passed(&view, place, at(3), at(1)), [3, 1]);
    assert_eq!(passed(&view, place, at(1), at(2)), [1, 2]);
    assert_eq!(
        passed(&view, place, Point::new(-90.0, -90.0), Point::new(-80.0, -90.0)),
        []
    );
}
