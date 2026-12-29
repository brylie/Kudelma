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

/// Draws `trace` in `area` with a row for each lane and line above it has.
fn draw(area: Rect, trace: &Trace, segments: &mut Vec<Segment>, fills: &mut Vec<Shape>) {
    let has = |wanted: fn(&PathLook) -> bool| trace.paths.iter().filter(|path| wanted(&path.look)).count();
    let archetype = crate::face::Archetype::TimeTrace {
        lanes: has(|look| matches!(look, PathLook::Lane(_))) as u8,
        above: has(|look| matches!(look, PathLook::Above(_))) > 0,
        scaled: false,
        alone: false,
    };
    geometry((area, archetype), trace, &DARK, segments, fills);
}

/// A lane takes the bottom of the area, under a gap, and the plot the rest;
/// with no lane the plot is the whole area.
#[test]
fn a_lane_sits_under_the_plot() {
    let t = &DARK.faces.trace;
    let Rows { plot, lanes, .. } = split(area(), 1, false, &DARK);
    let lane = lanes[0];
    assert_eq!(lane.height, t.lane);
    assert!((lane.y + lane.height - 80.0).abs() < 1e-4);
    assert!((plot.y + plot.height + t.lane_gap - lane.y).abs() < 1e-4);
    let bare = split(area(), 0, false, &DARK);
    assert_eq!((bare.plot, bare.lanes.len()), (area(), 0));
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
    draw(area(), &trace(), &mut segments, &mut fills);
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
    draw(area(), &t, &mut segments, &mut fills);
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
    draw(area(), &t, &mut segments, &mut fills);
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
        draw(area(), &trace, &mut segments, &mut fills);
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
    draw(area(), &t, &mut segments, &mut fills);
    let [x, _, w, _] = fills[0].rect();
    assert!((w - DARK.faces.trace.lane_min).abs() < 1e-3, "{w}");
    assert!(x + w <= area().x + area().width + 1e-3, "{x} + {w}");
}

/// Three gates alone, as Memory's.
const GATES: crate::face::Archetype = crate::face::Archetype::TimeTrace {
    lanes: 3,
    above: false,
    scaled: false,
    alone: true,
};

/// Gates alone share the height, each in a lane as wide as the area, and
/// light where they are high. The names have a column of their own. At the
/// Reduced step the output keeps its own place (module-faces.md, Gates alone).
#[test]
fn gates_alone_share_the_height() {
    let gate = |points: Vec<[f32; 2]>| TracePath {
        points,
        look: PathLook::Lane(SignalRole::Gate),
    };
    let mut t = Trace {
        paths: vec![
            gate(vec![[0.0, 0.0], [0.5, 1.0], [0.75, 0.0]]),
            gate(vec![[0.0, 0.0]]),
            gate(vec![[0.0, 1.0]]),
        ],
        now: vec![crate::trace::LineNow::default(); 3],
        ..Default::default()
    };
    let lanes = |t: &Trace| {
        let (mut segments, mut fills) = (Vec::new(), Vec::new());
        geometry((area(), GATES), t, &DARK, &mut segments, &mut fills);
        (segments.len(), fills)
    };
    let (bases, fills) = lanes(&t);
    assert_eq!((bases, fills.len()), (3, 2), "the second lane is empty");
    let lane = |i: usize| rows(area(), GATES, &DARK).lanes[i];
    assert_eq!([lane(0).x, lane(0).width], [0.0, 160.0]);
    assert_eq!(
        column(GATES),
        DARK.faces.trace.names,
        "the names' column is left of the area"
    );
    assert!((lane(2).center_y() - 80.0 * 5.0 / 6.0).abs() < 1e-3);
    let out = Shape::new(lane(2), 0.0, DARK.signal(SignalRole::Gate), Color::TRANSPARENT, 0.0);
    let quad = |shape: &Shape| (shape.rect(), shape.fill());
    assert_eq!(quad(&fills[1]), quad(&out));
    t.paths.drain(..2);
    let alone: Vec<_> = lanes(&t).1.iter().map(quad).collect();
    assert_eq!(alone, [quad(&out)], "Out alone, in its own place");
}

/// The layout of a trace with a scale and a lane, 12 by 6 grid units.
fn scaled() -> FaceLayout {
    with_rows(1, false, 120.0)
}

/// The layout of a trace with a scale and these rows, `height` px tall.
fn with_rows(lanes: u8, above: bool, height: f32) -> FaceLayout {
    FaceLayout::new(well(height), &face(lanes, above, true))
}

/// The well of a face 12 grid units wide and `height` px tall.
fn well(height: f32) -> Rect {
    Rect::new(Point::new(0.0, 0.0), Size::new(240.0, height))
}

/// A trace with these rows, and with a scale beside it or not.
fn face(lanes: u8, above: bool, scaled: bool) -> crate::FaceView {
    crate::FaceView {
        archetype: crate::face::Archetype::TimeTrace {
            lanes,
            above,
            scaled,
            alone: false,
        },
        width: 12,
        height: 6,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: true,
        bars_below: 0,
        name: String::new(),
    }
}

/// A snapshot's age moves no plot that has names beside it, as those stay
/// where they are. A plot with none makes room for the age.
#[test]
fn an_age_keeps_the_plot_beside_its_names() {
    let plot = |scaled: bool, aged: bool| FaceLayout::drawn(well(120.0), &face(1, false, scaled), true, aged).plot;
    assert_eq!(plot(true, true), plot(true, false));
    assert!(plot(false, true).height < plot(false, false).height);
}

