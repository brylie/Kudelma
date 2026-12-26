use super::*;
use crate::trace::TracePath;
use kudelma_style::{DARK, SignalRole};
use kudelma_ui::paint::packed;

/// A face's trace area, 160 by 80 world units at the origin.
fn area() -> Rect {
    Rect::new(Point::new(0.0, 0.0), Size::new(160.0, 80.0))
}

/// A trace with one path of each look.
fn trace() -> Trace {
    Trace {
        paths: vec![
            TracePath {
                points: vec![[0.0, -0.5], [0.5, 0.5], [1.0, 0.5]],
                look: PathLook::Faint(SignalRole::Modulation),
            },
            TracePath {
                points: vec![[0.0, 0.0], [1.0, 0.0]],
                look: PathLook::Bright(SignalRole::Modulation),
            },
            TracePath {
                points: vec![[0.0, 0.2], [1.0, 0.2]],
                look: PathLook::Threshold,
            },
            TracePath {
                points: vec![[0.0, -0.2], [1.0, -0.2]],
                look: PathLook::Edge,
            },
            TracePath {
                points: vec![[0.0, -0.2], [1.0, 0.2]],
                look: PathLook::Zone,
            },
            TracePath {
                points: vec![[0.0, -0.9], [1.0, 0.9]],
                look: PathLook::Span,
            },
            TracePath {
                points: vec![[0.0, 0.0], [1.0, 0.0]],
                look: PathLook::Zero,
            },
            TracePath {
                points: vec![[0.0, 0.0], [0.25, 1.0], [0.5, 1.0], [0.75, 0.0]],
                look: PathLook::Lane(SignalRole::Gate),
            },
        ],
        ..Default::default()
    }
}

/// A lane takes the bottom of the area, under a gap, and the plot the rest;
/// with no lane the plot is the whole area.
#[test]
fn a_lane_sits_under_the_plot() {
    let t = &DARK.faces.trace;
    let (plot, lane) = split(area(), true, &DARK);
    let lane = lane.expect("a lane");
    assert_eq!(lane.height, t.lane);
    assert!((lane.y + lane.height - 80.0).abs() < 1e-4);
    assert!((plot.y + plot.height + t.lane_gap - lane.y).abs() < 1e-4);
    assert_eq!(split(area(), false, &DARK), (area(), None));
}

/// Neighbouring high columns join into one lit run, which ends where the
/// next low column starts.
#[test]
fn high_columns_join_into_runs() {
    let points = [[0.0, 1.0], [0.25, 1.0], [0.5, 0.0], [0.75, 1.0]];
    assert_eq!(lit_runs(&points), vec![[0.0, 0.5], [0.75, 1.0]]);
    assert!(lit_runs(&[[0.0, 0.0], [0.5, 0.0]]).is_empty());
}

/// Every look draws: the lines, the zero line and the dashes as segments,
/// the zone, the span and the lit run as fills, in the colours the style
/// gives each.
#[test]
fn every_look_draws_in_its_colour() {
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    geometry(area(), &trace(), &DARK, &mut segments, &mut fills);
    let colours: Vec<[f32; 4]> = segments.iter().map(|s| s.colour()).collect();
    assert!(colours.contains(&packed(DARK.trace_faint(SignalRole::Modulation))));
    assert!(colours.contains(&packed(DARK.signal(SignalRole::Modulation))));
    assert!(colours.contains(&packed(DARK.roles.modulation_text)));
    assert!(colours.contains(&packed(DARK.faces.grid)));
    // The span, the zone, then one run from 0.25 to 0.75 of the width.
    assert_eq!(fills.len(), 3);
    // The threshold's dashes are drawn last, over the output's band.
    assert_eq!(colours.last(), Some(&packed(DARK.roles.modulation_text)));
}

