//! Tests for the value bars on the canvas: each bar, each empty place, the
//! triangle, and the words (module-faces.md, The value bars).

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_ui::paint::packed;

/// A face of value bars at its tile's own size, 240 by 120 px.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::ValueBars,
        width: 12,
        height: 6,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(240.0, 120.0)), &view)
}

/// `bars` stored in a row of `places`, on a scale of 1.
fn live(bars: &[f32], places: usize) -> ValueBarsLive {
    ValueBarsLive {
        bars: bars.to_vec(),
        top: 1.0,
        places,
        middle: bars.iter().any(|bar| *bar < 0.0),
        next: (!bars.is_empty()).then_some(0),
        ..ValueBarsLive::default()
    }
}

/// The marks of `live`.
fn drawn(live: &ValueBarsLive) -> Vec<Shape> {
    let picture = ValueBarsPicture {
        signal: SignalRole::Modulation,
        live: Vec::new(),
    };
    marks(&layout(), &picture, live, &DARK)
}

/// Where `shape` lies.
fn place(shape: &Shape) -> Rect {
    let [x, y, width, height] = shape.rect();
    Rect::new(Point::new(x, y), Size::new(width, height))
}

/// A bar stands on the base line as high as its value, and hangs from it
/// below 0, and an empty place is a low mark in another colour.
#[test]
fn each_value_is_a_bar_and_each_empty_place_a_mark() {
    let plot = layout().plot;
    let foot = plot.y + plot.height;
    let shapes = drawn(&live(&[1.0, 0.5], 4));
    let [full, half, empty] = [0, 1, 2].map(|n| place(&shapes[n]));
    assert!((full.height - plot.height).abs() < 1e-3 && (half.height - plot.height * 0.5).abs() < 1e-3);
    for rect in [full, half, empty] {
        assert!((rect.y + rect.height - foot).abs() < 1e-3, "all stand on the base line");
    }
    assert_eq!(empty.height, DARK.faces.stored.empty);
    assert_eq!(shapes[2].fill(), packed(DARK.surfaces.text_dim));
    assert_ne!(shapes[0].fill(), shapes[2].fill());
    let shapes = drawn(&live(&[1.0, -1.0], 2));
    let middle = plot.y + plot.height * 0.5;
    let [up, down] = [0, 1].map(|n| place(&shapes[n]));
    assert!((up.y + up.height - middle).abs() < 1e-3 && (down.y - middle).abs() < 1e-3);
}

/// A stored 0, and 0.001 and -0.001 beside 0.9, have a bar 3 px high in the
/// bars' colour, each to its own side, so none looks like an empty place.
#[test]
fn a_very_small_value_has_a_bar() {
    let shapes = drawn(&live(&[0.9, 0.0, 0.001, -0.001], 5));
    let middle = layout().plot.y + layout().plot.height * 0.5;
    for (n, down) in [(1, false), (2, false), (3, true)] {
        let rect = place(&shapes[n]);
        assert_eq!(rect.height, DARK.faces.stored.least);
        assert_eq!(rect.y >= middle, down, "value {n}");
        assert_eq!(shapes[n].fill(), shapes[0].fill());
    }
    assert!(place(&shapes[4]).height < DARK.faces.stored.least);
}

/// For Size 1, 2, 8, and 64, no bar is wider than 24 px, a gap of 1 px or
/// more is between two bars, and the triangle is whole under the first and
/// under the last bar.
#[test]
fn bars_and_triangle_fit_at_every_size() {
    let layout = layout();
    for places in [1, 2, 8, 64] {
        for next in [0, places - 1] {
            let bars = vec![0.5; places];
            let shapes = drawn(&ValueBarsLive {
                next: Some(next),
                ..live(&bars, places)
            });
            let (bars, triangle) = shapes.split_at(places);
            for pair in bars.windows(2) {
                let gap = place(&pair[1]).x - place(&pair[0]).x - place(&pair[0]).width;
                assert!(gap >= 1.0 - 1e-3, "{places} places: a gap of {gap}");
            }
            assert!(bars.iter().all(|bar| (1.0..=24.0).contains(&place(bar).width)));
            assert!(!triangle.is_empty());
            for part in triangle {
                let rect = place(part);
                assert!(rect.x >= layout.area.x - 1e-3, "{places} places, {next}");
                assert!(rect.x + rect.width <= layout.area.x + layout.area.width + 1e-3);
            }
        }
    }
}

