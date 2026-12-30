use super::*;
use kudelma_style::DARK;
use kudelma_ui::paint::packed;
use kudelma_ui_core::Size;

/// A face's plot, a square of 100 world units at the origin.
fn plot() -> Rect {
    Rect::new(Point::new(0.0, 0.0), Size::new(100.0, 100.0))
}

/// A face 240 px on each side.
fn layout() -> FaceLayout {
    let view = crate::face::FaceView {
        bars_below: 0,
        archetype: crate::face::Archetype::StateSpace {
            signal: SignalRole::Modulation,
            path: PathForm::Stairs,
            timed: false,
        },
        width: 12,
        height: 12,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(240.0, 240.0)), &view)
}

/// The path of `points` as segments.
fn drawn(points: &[[f32; 2]], form: PathForm) -> Vec<Segment> {
    let trace = Trace {
        points: points.to_vec(),
        ..Trace::default()
    };
    let mut segments = Vec::new();
    path(
        plot(),
        plot(),
        &trace,
        (SignalRole::Modulation, form),
        &DARK,
        &mut segments,
        &mut Vec::new(),
    );
    segments
}

/// A flow's path is a line that grows brighter to its newest piece, with
/// the white dot last, over its edge, at the newest point.
#[test]
fn a_path_brightens_to_the_white_dot() {
    let segments = drawn(&[[0.0, 0.0], [0.5, 0.0], [1.0, 1.0]], PathForm::Line);
    let [old, new, edge, dot] = segments.as_slice() else {
        panic!("two pieces and a dot with its edge, not {}", segments.len());
    };
    assert_ne!(old.colour(), new.colour());
    assert_eq!(new.colour(), packed(DARK.signal(SignalRole::Modulation)));
    assert_eq!(dot.colour(), packed(DARK.faces.now));
    assert_eq!(edge.colour(), packed(DARK.surfaces.face_well));
    assert!(edge.width() > dot.width());
    assert_eq!(dot.ends(), (Point::new(100.0, 0.0), Point::new(100.0, 0.0)));
}

/// A map's points are dots, none joined, and a held point is one dot.
#[test]
fn a_maps_points_are_never_joined() {
    let segments = drawn(&[[0.0, 0.0], [0.0, 0.0], [1.0, 1.0]], PathForm::Dots);
    assert_eq!(segments.len(), 2 + 2, "two dots, then the white dot and its edge");
    assert!(segments.iter().all(|s| s.ends().0 == s.ends().1));
}

/// Nothing to draw before the first point.
#[test]
fn no_points_draw_no_dot() {
    assert!(drawn(&[], PathForm::Line).is_empty());
}

/// A map's staircase goes level to the diagonal, then upright to the next
/// point; a held value adds nothing; and a reset, whose next point does not
/// follow from the last value, leaves a gap.
#[test]
fn a_staircase_turns_on_the_diagonal() {
    // Across from 0 to 1, up from -1 to 1: 0.25 becomes 0.75, then 0.5.
    let (first, second) = ([0.25, 0.5], [0.75, 0.0]);
    let steps = stairs(&[first, first, second, second]);
    assert_eq!(steps, vec![(0, [first, [0.75, 0.5], second])]);
    assert!(stairs(&[first, [0.1, 0.0]]).is_empty(), "a reset breaks it");
    assert!(stairs(&[first; 4]).is_empty(), "a settled value is one point");
    assert_eq!(drawn(&[first, second], PathForm::Stairs).len(), 2 + 2);
}

/// A map's newest four dots pass 3:1 against the well (WCAG 2.2, SC
/// 1.4.11), with the 16 steps Attractor shows, and its oldest keeps more of
/// the colour than the still shape under it.
#[test]
fn a_maps_newest_dots_stand_clear_of_the_well() {
    let state = &DARK.faces.state;
    let shade = |i: usize| {
        let share = state.oldest_dot + (1.0 - state.oldest_dot) * i as f32 / 15.0;
        DARK.face_fade(SignalRole::Modulation, share)
    };
    for i in 12..16 {
        let ratio = kudelma_style::measure::contrast_ratio(shade(i), DARK.surfaces.face_well);
        assert!(ratio >= 3.0, "dot {i}: {ratio}");
    }
    assert!(state.oldest_dot > state.shape);
}

/// A staircase is thinner than the bright rule it climbs, so the two can be
/// told apart in grey too; a path with no rule beside it keeps a curve's
/// width.
#[test]
fn a_staircase_is_thinner_than_its_rule() {
    let faces = &DARK.faces;
    let points = [[0.25, 0.5], [0.75, 0.2]];
    let widths = |form| drawn(&points, form).iter().map(Segment::width).collect::<Vec<_>>();
    assert_eq!(widths(PathForm::Stairs)[..2], [faces.state.stair_width; 2]);
    assert_eq!(widths(PathForm::Line)[0], faces.curve.width);
    assert!(faces.state.stair_width < faces.curve.width * 0.6);
}

/// A body draws its arms and joints over its path, and its bob, larger than
/// a point, over them.
#[test]
fn a_body_draws_its_arms_under_its_bob() {
    let trace = Trace {
        points: vec![[0.5, -1.0], [1.0, 0.0]],
        joints: vec![[0.5, 0.0], [0.75, 0.0], [1.0, 0.0]],
        ..Trace::default()
    };
    let mut segments = Vec::new();
    let look = (SignalRole::Modulation, PathForm::Line);
    path(plot(), plot(), &trace, look, &DARK, &mut segments, &mut Vec::new());
    assert_eq!(
        segments.len(),
        1 + 4 + 2,
        "the path, two arms and joints, the bob and its edge"
    );
    let arms = segments.iter().filter(|s| s.colour() == packed(DARK.surfaces.text_dim));
    assert_eq!(arms.count(), 4);
    let bob = segments.last().expect("the bob");
    assert_eq!(bob.width(), DARK.faces.state.bob);
    assert_eq!(bob.ends().0, Point::new(100.0, 50.0));
}

