//! Tests for the transfer face on the canvas: its still picture and its
//! live dot.

use super::*;
use crate::face::{Archetype, FaceView, Picture};
use kudelma_style::DARK;

/// A transfer face's layout in a 280 by 160 px area.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Transfer { band: 0 },
        width: 14,
        height: 8,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(280.0, 160.0)), &view)
}

/// With no input there is no dot; with input there is one, white, as big
/// as its token, centred on its place.
#[test]
fn the_dot_is_white_and_only_while_input_comes() {
    let layout = layout();
    assert!(marks(&layout, &TransferLive::default(), &DARK).is_empty());
    let live = TransferLive {
        dot: Some([0.5, 0.4]),
        reach: None,
    };
    let shapes = marks(&layout, &live, &DARK);
    assert_eq!(shapes.len(), 1);
    let [x, y, width, height] = shapes[0].rect();
    assert_eq!(width, DARK.faces.contour.dot);
    let centre = layout.at(0.5, 0.4);
    assert!((x + width * 0.5 - centre.x).abs() < 1e-3);
    assert!((y + height * 0.5 - centre.y).abs() < 1e-3);
    assert_eq!(shapes[0].fill(), kudelma_ui::paint::packed(DARK.faces.now));
}

/// The still picture draws the 1:1 diagonal first, in the grid colour,
/// then the curve's pieces in the audio colour.
#[test]
fn the_picture_draws_the_diagonal_then_the_curve() {
    let layout = layout();
    let value = FaceValue {
        curves: vec![crate::face::FaceCurve {
            points: vec![[0.0, 0.0], [0.5, 0.5], [1.0, 0.7]],
            ..Default::default()
        }],
        ..FaceValue::default()
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    let picture = TransferPicture {
        unity: true,
        ..TransferPicture::default()
    };
    build(&layout, &value, &picture, true, &DARK, &mut out);
    assert_eq!(lines.len(), 3, "the diagonal and two pieces of curve");
    assert_eq!(lines[0].colour(), kudelma_ui::paint::packed(DARK.faces.grid));
    assert_eq!(
        lines[1].colour(),
        kudelma_ui::paint::packed(DARK.signal(kudelma_style::SignalRole::Audio))
    );
}

/// The plot is square, so one dB is as many px across as up and a 1:1
/// slope stands at 45 degrees; the width left over is shared as margins.
#[test]
fn the_plot_is_square_and_centred() {
    let layout = layout();
    assert!(
        (layout.plot.width - layout.plot.height).abs() < 1e-3,
        "{:?}",
        layout.plot
    );
    let left = layout.plot.x - layout.area.x;
    let right = layout.area.x + layout.area.width - (layout.plot.x + layout.plot.width);
    assert!((left - right).abs() < 1e-3, "{left} {right}");
}

/// A curve of the gain, as Duck's, has no 1:1 line: only the curve's
/// pieces are drawn.
#[test]
fn a_gain_curve_has_no_diagonal() {
    let layout = layout();
    let value = FaceValue {
        curves: vec![crate::face::FaceCurve {
            points: vec![[0.0, 1.0], [0.5, 1.0], [0.5, 0.0]],
            ..Default::default()
        }],
        ..FaceValue::default()
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    build(&layout, &value, &TransferPicture::default(), true, &DARK, &mut out);
    assert_eq!(lines.len(), 2, "two pieces of curve, no diagonal");
    let grid = kudelma_ui::paint::packed(DARK.faces.grid);
    assert!(lines.iter().all(|line| line.colour() != grid));
}

/// The axis's ends are written under the plot at its two edges where it
/// names nothing more (module-faces.md, The level form).
#[test]
fn the_ends_sit_under_the_plots_corners() {
    use crate::face::taps::Side;
    let layout = layout();
    let picture = TransferPicture {
        ends: ["\u{2212}60 dB".to_string(), "0 dB".to_string()],
        ..TransferPicture::default()
    };
    let labels = labels(&layout, &picture);
    let plot = layout.plot;
    let bottom = plot.y + plot.height;
    assert_eq!(labels.len(), 2);
    assert_eq!(
        (labels[0].0, labels[0].1.x, labels[0].2),
        ("\u{2212}60 dB", plot.x, Side::Start)
    );
    assert_eq!(
        (labels[1].0, labels[1].1.x, labels[1].2),
        ("0 dB", plot.x + plot.width, Side::End)
    );
    for (_, at, _) in &labels {
        assert!(at.y > bottom && at.y < layout.area.y + layout.area.height, "{at:?}");
    }
}

/// With an axis name, the ends move out beside the plot's corners where
/// the margins hold them, and the name stands under the plot's middle; in
/// a face with no margins the name is left out where it would touch them.
#[test]
fn an_axis_name_takes_the_room_under_the_plot() {
    use crate::face::taps::Side;
    let layout = layout();
    let picture = TransferPicture {
        ends: ["\u{2212}60 dB".to_string(), "0 dB".to_string()],
        across: "Sidechain".to_string(),
        ..TransferPicture::default()
    };
    let labels = labels(&layout, &picture);
    let plot = layout.plot;
    assert_eq!(labels.len(), 3);
    assert_eq!(labels[0].2, Side::End);
    assert!(labels[0].1.x < plot.x);
    assert_eq!(labels[1].2, Side::Start);
    assert!(labels[1].1.x > plot.x + plot.width);
    assert_eq!(
        (labels[2].0, labels[2].1.x, labels[2].2),
        ("Sidechain", plot.center_x(), Side::Centre)
    );
    assert!(labels[2].1.y > plot.y + plot.height);
    let mut narrow = layout;
    narrow.area = narrow.plot;
    narrow.plot.width = 60.0;
    let names = super::labels(&narrow, &picture);
    assert_eq!(names.len(), 2, "no room for the name: {names:?}");
}

/// The ends' labels stand under the plot clear of a handle on its floor:
/// their text's top is at least half a handle and `faces.handle.apart`
/// below the plot's bottom (module designer, 2026-12-21).
#[test]
fn the_ends_clear_a_handle_on_the_floor() {
    let layout = layout();
    let picture = TransferPicture {
        ends: ["\u{2212}60 dB".to_string(), "0 dB".to_string()],
        ..TransferPicture::default()
    };
    let size = crate::tile_text::LABEL_SIZE;
    let text_top = labels(&layout, &picture)[0].1.y - size * crate::face::LINE_HEIGHT * 0.5;
    let handle_bottom = layout.plot.y + layout.plot.height + crate::face::HANDLE_SIZE * 0.5;
    assert!(
        text_top - handle_bottom >= DARK.faces.handle.apart - 1e-3,
        "{text_top} {handle_bottom}"
    );
    assert!(text_top + size * crate::face::LINE_HEIGHT <= layout.area.y + layout.area.height + 1e-3);
}

/// The part of a curve between two places starts and ends on them, on the
/// line, and a span past the curve draws all of it.
#[test]
fn the_reach_is_cut_on_the_curve() {
    let curve = [[0.0, 0.0], [0.5, 0.5], [1.0, 0.5]];
    let part = between(&curve, [0.25, 0.75]);
    assert_eq!(part, [[0.25, 0.25], [0.5, 0.5], [0.75, 0.5]]);
    assert_eq!(between(&curve, [0.0, 1.0]), curve);
    assert!(between(&curve, [0.5, 0.5]).is_empty());
}

/// The part the sound uses is white, with its span on the floor, and the
/// handle is drawn over it.
#[test]
fn the_reach_is_white_and_under_the_handle() {
    let layout = layout();
    let value = FaceValue {
        curves: vec![crate::face::FaceCurve {
            points: vec![[0.0, 0.0], [0.5, 0.5], [1.0, 1.0]],
            ..Default::default()
        }],
        handles: vec![crate::face::HandlePlace {
            x: 0.65,
            y: 0.65,
            shown: true,
            lifted: false,
        }],
        picture: crate::face::FacePicture::Transfer(TransferPicture::default()),
        ..FaceValue::default()
    };
    let shapes = reach_marks(&layout, &value, [0.25, 0.75], true, &DARK);
    let white = kudelma_ui::paint::packed(DARK.faces.now);
    let handle = crate::face::handle_marks(&layout, &value, &DARK);
    assert_eq!(
        shapes.len(),
        3 + handle.len(),
        "two pieces of curve, the span, and the handle"
    );
    assert!(shapes[..3].iter().all(|shape| shape.fill() == white));
    assert!(
        shapes[3..].iter().all(|shape| shape.fill() != white),
        "the handle is drawn over the white"
    );
}

/// The module's words take the place of the axis's ends, at the left.
#[test]
fn a_signals_words_stand_at_the_left() {
    let layout = layout();
    let picture = TransferPicture {
        words: "Drive +12 dB, Overdrive".to_string(),
        ..TransferPicture::default()
    };
    let labels = labels(&layout, &picture);
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].0, "Drive +12 dB, Overdrive");
    assert!(labels[0].1.x < layout.plot.x);
}

