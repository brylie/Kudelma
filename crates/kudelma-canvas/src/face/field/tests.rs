//! Tests for the stereo field face on the canvas: where its handle, its
//! meters, and its band stand.

use super::*;
use crate::face::{Archetype, FaceView};

/// A stereo field face of 9 by 3 units.
fn layout(wide: bool) -> FaceLayout {
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Field { wide },
        width: 9,
        height: 3,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    let grid = DARK.canvas.tile.grid;
    let size = Size::new(9.0 * grid, 3.0 * grid);
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), size), &view)
}

/// A handle's place at `x` and `y`.
fn place(x: f32, y: f32) -> HandlePlace {
    HandlePlace {
        x,
        y,
        shown: true,
        lifted: None,
    }
}

/// A band that reaches `reach`.
fn band(reach: f32) -> FieldPicture {
    FieldPicture::Wide {
        reach,
        live: Vec::new(),
    }
}

/// The track's handle stays on the track at both ends and clear of the
/// meters, and the meters stay inside the face.
#[test]
fn the_track_stands_clear_of_the_meters() {
    let layout = layout(false);
    let half = DARK.faces.handle.size * 0.5;
    assert!(layout.fits);
    for x in [0.0, 0.5, 1.0] {
        let centre = layout.handle_centre(place(x, x));
        assert_eq!(centre.y, layout.area.y + FIELD.track);
        assert!(centre.x - half >= layout.area.x && centre.x + half <= layout.area.x + layout.area.width);
        assert!(centre.y + half <= meter(&layout, 0).y, "the handle covers L");
    }
    let last = meter(&layout, 1);
    assert!(last.y + last.height <= layout.area.y + layout.area.height);
}

/// Each side moves its own meter, and the white mark shows only with a place
/// of its own.
#[test]
fn each_side_moves_its_own_meter() {
    let layout = layout(false);
    let shapes = |live| marks(&layout, &FieldPicture::Place, &live, true, &DARK);
    assert!(shapes(FieldLive::default()).is_empty());
    let right = shapes(FieldLive {
        levels: [0.0, 0.5],
        ..FieldLive::default()
    });
    let full = meter(&layout, 1);
    assert_eq!(right.len(), 1);
    assert_eq!(right[0].rect()[1], full.y);
    assert_eq!(right[0].rect()[2], full.width * 0.5);
    let now = shapes(FieldLive {
        now: Some(0.75),
        ..FieldLive::default()
    });
    assert_eq!(now.len(), 1);
    let [x, _, width, _] = now[0].rect();
    let expected = layout.plot.x + 0.75 * layout.plot.width;
    assert!((x + width * 0.5 - expected).abs() < 1e-3);
}

/// The band's handle is on the centre line at 0% and inside the face at 200%.
#[test]
fn the_band_closes_at_nothing_and_stays_inside_at_its_widest() {
    let layout = layout(true);
    assert_eq!(layout.handle_centre(place(0.5, 0.0)).y, layout.area.center_y());
    let top = layout.handle_centre(place(0.5, 1.0)).y;
    assert!(top - DARK.faces.handle.bar[1] * 0.5 >= layout.area.y);
}

/// The side part fills the band by its level, from the line out, and never
/// past the band's edge.
#[test]
fn the_side_part_fills_the_band_by_its_level() {
    let layout = layout(true);
    let height = |reach, side| {
        let live = FieldLive {
            levels: [1.0, side],
            ..FieldLive::default()
        };
        let shapes = marks(&layout, &band(reach), &live, true, &DARK);
        shapes.first().map_or(0.0, |shape| shape.rect()[3])
    };
    let full = 2.0 * full_reach(&layout);
    assert_eq!(height(1.0, 0.0), 0.0, "a mono sound");
    assert_eq!(height(0.0, 1.0), 0.0, "a closed band");
    assert!((height(0.5, 1.0) - 0.5 * full).abs() < 1e-3);
    assert!((height(0.5, 0.5) - 0.25 * full).abs() < 1e-3);
}

/// "Mono" shows on a band while the sound has no side part, and the letters
/// belong to the track.
#[test]
fn the_word_mono_stands_on_a_band_alone() {
    let mono = FieldLive {
        mono: true,
        ..FieldLive::default()
    };
    let word = |wide, picture: &FieldPicture, live| mono_word(&layout(wide), picture, live).map(|(text, _)| text);
    assert_eq!(word(true, &band(0.5), &mono), Some("Mono"));
    let unread = FieldLive::default();
    assert_eq!(word(true, &band(0.5), &unread), None);
    assert_eq!(word(false, &FieldPicture::Place, &mono), None);
    assert!(labels(&layout(true), &band(0.5)).is_empty());
    assert_eq!(labels(&layout(false), &FieldPicture::Place).len(), 2);
}

/// The band is as wide as the plot, with the same margin at both ends. A mono
/// sound's word stands inside it, clear of the handle in the middle.
#[test]
fn the_word_leaves_the_handle_its_room() {
    let layout = layout(true);
    let (plot, area) = (layout.plot, layout.area);
    let margins = [plot.x - area.x, area.x + area.width - plot.x - plot.width];
    assert!((margins[0] - margins[1]).abs() < 1e-3, "{margins:?}");
    let [from, to] = across_word(&layout);
    let handle = layout.handle_centre(place(0.5, 0.0)).x - DARK.faces.handle.bar[0] * 0.5;
    assert!(from - FIELD.word_gap > plot.x, "a piece of the line before the word");
    assert!(
        to + FIELD.word_gap + DARK.faces.handle.glow <= handle,
        "{to} and {handle}"
    );
}

/// The lines that would touch the word break for it, and the others are
/// whole: at 0% the one line, at 30% the edges too, and from 100% the centre
/// line alone. A modulated width's dashes break as the edges do. With no
/// word, nothing breaks.
#[test]
fn a_line_breaks_only_where_the_word_would_touch_it() {
    let layout = layout(true);
    let mono = FieldLive {
        mono: true,
        ..FieldLive::default()
    };
    let broken = |picture: &FieldPicture, live: &FieldLive, full| {
        let mut heights: Vec<i32> = marks(&layout, picture, live, full, &DARK)
            .iter()
            .map(|shape| ((shape.rect()[1] + shape.rect()[3] * 0.5 - centre(&layout)) * 10.0).round() as i32)
            .collect();
        heights.sort_unstable();
        heights.dedup();
        heights.len()
    };
    // Reach is half of the set width: 200% is the widest.
    for (reach, lines) in [(0.0, 1), (0.15, 3), (0.5, 1), (1.0, 1)] {
        assert_eq!(broken(&band(reach), &mono, true), lines, "at reach {reach}");
    }
    let moved = FieldPicture::Wide {
        reach: 0.5,
        live: vec![[0.0, 0.1], [1.0, 0.1]],
    };
    assert_eq!(broken(&moved, &mono, true), 3);
    assert_eq!(broken(&band(0.15), &mono, false), 0, "no word at the Reduced step");
    assert_eq!(broken(&band(0.15), &FieldLive::default(), true), 0, "no word");
}