/// At the Reduced step a body stands still where it is held: one grey line
/// through its joints with a dot on the two that move. A face with no body
/// gets none.
#[test]
fn a_reduced_body_stands_where_it_is_held() {
    let layout = layout();
    let reduced = |held| {
        let picture = StatePicture {
            signal: SignalRole::Modulation,
            runs: Vec::new(),
            live: Vec::new(),
            held,
            marks: Vec::new(),
            moving: false,
            image: false,
        };
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let mut lists = Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        };
        build(&layout, &picture, false, &DARK, &mut lists);
        assert!(over.is_empty(), "no handle");
        lines
    };
    let lines = reduced(Some([[0.5, 0.5], [0.65, 0.7], [0.8, 0.9]]));
    assert_eq!(lines[0].ends().0, layout.at(0.5, 0.5));
    assert!(lines.iter().any(|line| line.ends().1 == layout.at(0.8, 0.9)));
    assert_eq!(lines[0].width(), DARK.faces.state.arm);
    assert!(reduced(None).is_empty());
}

/// A moving shape: its lit part is flat strips under the lines that keep its
/// area, its edges are weaker than the signal, and the dashed line is
/// grey.
#[test]
fn a_moving_shape_lights_its_cell_under_its_edges() {
    let corners = vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
    let run = |look, points: &[[f32; 2]]| ShapeRun {
        look,
        points: points.to_vec(),
    };
    let trace = Trace {
        runs: vec![
            run(ShapeLook::Lit, &corners),
            run(ShapeLook::Edge, &corners),
            run(ShapeLook::Shift, &[[0.0, 0.5], [1.0, 0.5]]),
        ],
        ..Trace::default()
    };
    let (mut segments, mut fills) = (Vec::new(), Vec::new());
    let look = (SignalRole::Modulation, PathForm::Point);
    path(plot(), plot(), &trace, look, &DARK, &mut segments, &mut fills);
    let square = [[25.0, 25.0], [75.0, 25.0], [75.0, 75.0], [25.0, 75.0]].map(|[x, y]| Point::new(x, y));
    let strips = lit_strips(&square, plot(), DARK.faces.state.strip);
    assert_eq!(fills.len(), strips.len());
    let lit: f32 = strips.iter().map(|strip| strip.width * strip.height).sum();
    let row = 50.0 * DARK.faces.state.strip;
    assert!((lit - 2_500.0 * OVERLAP).abs() <= 2.0 * row, "{lit} of 2500");
    let under = strips.windows(2).all(|pair| pair[0].y + pair[0].height > pair[1].y);
    assert!(under, "each strip reaches under the next");
    let weaker = packed(DARK.face_fade(SignalRole::Modulation, DARK.faces.state.edge));
    assert_eq!(segments.iter().filter(|s| s.colour() == weaker).count(), 3);
    let grey = packed(DARK.surfaces.text_dim);
    assert!(segments.iter().filter(|s| s.colour() == grey).count() > 3, "dashes");
}

/// A moving shape's edges pass 3:1 against the well (WCAG 2.2, SC 1.4.11),
/// as a player reads them, and stay weaker than its dots.
#[test]
fn a_moving_shapes_edges_stand_clear_of_the_well() {
    let ratio = |colour| kudelma_style::measure::contrast_ratio(colour, DARK.surfaces.face_well);
    let edges = ratio(DARK.face_fade(SignalRole::Modulation, DARK.faces.state.edge));
    let dots = ratio(DARK.signal(SignalRole::Modulation));
    assert!(edges >= 3.0, "{edges}");
    assert!(edges < dots * 0.6, "{edges} against {dots}");
}

/// An orbit's first steps grow fainter from the first, which is still clearly
/// dimmer than the white point: white alone means now. The edges lie under every
/// step.
#[test]
fn only_the_point_now_is_white() {
    let run = ShapeRun {
        look: ShapeLook::Orbit,
        points: vec![[0.2, 0.2], [0.4, 0.4], [0.6, 0.6]],
    };
    let mut lines = Vec::new();
    run_lines(
        &run,
        |[x, y]| Point::new(x, y),
        plot(),
        SignalRole::Modulation,
        &DARK,
        &mut lines,
    );
    let well = packed(DARK.surfaces.face_well);
    let colours: Vec<_> = lines.iter().map(Segment::colour).collect();
    let [first, second] = [1.0, 0.5].map(|shade| packed(DARK.orbit(shade)));
    assert_eq!(
        colours,
        [well, well, first, second, first, second],
        "edges, lines, dots"
    );
    assert_eq!(lines[4].ends().0, lines[4].ends().1, "a dot");
    let over = |colour| kudelma_style::measure::contrast_ratio(colour, DARK.surfaces.face_well);
    let (newest, now) = (over(DARK.orbit(1.0)), over(DARK.faces.now));
    assert!(newest < now * 0.65, "{newest} against {now}");
}

/// A wall that runs past the axis ends at the well's edge, which stands
/// inside the face's own.
#[test]
fn a_wall_ends_at_the_well() {
    let layout = layout();
    let picture = StatePicture {
        signal: SignalRole::Modulation,
        runs: vec![ShapeRun {
            look: ShapeLook::Wall,
            points: vec![[-1.0, 0.5], [2.0, 0.5]],
        }],
        live: Vec::new(),
        held: None,
        marks: Vec::new(),
        moving: false,
        image: false,
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut lists = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    build(&layout, &picture, true, &DARK, &mut lists);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].clip(), layout.well());
    assert!(layout.well().width < layout.area.width);
}
