//! Tests for a curve that moves by itself on the canvas: its strip and its
//! two sides.

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_ui::paint::packed;

/// A response face of 22 by 8 units of `archetype`.
fn layout(archetype: Archetype) -> FaceLayout {
    let view = FaceView {
        bars_below: 0,
        archetype,
        width: 22,
        height: 8,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    let grid = DARK.canvas.tile.grid;
    FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(22.0 * grid, 8.0 * grid)),
        &view,
    )
}

/// Two flat curves, a phase from 0 to a whole turn, and two dots.
fn now() -> MovingLines {
    MovingLines {
        curves: vec![vec![[0.0, 0.6], [1.0, 0.6]], vec![[0.0, 0.3], [1.0, 0.3]]],
        phase: vec![[0.0, 1.0], [1.0, 0.0]],
        opposite: vec![[0.25, 0.75], [0.75, 0.25]],
    }
}

/// The strip and its words stand over the plot and inside the face.
#[test]
fn the_strip_stands_over_the_plot() {
    let layout = layout(Archetype::SweptResponse);
    assert!(layout.fits);
    let strip = strip(&layout).expect("a sweep has a strip");
    assert!(strip.y >= layout.area.y);
    let words = strip.y + strip.height + DARK.faces.motion.words;
    assert!(words <= layout.plot.y, "{words} over the plot at {}", layout.plot.y);
    let picture = MovingPicture {
        words: ["Left".to_string(), "Right".to_string()],
        ..MovingPicture::default()
    };
    for (_, at, _) in labels(&layout, &picture) {
        assert!(at.y > strip.y + strip.height && at.y < layout.plot.y);
    }
}

/// A gate's curve has no strip and no words, and its plot keeps its room.
#[test]
fn a_curve_that_opens_has_no_strip() {
    let (plain, swept) = (layout(Archetype::ResponseCurve), layout(Archetype::SweptResponse));
    assert!(strip(&plain).is_none());
    assert!(labels(&plain, &MovingPicture::default()).is_empty());
    assert!((plain.plot.height - swept.plot.height - BAND).abs() < 1e-3);
}

/// Both sides are white, which is now. The right one is cut in dashes, so
/// colour alone never tells them apart, and the strip adds its line and its
/// dots.
#[test]
fn the_two_sides_differ_by_their_line() {
    let layout = layout(Archetype::SweptResponse);
    let (both, mut one) = (now(), now());
    one.curves.pop();
    let white = packed(DARK.faces.now);
    let count = |now: &MovingLines| {
        let drawn = lines(&layout, now, &DARK);
        drawn.iter().filter(|segment| segment.colour() == white).count()
    };
    assert_eq!(count(&one), 1, "the left side is one solid line");
    assert!(count(&both) > 5, "the right side is dashed: {}", count(&both));
    let grey = lines(&layout, &one, &DARK).len() - 1;
    assert_eq!(grey, 3, "the phase's piece and its two dots");
}

/// The curves behind take the scale's hues in their order, from cyan for the
/// lowest to plum for the highest (visual-system.md, A scale of hues).
#[test]
fn the_curves_behind_run_from_cyan_to_plum() {
    let layout = layout(Archetype::ResponseCurve);
    let flat = |y: f32| vec![[0.0, y], [1.0, y]];
    let picture = MovingPicture {
        faint: vec![flat(0.2), flat(0.4), flat(0.6)],
        ..MovingPicture::default()
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    build(&layout, &picture, &DARK, &mut out);
    let drawn: Vec<_> = lines.iter().map(crate::trace::Segment::colour).collect();
    assert_eq!(drawn, [0.0, 0.5, 1.0].map(|place| packed(DARK.scale(place))));
}