/// The triangle is centred under the value that leaves next, under the plot
/// and over the words, and an empty store has none.
#[test]
fn the_triangle_is_under_what_leaves_next() {
    let layout = layout();
    let row = layout.readouts.expect("a row of words");
    for next in [0, 4] {
        let shapes = drawn(&ValueBarsLive {
            next: Some(next),
            ..live(&[0.5; 5], 8)
        });
        let (bars, triangle) = shapes.split_at(8);
        let left = triangle.iter().map(|s| place(s).x).fold(f32::MAX, f32::min);
        let right = triangle.iter().map(|s| place(s).x + place(s).width).fold(0.0, f32::max);
        assert!(((left + right) * 0.5 - place(&bars[next]).center_x()).abs() < 0.6);
        for part in triangle.iter().map(place) {
            assert!(part.y >= layout.plot.y + layout.plot.height);
            assert!(part.y + part.height <= row.y + 1.0, "{part:?} {row:?}");
        }
    }
    assert_eq!(drawn(&live(&[], 8)).len(), 8, "marks alone");
}

/// The handle stands over the plot, so it covers no bar, and inside the
/// well.
#[test]
fn the_handle_covers_no_bar() {
    let layout = layout();
    let place = HandlePlace {
        x: 1.0,
        y: 1.0,
        shown: true,
        lifted: None,
    };
    let at = handle_centre(&layout, place);
    assert!(at.y + HANDLE_SIZE * 0.5 <= layout.plot.y);
    assert!(at.y - HANDLE_SIZE * 0.5 >= layout.area.y);
    assert!(at.x + HANDLE_SIZE * 0.5 <= layout.area.x + layout.area.width);
}

/// The longest words fit beside the scale, without "full" where it has no
/// room.
#[test]
fn the_longest_words_fit() {
    let layout = layout();
    let row = layout.readouts.expect("a row of words");
    let live = ValueBarsLive {
        words: vec![
            "64 of 64, full, next \u{2212}0.123".to_string(),
            "64 of 64, next \u{2212}0.123".to_string(),
        ],
        scale: "\u{b1}0.2".to_string(),
        ..live(&[-0.123; 64], 64)
    };
    let wide = |text: &str| crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
    let labels = labels(&layout, &live);
    assert_eq!(labels.len(), 2);
    let used: f32 = labels.iter().map(|(text, ..)| wide(text)).sum();
    assert!(used + DARK.chrome.space.gap <= row.width, "{used} of {}", row.width);
}

/// Where the row is too short for the shortest words and the scale, the scale
/// gives way, and what leaves next stays.
#[test]
fn the_scale_gives_way_to_the_words() {
    let mut layout = layout();
    let words = "64 of 64, next \u{2212}0.123";
    let live = ValueBarsLive {
        words: vec![words.to_string()],
        scale: "top 0.2".to_string(),
        ..live(&[-0.123; 64], 64)
    };
    assert_eq!(super::labels(&layout, &live).len(), 2);
    let wide = crate::scene::text_width(words, crate::tile_text::LABEL_SIZE);
    layout.readouts.as_mut().expect("a row of words").width = wide + 1.0;
    let alone = super::labels(&layout, &live);
    assert_eq!(alone.iter().map(|(text, ..)| *text).collect::<Vec<_>>(), [words]);
}

/// At rest the size's line shows only where it divides the row. At the row's
/// end it comes with its handle.
#[test]
fn the_sizes_line_shows_where_it_divides_the_row() {
    let layout = layout();
    let picture = ValueBarsPicture {
        signal: SignalRole::Modulation,
        live: Vec::new(),
    };
    let at = |x: f32| HandlePlace {
        x,
        y: 1.0,
        shown: true,
        lifted: None,
    };
    let still = |x: f32| {
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let mut out = Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        };
        build(&layout, &picture, Some(at(x)), &DARK, &mut out);
        shapes
    };
    assert!(still(1.0).is_empty(), "the row's end");
    let line = still(4.0 / 6.0);
    assert_eq!(line.len(), 1);
    let after = layout.plot.x + layout.plot.width * 4.0 / 6.0;
    assert!(
        (place(&line[0]).center_x() - after).abs() < 1e-3,
        "after the fourth of six"
    );
    let value = crate::face::FaceValue {
        picture: crate::face::FacePicture::ValueBars(picture.clone()),
        ..Default::default()
    };
    let with_handle = crate::face::handle::marks(&layout, &value, (0, at(1.0)), false, &DARK);
    let drawn = |s: &Shape| place(s) == place(&size_line(&layout, at(1.0), &DARK));
    assert!(with_handle.iter().any(drawn), "with its handle");
}