/// Turns closer than the turn gap draw as one band, from the stretch's
/// lowest to its highest value, with no lines inside it; lines either side
/// of it stay lines, and a curve with turns far apart is all lines
/// (module-faces.md, The signal form).
#[test]
fn close_turns_are_one_band() {
    let gap = DARK.faces.curve.turn_gap;
    let zigzag: Vec<Point> = (0..12)
        .map(|i| {
            let x = i as f32 * gap * 0.5;
            let y = if (2..10).contains(&i) {
                [10.0, 30.0][i % 2]
            } else {
                20.0
            };
            Point::new(x, y)
        })
        .collect();
    let pieces = turn_pieces(&zigzag, gap);
    let bands: Vec<Rect> = pieces
        .iter()
        .filter_map(|piece| match piece {
            Piece::Band(rect) => Some(*rect),
            Piece::Line(..) => None,
        })
        .collect();
    assert_eq!(bands.len(), 1, "{pieces:?}");
    assert_eq!((bands[0].y, bands[0].height), (10.0, 20.0));
    assert!(matches!(pieces.first(), Some(Piece::Line(..))));
    assert!(matches!(pieces.last(), Some(Piece::Line(..))));
    let wide: Vec<Point> = zigzag.iter().map(|p| Point::new(p.x * 4.0, p.y)).collect();
    let lines = turn_pieces(&wide, gap);
    assert!(lines.iter().all(|piece| matches!(piece, Piece::Line(..))));
    assert_eq!(lines.len(), wide.len() - 1);
}