/// A lit run is never narrower than `faces.trace.lane_min`, so a pulse
/// one sample long still shows.
#[test]
fn a_short_pulse_still_shows() {
    let t = Trace {
        paths: vec![TracePath {
            points: vec![[0.0, 0.0], [0.5, 1.0], [0.5001, 0.0]],
            look: PathLook::Lane(SignalRole::Gate),
        }],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    geometry(area(), &t, &DARK, &mut segments, &mut fills);
    assert_eq!(fills.len(), 1);
    assert!(fills[0].rect()[2] >= DARK.faces.trace.lane_min);
}

/// A held value repeats a point, which draws no segment of its own.
#[test]
fn a_repeated_point_draws_nothing() {
    let t = Trace {
        paths: vec![TracePath {
            points: vec![[0.0, 0.5], [0.0, 0.5], [1.0, 0.5]],
            look: PathLook::Bright(SignalRole::Modulation),
        }],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    geometry(area(), &t, &DARK, &mut segments, &mut fills);
    assert_eq!(segments.len(), 1);
}

/// A band edge nearer its threshold than `faces.trace.edge_clear` draws no
/// dashes, so the two do not read as hatching; one further off does.
#[test]
fn an_edge_close_to_its_threshold_draws_nothing() {
    let path = |y: f32, look| TracePath {
        points: vec![[0.0, y], [1.0, y]],
        look,
    };
    let edges = |offset: f32| {
        let trace = Trace {
            paths: vec![path(0.0, PathLook::Threshold), path(offset, PathLook::Edge)],
            ..Default::default()
        };
        let (mut segments, mut fills) = (Vec::new(), Vec::new());
        geometry(area(), &trace, &DARK, &mut segments, &mut fills);
        segments.len()
    };
    // The plot is 80 high, so 0.05 is 2 px off and 0.5 is 20 px.
    let near = edges(0.05);
    assert!(near > 0, "the threshold still draws");
    assert!(near < edges(0.5), "the near edge draws no dashes");
}

/// A short pulse at the lane's right end grows leftward to its minimum
/// width, so it stays inside the lane.
#[test]
fn a_short_pulse_at_the_end_stays_in_the_lane() {
    let t = Trace {
        paths: vec![TracePath {
            points: vec![[0.0, 0.0], [0.9999, 1.0]],
            look: PathLook::Lane(SignalRole::Gate),
        }],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    geometry(area(), &t, &DARK, &mut segments, &mut fills);
    let [x, _, w, _] = fills[0].rect();
    assert!((w - DARK.faces.trace.lane_min).abs() < 1e-3, "{w}");
    assert!(x + w <= area().x + area().width + 1e-3, "{x} + {w}");
}

/// The layout of a trace with a scale and a lane, 12 by 6 grid units.
fn scaled() -> FaceLayout {
    let face = crate::FaceView {
        archetype: crate::face::Archetype::TimeTrace {
            lane: true,
            scaled: true,
        },
        width: 12,
        height: 6,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: true,
        bars_below: 0,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(240.0, 120.0)), &face)
}

/// A handle at the bottom of a trace stands on the plot's foot, over the
/// lane, and a place is the same place back.
#[test]
fn the_bars_stay_over_the_lane() {
    let layout = scaled();
    let (plot, lane) = split(layout.plot, true, &DARK);
    let foot = point(&layout, [0.1, 0.0]);
    assert!((foot.y - (plot.y + plot.height)).abs() < 1e-4);
    assert!(foot.y < lane.expect("a lane").y);
    let top = point(&layout, [0.1, 1.0]);
    assert!((top.y - plot.y).abs() < 1e-4);
}

/// The names of the scale stand left of the plot, each at its height.
#[test]
fn the_scale_is_named_left_of_the_plot() {
    let layout = scaled();
    let picture = TimeTracePicture {
        scale: vec![("0".into(), 0.0), ("1".into(), 1.0)],
        ..TimeTracePicture::default()
    };
    let names = labels(&layout, &picture);
    assert_eq!(names.len(), 2);
    assert!(
        names
            .iter()
            .all(|(_, at, _)| at.x < layout.plot.x && at.x > layout.area.x)
    );
    assert!(names[1].1.y < names[0].1.y);
}

/// A modulated level is dashed in the assignment colour across the plot.
#[test]
fn a_moved_level_is_dashed_across_the_plot() {
    let layout = scaled();
    let mut lines = Vec::new();
    build(&layout, &TimeTracePicture::default(), &DARK, &mut lines);
    assert!(lines.is_empty(), "nothing moves");
    let picture = TimeTracePicture {
        live: vec![[1.0, 0.5]],
        ..TimeTracePicture::default()
    };
    build(&layout, &picture, &DARK, &mut lines);
    assert!(lines.len() > 3);
}

/// A span whose values gather in the middle is one box in the next, all
/// round one middle, so its middle has the most light.
#[test]
fn a_centred_span_is_brightest_in_its_middle() {
    let shapes: Vec<Shape> = middle(Point::new(0.0, 60.0), Point::new(100.0, 20.0), &DARK).collect();
    assert_eq!(shapes.len(), MIDDLE_STEPS);
    let heights: Vec<f32> = shapes.iter().map(|shape| shape.rect()[3]).collect();
    assert!(heights.windows(2).all(|pair| pair[0] > pair[1]), "{heights:?}");
    assert_eq!(heights[0], 40.0);
}
