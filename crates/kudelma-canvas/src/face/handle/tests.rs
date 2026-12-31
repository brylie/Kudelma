use super::*;
use crate::face::HandlePlace;
use kudelma_ui::paint::packed;

/// The middle of the place a handle is at, where a press takes a dot.
pub(crate) fn centre(layout: &FaceLayout, place: HandlePlace) -> Point {
    layout.at(place.x, place.y)
}

/// The dots of EQ's face, as they are while a player is on them, with their
/// dashed lines.
pub(crate) fn lit_marks(layout: &FaceLayout, value: &FaceValue, style: &Style) -> Vec<Shape> {
    (0..value.handles.len())
        .filter_map(|index| Some((index, Grip::of(layout, value, index)?)))
        .flat_map(|(index, grip)| marks(layout, value, (index, &grip), true, (1.0, style)))
        .collect()
}

/// A part of a line through `points`, which ends where they do.
fn part(points: &[[f32; 2]]) -> Grip {
    let line: Vec<Point> = points.iter().map(|&[x, y]| Point::new(x, y)).collect();
    let end = *line.last().expect("a point");
    Grip::Part {
        line: if line.len() > 1 { line } else { Vec::new() },
        end,
    }
}

/// A reticle at `x` and `y` of a well 100 px on each side.
fn reticle_at(x: f32, y: f32) -> Grip {
    Grip::Reticle {
        at: Point::new(x, y),
        well: Rect::new(Point::ORIGIN, Size::new(100.0, 100.0)),
    }
}

/// A dot is solid with no edge, over a gap in the well's colour that reaches 2 px
/// past it all round. It is large and in the value colour while it is lit, and
/// otherwise small and in the colour of the picture's line.
#[test]
fn a_dot_is_solid_with_a_gap_and_no_edge() {
    let handle = &DARK.faces.handle;
    let line = DARK.surfaces.text_dim;
    let grip = Grip::Dot(Point::new(50.0, 50.0));
    for (lit, share, colour) in [(true, 1.0, DARK.roles.value), (false, handle.quiet, line)] {
        let [under, solid] = grip.marks(lit, line, 1.0, &DARK)[..] else {
            panic!("a gap and a solid part");
        };
        assert_eq!(solid.fill(), packed(colour));
        assert_eq!(under.fill(), packed(DARK.surfaces.face_well));
        assert_eq!([solid.border_width(), under.border_width()], [0.0, 0.0], "no edge");
        for (outer, inner) in under.rect()[2..].iter().zip(&solid.rect()[2..]) {
            assert!((inner - handle.size * share).abs() < 1e-4);
            assert!((outer - inner - 2.0 * handle.gap).abs() < 1e-4);
        }
    }
}

/// The glow lies outside the gap, so it covers neither the dot nor the gap, and
/// it stays inside the margin a face keeps round its dots. A part of a line and
/// a reticle have none.
#[test]
fn the_glow_lies_outside_the_gap_and_inside_the_face() {
    let handle = &DARK.faces.handle;
    let glow = Grip::Dot(Point::ORIGIN).glow(&DARK).expect("a dot glows");
    assert_eq!(glow.border_width(), handle.glow);
    assert_eq!(glow.border(), packed(DARK.handle_glow()));
    assert_eq!(glow.fill()[3], 0.0, "empty inside");
    assert!((glow.rect()[2] - handle.size - 2.0 * (handle.gap + handle.glow)).abs() < 1e-4);
    assert!(handle.size * 0.5 + handle.gap + handle.glow <= DARK.face_handle_margin());
    assert!(part(&[[0.0, 0.0], [9.0, 0.0]]).glow(&DARK).is_none());
    assert!(reticle_at(50.0, 50.0).glow(&DARK).is_none());
}

