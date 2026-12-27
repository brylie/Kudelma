//! Tests for the stereo field face on the canvas: where its track,
//! its meters, and its band stand.

use super::*;
use crate::face::{Archetype, FaceView};

/// A stereo field face of 9 by 3 units.
fn layout() -> FaceLayout {
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Field,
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

/// A band that reaches `reach`.
fn band(reach: f32) -> FieldPicture {
    FieldPicture::Wide {
        reach,
        live: Vec::new(),
    }
}

/// The white mark stays inside the face at both ends of the track and clear
/// of the meters, and the meters stay inside the face.
#[test]
fn the_track_stands_clear_of_the_meters() {
    let layout = layout();
    assert!(layout.fits);
    for now in [0.0, 0.5, 1.0] {
        let live = FieldLive {
            now: Some(now),
            ..FieldLive::default()
        };
        let shapes = marks(&layout, &FieldPicture::Place, &live, true, &DARK);
        let [x, y, width, height] = shapes[0].rect();
        assert!(x >= layout.area.x && x + width <= layout.area.x + layout.area.width);
        assert!(
            y >= layout.area.y && y + height <= meter(&layout, 0).y,
            "the mark covers L"
        );
    }
    let last = meter(&layout, 1);
    assert!(last.y + last.height <= layout.area.y + layout.area.height);
}

/// Each side moves its own meter, and the white mark shows only with a place
/// of its own.
#[test]
fn each_side_moves_its_own_meter() {
    let layout = layout();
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

/// The band closes on the centre line at 0% and stays inside the face at
/// 200%.
#[test]
fn the_band_closes_at_nothing_and_stays_inside_at_its_widest() {
    let layout = layout();
    let loud = FieldLive {
        levels: [1.0, 1.0],
        ..FieldLive::default()
    };
    assert!(marks(&layout, &band(0.0), &loud, true, &DARK).is_empty());
    let [_, y, _, height] = marks(&layout, &band(1.0), &loud, true, &DARK)[0].rect();
    assert!((y + height * 0.5 - layout.area.center_y()).abs() < 1e-3);
    assert!(y - FIELD.line * 0.5 >= layout.area.y);
}

/// The side part fills the band by its level, from the line out, and never
/// past the band's edge.
#[test]
fn the_side_part_fills_the_band_by_its_level() {
    let layout = layout();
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
    let word = |picture: &FieldPicture, live| mono_word(&layout(), picture, live).map(|(text, _)| text);
    assert_eq!(word(&band(0.5), &mono), Some("Mono"));
    let unread = FieldLive::default();
    assert_eq!(word(&band(0.5), &unread), None);
    assert_eq!(word(&FieldPicture::Place, &mono), None);
    assert!(labels(&layout(), &band(0.5)).is_empty());
    assert_eq!(labels(&layout(), &FieldPicture::Place).len(), 2);
}

/// The band is as wide as the plot, with the same margin at both ends. A mono
/// sound's word stands inside it, in its left half.
#[test]
fn the_word_stands_inside_the_band() {
    let layout = layout();
    let (plot, area) = (layout.plot, layout.area);
    let margins = [plot.x - area.x, area.x + area.width - plot.x - plot.width];
    assert!((margins[0] - margins[1]).abs() < 1e-3, "{margins:?}");
    let [from, to] = across_word(&layout);
    assert!(from - FIELD.word_gap > plot.x, "a piece of the line before the word");
    assert!(to + FIELD.word_gap <= plot.center_x(), "{to}");
}

/// The lines that would touch the word break for it, and the others are
/// whole: at 0% the one line, at 30% the edges too, and from 100% the centre
/// line alone. A modulated width's dashes break as the edges do. With no
/// word, nothing breaks.
#[test]
fn a_line_breaks_only_where_the_word_would_touch_it() {
    let layout = layout();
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