/// The bottom of a trace's plot is over its lane.
#[test]
fn a_level_stays_over_the_lane() {
    let layout = scaled();
    let Rows { plot, lanes, .. } = split(layout.plot, 1, false, &DARK);
    let foot = point(&layout, [0.1, 0.0]);
    assert!((foot.y - (plot.y + plot.height)).abs() < 1e-4);
    assert!(foot.y < lanes[0].y);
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

/// A row over the plot and three lanes under it stand clear of the plot and
/// of each other, and fill the area to its foot.
#[test]
fn the_rows_stand_clear_of_each_other() {
    let t = &DARK.faces.trace;
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(200.0, 200.0));
    let Rows { above, plot, lanes } = split(area, 3, true, &DARK);
    let above = above.expect("a row above");
    assert_eq!((above.y, above.height), (0.0, t.above));
    assert!((plot.y - above.height - t.above_gap).abs() < 1e-4);
    let mut foot = plot.y + plot.height;
    assert_eq!(lanes.len(), 3);
    for lane in &lanes {
        assert!((lane.y - foot - t.named_gap).abs() < 1e-4);
        foot = lane.y + lane.height;
    }
    assert!((foot - 200.0).abs() < 1e-4);
}

/// The names of the rows stand beside them, in a wider column than a scale
/// alone has, and inside the face.
#[test]
fn the_rows_are_named_beside_them() {
    let layout = with_rows(3, true, 220.0);
    let picture = TimeTracePicture {
        above: Some("In".into()),
        lanes: vec!["Rising".into(), "Falling".into(), "Still".into()],
        ..TimeTracePicture::default()
    };
    let names = labels(&layout, &picture);
    assert_eq!(names.len(), 4);
    let plot = plot(layout.plot, layout.archetype);
    assert!(names[0].1.y < plot.y);
    assert!(names[1..].iter().all(|(_, at, _)| at.y > plot.y + plot.height));
    for (name, at, _) in names {
        let width = crate::scene::text_width(name, crate::tile_text::LABEL_SIZE);
        assert!(at.x - width > layout.well().x, "{name}");
    }
    assert!(layout.plot.x > scaled().plot.x);
}

/// Each lane is drawn in its own row, and the row above in its own.
#[test]
fn each_row_draws_its_own_path() {
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(200.0, 200.0));
    let gate = |high: f32| TracePath {
        points: vec![[0.0, high], [0.5, high]],
        look: PathLook::Lane(SignalRole::Gate),
    };
    let trace = Trace {
        paths: vec![
            gate(0.0),
            gate(1.0),
            TracePath {
                points: vec![[0.0, -1.0], [1.0, 1.0]],
                look: PathLook::Above(SignalRole::Modulation),
            },
        ],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    draw(area, &trace, &mut segments, &mut fills);
    let rows = split(area, 2, true, &DARK);
    assert_eq!(fills.len(), 1, "one gate is high");
    assert!((fills[0].rect()[1] - rows.lanes[1].y).abs() < 1e-4);
    let above = rows.above.expect("a row above");
    let (from, to) = segments.last().expect("the line above").ends();
    assert!((from.y - above.y - above.height).abs() < 1e-4 && (to.y - above.y).abs() < 1e-4);
}

/// A sound is filled from the plot's foot, paler than its line would be.
#[test]
fn a_sound_is_filled_from_the_foot() {
    let trace = Trace {
        paths: vec![TracePath {
            points: vec![[0.0, -1.0], [0.5, 0.0]],
            look: PathLook::Sound(SignalRole::Audio),
        }],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    draw(area(), &trace, &mut segments, &mut fills);
    let [_, y, w, h] = fills[0].rect();
    assert_eq!((y, w, h), (40.0, 80.0, 40.0));
    assert_eq!(
        fills[0].fill(),
        packed(DARK.face_fade(SignalRole::Audio, DARK.faces.trace.sound))
    );
}

/// The white dot stands on the end of its line, over it, whole inside the
/// well.
#[test]
fn the_dot_stands_at_now() {
    let trace = Trace {
        paths: vec![
            TracePath {
                points: vec![[1.0, 0.5]],
                look: PathLook::Now,
            },
            TracePath {
                points: vec![[0.0, 0.0], [1.0, 0.5]],
                look: PathLook::Bright(SignalRole::Phase),
            },
        ],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    draw(area(), &trace, &mut segments, &mut fills);
    let [.., line, dot] = &segments[..] else {
        panic!("a line and a dot");
    };
    let ((from, to), (_, end)) = (dot.ends(), line.ends());
    assert_eq!(from, to, "a dot has no length");
    assert_eq!(from, end, "on the line's end");
    assert_eq!(dot.width(), DARK.faces.trace.now);
    const { assert!(DARK.faces.trace.now * 0.5 <= crate::face::WELL_PADDING) };
}

/// The gap's words say its time, or why there is none.
#[test]
fn the_gap_says_its_time() {
    assert_eq!(Gap::Every("500 ms".to_string()).words(), "Gap 500 ms");
    assert_eq!(Gap::Measuring.words(), "Measuring");
    assert_eq!(Gap::Stopped.words(), "Stopped");
}

/// The plot keeps its place when the lines around it are not sent, as at the
/// Reduced step, so a level drawn on it still meets the trace.
#[test]
fn the_plot_keeps_its_place_without_the_other_lines() {
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(200.0, 200.0));
    let archetype = crate::face::Archetype::TimeTrace {
        lanes: 3,
        above: true,
        scaled: true,
        alone: false,
    };
    let trace = Trace {
        paths: vec![TracePath {
            points: vec![[0.0, 1.0], [1.0, 1.0]],
            look: PathLook::Bright(SignalRole::Modulation),
        }],
        ..Default::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    geometry((area, archetype), &trace, &DARK, &mut segments, &mut fills);
    let (from, _) = segments.last().expect("the line").ends();
    assert!((from.y - plot(area, archetype).y).abs() < 1e-4, "{from:?}");
}