/// The focus ring follows the outline, as far outside it all round: a circle
/// round a dot and a rounded box round a reticle. The ring of a part is a line
/// that follows it, wider than the part and its gap by the ring on each side.
#[test]
fn the_focus_ring_follows_the_outline() {
    let focus = &DARK.chrome.focus;
    let reach = focus.gap + focus.width;
    for (grip, is_round) in [(Grip::Dot(Point::ORIGIN), true), (reticle_at(50.0, 50.0), false)] {
        let shape = grip.outline(&DARK).expect("an outline");
        let ring = shape.ring(reach);
        assert!((ring.rect.width - shape.rect.width - 2.0 * reach).abs() < 1e-4);
        assert!((ring.radius - shape.radius - reach).abs() < 1e-4);
        assert_eq!((ring.radius - ring.rect.width * 0.5).abs() < 1e-4, is_round);
    }
    let line = part(&[[0.0, 0.0], [40.0, 0.0]]);
    assert!(line.outline(&DARK).is_none());
    let ring = line.ringed(focus.width, &DARK);
    assert_eq!(ring.len(), 1);
    assert_eq!(ring[0].fill(), packed(DARK.roles.focus));
    let handle = &DARK.faces.handle;
    assert!((ring[0].rect()[3] - handle.part - 2.0 * (handle.gap + focus.width)).abs() < 1e-4);
}

/// A press takes a part of the line from up to 12 px away, by its distance to
/// the line itself and not to the corners. A part of no length takes none
/// (module-faces.md, The contour form).
#[test]
fn a_press_near_a_line_takes_its_nearest_part() {
    let (rise, fall) = (part(&[[0.0, 100.0], [100.0, 0.0]]), part(&[[100.0, 0.0], [200.0, 0.0]]));
    let far = |grip: &Grip, x: f32, y: f32| grip.distance(Point::new(x, y));
    assert!(far(&rise, 50.0, 50.0).expect("on it") < 1e-3);
    assert_eq!(far(&fall, 150.0, 12.0), Some(12.0), "at the end of its reach");
    assert_eq!(far(&fall, 150.0, 12.1), None);
    let near = Point::new(104.0, 6.0);
    assert!(rise.distance(near) > fall.distance(near), "the fall is nearer");
    let corner = Point::new(100.0, 0.0);
    assert_eq!(rise.distance(corner), fall.distance(corner), "both end there");
    assert_eq!(part(&[[50.0, 50.0]]).distance(Point::new(50.0, 50.0)), None);
}

/// A press on a steep fall as it is drawn takes the fall, also where it is well
/// below the line at its own place across. Beside the line it takes the level
/// (module-faces.md, The part that repeats).
#[test]
fn a_press_on_a_steep_fall_takes_the_fall() {
    let line = vec![Point::new(20.0, 0.0), Point::new(24.0, 80.0)];
    let fall = part(&[[20.0, 0.0], [24.0, 80.0]]);
    let level = Grip::Level {
        line: vec![Point::new(0.0, 80.0), Point::new(24.0, 80.0)],
        fall: line,
        end: Point::new(24.0, 80.0),
    };
    let far = |x: f32| {
        let at = Point::new(x, 72.0);
        (
            fall.distance(at).expect("near the fall"),
            level.distance(at).expect("near the level"),
        )
    };
    // The line is at 23.6 there, and 22.9 is 14 px under it.
    let (on, other) = far(22.9);
    assert!(on < other, "on the line: {on} and {other}");
    let (beside, level) = far(21.0);
    assert!(level <= beside, "beside the line: {beside} and {level}");
}

/// The lower level of a part that repeats is taken from up to 12 px away under
/// the fall that ends there, between the outline's sides, so also from the
/// outline's own lower edge. Over the fall, and on it, a press takes the fall.
/// Where the two meet, the level is the later and takes it (module-faces.md, The
/// part that repeats).
#[test]
fn a_press_under_the_fall_takes_the_level() {
    let fall = part(&[[0.0, 0.0], [50.0, 60.0], [100.0, 80.0], [200.0, 80.0]]);
    let Grip::Part { line, .. } = fall.clone() else {
        panic!("a part");
    };
    let level = Grip::Level {
        line: vec![Point::new(0.0, 80.0), Point::new(200.0, 80.0)],
        fall: line,
        end: Point::new(100.0, 80.0),
    };
    // The later of two that are as near takes a press.
    let takes_level = |x: f32, y: f32| {
        let at = Point::new(x, y);
        match (fall.distance(at), level.distance(at)) {
            (Some(fall), Some(level)) => level <= fall,
            (fall, level) => fall.is_none() && level.is_some(),
        }
    };
    let gap = DARK.faces.contour.repeat_gap;
    for (x, y) in [
        (20.0, 80.0 + gap),
        (150.0, 80.0 + gap),
        (150.0, 92.0),
        (60.0, 72.0),
        (150.0, 80.0),
    ] {
        assert!(takes_level(x, y), "the level at {x}, {y}");
    }
    for (x, y) in [(75.0, 70.0), (75.0, 66.0), (75.0, 60.0), (30.0, 40.0)] {
        assert!(!takes_level(x, y), "the fall at {x}, {y}");
    }
    let far = |x: f32, y: f32| level.distance(Point::new(x, y));
    assert_eq!(
        (far(100.0, 92.1), far(205.1, 82.0), far(-5.1, 82.0)),
        (None, None, None)
    );
}

/// The level is a plain orange line while it is lit, with no gap to cut the end
/// of the fall off, and nothing at rest.
#[test]
fn a_level_shows_only_while_it_is_lit() {
    let level = Grip::Level {
        line: vec![Point::new(0.0, 80.0), Point::new(200.0, 80.0)],
        fall: Vec::new(),
        end: Point::new(100.0, 80.0),
    };
    assert!(level.marks(false, DARK.surfaces.text, 1.0, &DARK).is_empty());
    let [line] = level.marks(true, DARK.surfaces.text, 1.0, &DARK)[..] else {
        panic!("one line");
    };
    assert_eq!(line.fill(), packed(DARK.roles.value));
}

/// A part shows nothing of its own at rest, as the line is there. While it is
/// lit it is a thick orange line over a gap, and one of no length is an upright
/// mark at its place, so the keys can show which one they chose.
#[test]
fn a_part_of_no_length_has_an_upright_mark() {
    let handle = &DARK.faces.handle;
    let line = part(&[[0.0, 0.0], [40.0, 0.0]]);
    assert!(line.marks(false, DARK.surfaces.text, 1.0, &DARK).is_empty());
    let [under, over] = line.marks(true, DARK.surfaces.text, 1.0, &DARK)[..] else {
        panic!("a gap and the part");
    };
    assert_eq!(
        [under.fill(), over.fill()],
        [DARK.surfaces.face_well, DARK.roles.value].map(packed)
    );
    assert!((over.rect()[3] - handle.part).abs() < 1e-4);
    assert!((under.rect()[3] - handle.part - 2.0 * handle.gap).abs() < 1e-4);

    let none = part(&[[30.0, 50.0]]);
    let mark = none.bounds();
    assert_eq!(mark.center(), Point::new(30.0, 50.0));
    assert!((mark.height - handle.upright - handle.part).abs() < 1e-4);
    assert!(mark.width < mark.height);
    assert_eq!(none.marks(true, DARK.surfaces.text, 1.0, &DARK).len(), 2);
}

/// A reticle's every line has an edge in the well's colour under it, so it shows
/// over a bright image. The well cuts one at its corner. Far out its lines keep
/// their least width on the screen (module-faces.md, The reticle).
#[test]
fn a_reticle_keeps_its_edge_and_stays_in_the_well() {
    let look = &DARK.faces.reticle;
    let well = packed(DARK.surfaces.face_well);
    let ink = packed(DARK.surfaces.text);
    let drawn = |grip: &Grip, px: f32| grip.marks(false, DARK.roles.value, px, &DARK);
    let whole = drawn(&reticle_at(50.0, 50.0), 1.0);
    let of = |shapes: &[Shape], colour| shapes.iter().filter(|shape| shape.fill() == colour).count();
    assert_eq!([of(&whole, well), of(&whole, ink)], [4 * (ARC_PIECES + 1); 2]);
    assert!(whole.iter().rposition(|shape| shape.fill() == well) < whole.iter().position(|shape| shape.fill() == ink));
    let corner = drawn(&reticle_at(0.0, 0.0), 1.0);
    assert!(!corner.is_empty() && corner.len() < whole.len() / 2, "{}", corner.len());
    let thin = |shapes: &[Shape]| {
        let lines = shapes.iter().filter(|shape| shape.fill() == ink);
        lines.map(|shape| shape.rect()[3]).fold(f32::INFINITY, f32::min)
    };
    assert!((thin(&whole) - look.width).abs() < 1e-4);
    assert!((thin(&drawn(&reticle_at(50.0, 50.0), 4.0)) - 4.0 * look.least).abs() < 1e-4);
    assert!(reticle_at(50.0, 50.0).target().width >= 24.0);
}
