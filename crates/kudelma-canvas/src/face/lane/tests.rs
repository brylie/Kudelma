use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_style::DARK;
use kudelma_ui::paint::packed;

/// Repeater's face, 14 by 5 units, with its row of words.
fn layout() -> FaceLayout {
    let grid = DARK.canvas.tile.grid;
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Lane,
        width: 14,
        height: 5,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(14.0 * grid, 5.0 * grid)),
        &view,
    )
}

/// A mark from `from` to `to`.
fn mark(look: LaneLook, from: f32, to: f32) -> LaneMark {
    LaneMark { look, from, to }
}

/// The marks of `live`, with nothing modulated.
fn drawn(live: &LaneLive) -> Vec<Shape> {
    marks(&layout(), &LanePicture::default(), live, true, &DARK)
}

/// How many shapes have `colour` as their fill.
fn filled(shapes: &[Shape], colour: Color) -> usize {
    shapes.iter().filter(|shape| shape.fill() == packed(colour)).count()
}

/// Two rows that do not touch, clear of the words under them.
#[test]
fn what_comes_in_stands_over_what_goes_out() {
    let layout = layout();
    let [upper, lower] = rows(&layout, LaneLayout::Two, &DARK);
    assert!(upper.y + upper.height < lower.y);
    assert!(lower.y + lower.height <= layout.readouts.unwrap().y + 0.01);
    let look = |look| {
        place(&mark(look, 0.0, 0.5), LaneLayout::Two, [upper, lower], &DARK)
            .unwrap()
            .y
    };
    assert_eq!(look(LaneLook::In), upper.y);
    assert_eq!(look(LaneLook::Next), upper.y);
    assert_eq!(look(LaneLook::Out), lower.y);
    assert_eq!(look(LaneLook::More), lower.y);
}

/// Both of a gate's handles stand on the lower row.
#[test]
fn the_handles_stand_on_the_lower_row() {
    let layout = layout();
    let [_, lower] = rows(&layout, LaneLayout::Two, &DARK);
    for y in [ROW_MIDDLE, ROW_MIDDLE + ROW_APART, ROW_MIDDLE - ROW_APART] {
        let at = layout.at(0.5, y).y;
        assert!(lower.y < at && at < lower.y + lower.height, "{y} is at {at}");
    }
}

/// A short gate still shows, one past the axis ends at its edge, and one
/// that starts past it is not drawn.
#[test]
fn a_mark_stays_on_the_axis() {
    let layout = layout();
    let rows = rows(&layout, LaneLayout::Two, &DARK);
    let at = |from, to| place(&mark(LaneLook::Out, from, to), LaneLayout::Two, rows, &DARK);
    assert_eq!(at(0.5, 0.5).unwrap().width, DARK.faces.lane.least);
    let long = at(0.5, 3.0).unwrap();
    assert!((long.x + long.width - layout.plot.x - layout.plot.width).abs() < 0.01);
    assert_eq!(at(1.0, 1.2), None);
}

/// Repeats too close to tell apart are one band, and repeats that touch
/// stay two.
#[test]
fn close_repeats_join() {
    let rows = rows(&layout(), LaneLayout::Two, &DARK);
    let repeats = |count: usize| LaneLive {
        marks: (0..count)
            .map(|n| mark(LaneLook::Out, n as f32 / count as f32, (n + 1) as f32 / count as f32))
            .collect(),
        ..LaneLive::default()
    };
    assert_eq!(outs(&repeats(200), LaneLayout::Two, rows, &DARK).len(), 1);
    let two = outs(&repeats(2), LaneLayout::Two, rows, &DARK);
    assert_eq!(two.len(), 2);
    assert!(two[0].x + two[0].width < two[1].x);
}

/// A narrow box that sounds is white, a wide one keeps its colour with a
/// white line in it, and nothing is white while nothing sounds.
#[test]
fn what_sounds_is_white() {
    let mut live = LaneLive {
        marks: vec![mark(LaneLook::Out, 0.0, 0.05), mark(LaneLook::Out, 0.2, 0.9)],
        ..LaneLive::default()
    };
    let white = |live: &LaneLive| {
        let shapes = drawn(live);
        let now = shapes.iter().filter(|shape| shape.fill() == packed(DARK.faces.now));
        now.map(|shape| shape.rect()[2]).collect::<Vec<_>>()
    };
    assert!(white(&live).is_empty());
    live.now = Some((0, 0.01));
    assert!((white(&live)[0] - 0.05 * layout().plot.width).abs() < 0.01);
    live.now = Some((1, 0.5));
    assert_eq!(white(&live), [DARK.faces.lane.now]);
    // Past the end of its box, the line waits there.
    live.now = Some((1, 4.0));
    assert_eq!(white(&live).len(), 1);
}

/// The wait and the gate expected next are dim lines, and more repeats fade.
#[test]
fn the_other_marks_have_their_looks() {
    let live = LaneLive {
        marks: vec![
            mark(LaneLook::In, 0.0, 0.2),
            mark(LaneLook::Next, 0.8, 0.9),
            mark(LaneLook::More, 0.5, 0.6),
        ],
        wait: Some([0.0, 0.3]),
        ..LaneLive::default()
    };
    let shapes = drawn(&live);
    assert_eq!(filled(&shapes, DARK.surfaces.text_dim), 2, "the wait and the pole");
    assert_eq!(filled(&shapes, DARK.roles.gate), 0, "the gate in is hollow");
    assert_eq!(shapes.len(), 2 + 2 + FADE_STEPS);
}

/// A cable on a handle's knob draws a dashed line in the assignment colour.
#[test]
fn a_moved_handle_is_dashed() {
    let picture = LanePicture {
        form: LaneLayout::Two,
        window: 1.0,
        live: vec![[0.5, ROW_MIDDLE]],
    };
    let shapes = marks(&layout(), &picture, &LaneLive::default(), false, &DARK);
    assert!(filled(&shapes, DARK.roles.assignment) > 1);
}

/// The measured length stands beside its box, in it where there is no room
/// beside, and nowhere when neither holds it.
#[test]
fn the_measured_length_finds_its_room() {
    let layout = layout();
    let words = |to: f32, next: Option<f32>| {
        let mut marks = vec![mark(LaneLook::In, 0.0, to)];
        marks.extend(next.map(|at| mark(LaneLook::Next, at, at + 0.02)));
        let live = LaneLive {
            marks,
            came: "In 84.0 ms".to_string(),
            ..LaneLive::default()
        };
        let words = upper_words(&layout, &live, &DARK);
        words
            .into_iter()
            .map(|(text, at)| (text.to_string(), at.x))
            .collect::<Vec<_>>()
    };
    let beside = words(0.1, None);
    assert!(beside[0].1 > layout.plot.x + 0.1 * layout.plot.width);
    let inside = words(0.95, None);
    assert_eq!(inside.len(), 1);
    assert!(inside[0].1 < layout.plot.x + 0.1 * layout.plot.width);
    let next = words(0.1, Some(0.15));
    assert_eq!(next.len(), 1, "only the word at the next gate");
    assert_eq!(next[0].0, NEXT);
    // A tenth of the axis is left after the next gate, too little for the
    // word, so it stands before it.
    let before = words(0.1, Some(0.91));
    let names: Vec<&str> = before.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(names, ["In 84.0 ms", NEXT]);
    let pole = layout.plot.x + 0.91 * layout.plot.width;
    let ends = |(text, x): &(String, f32)| x + text_width(text, LABEL_SIZE);
    assert!(ends(&before[0]) < before[1].1 && ends(&before[1]) < pole);
}

/// A handle at rest is in the gate colour and never white, which says that a
/// gate sounds now.
#[test]
fn a_quiet_handle_is_in_the_gates_colour() {
    let value = crate::FaceValue {
        picture: crate::FacePicture::Lane(LanePicture::default()),
        ..Default::default()
    };
    assert_eq!(value.line_colour(&DARK), DARK.roles.gate);
}

/// The box that fades starts with round corners, as the others have, and is
/// as high as they are after them.
#[test]
fn the_fading_box_starts_round() {
    let rect = Rect::new(Point::new(0.0, 0.0), Size::new(24.0, 20.0));
    let pieces: Vec<Shape> = fading(rect, DARK.roles.gate, &DARK).collect();
    let heights: Vec<f32> = pieces.iter().map(|piece| piece.rect()[3]).collect();
    assert!(heights[0] < heights[1], "{heights:?}");
    assert_eq!(heights[FADE_STEPS - 1], 20.0);
}

/// The white line has the well on both sides and stands over and under its
/// box, since white on a gate's yellow is hard to see.
#[test]
fn the_white_line_stands_clear_of_its_box() {
    let live = LaneLive {
        marks: vec![mark(LaneLook::Out, 0.1, 0.9)],
        now: Some((0, 0.5)),
        ..LaneLive::default()
    };
    let shapes = drawn(&live);
    let found = |colour: Color| {
        let at = shapes.iter().position(|shape| shape.fill() == packed(colour));
        let at = at.expect("a shape in the colour");
        (at, shapes[at].rect())
    };
    let (_, gate) = found(DARK.roles.gate);
    let (under, well) = found(DARK.surfaces.well);
    let (over, now) = found(DARK.faces.now);
    assert!(under < over, "the gap lies under the line");
    assert!(well[0] < now[0] && now[0] + now[2] < well[0] + well[2]);
    assert!(now[1] < gate[1] && gate[1] + gate[3] < now[1] + now[3]);
}

/// A gate that goes on past the axis's end is open there, and one that ends
/// on the axis is closed.
#[test]
fn a_gate_past_the_axis_is_open() {
    let covers = |to: f32| {
        let live = LaneLive {
            marks: vec![mark(LaneLook::In, 0.0, to)],
            ..LaneLive::default()
        };
        filled(&drawn(&live), DARK.surfaces.well)
    };
    assert_eq!(covers(0.5), 0);
    assert_eq!(covers(12.5), 1);
}

/// A repeat that did not go out shows only with the handle it holds.
#[test]
fn an_unplayed_gate_shows_with_its_handle() {
    let live = LaneLive {
        marks: vec![mark(LaneLook::Unplayed, 0.2, 0.3)],
        ..LaneLive::default()
    };
    let count = |handles: bool| marks(&layout(), &LanePicture::default(), &live, handles, &DARK).len();
    assert_eq!([count(false), count(true)], [0, 1]);
}

/// A modulated handle past the axis's end is an arrow there, so the
/// modulation never goes out of the picture. Two past it share one.
#[test]
fn a_moved_handle_past_the_end_is_an_arrow() {
    let layout = layout();
    let picture = LanePicture {
        form: LaneLayout::Two,
        window: 1.0,
        live: vec![[1.7, ROW_MIDDLE + ROW_APART], [2.5, ROW_MIDDLE - ROW_APART]],
    };
    let shapes = marks(&layout, &picture, &LaneLive::default(), false, &DARK);
    assert_eq!(filled(&shapes, DARK.roles.assignment), 2, "one arrow's two arms");
}

/// The ninth box, which stands for more, does not touch the eighth.
#[test]
fn the_fading_box_stands_apart() {
    let rows = rows(&layout(), LaneLayout::Two, &DARK);
    let live = LaneLive {
        marks: vec![mark(LaneLook::Out, 0.2, 0.4), mark(LaneLook::More, 0.4, 0.6)],
        ..LaneLive::default()
    };
    let last = outs(&live, LaneLayout::Two, rows, &DARK)[0];
    let more = place(&live.marks[1], LaneLayout::Two, rows, &DARK).unwrap();
    assert!(last.x + last.width < more.x);
}

/// One row fills the plot, and an event is a square with its middle where
/// the event is, also at the plot's end.
#[test]
fn one_row_fills_the_plot() {
    let layout = layout();
    let one = rows(&layout, LaneLayout::One, &DARK);
    assert_eq!(one, [layout.plot; 2]);
    let events = rows(&layout, LaneLayout::Events, &DARK);
    let at = |share| place(&mark(LaneLook::Out, share, share), LaneLayout::Events, events, &DARK).unwrap();
    let square = at(0.5);
    assert_eq!([square.width, square.height], [DARK.faces.lane.event; 2]);
    assert!((square.center_x() - layout.plot.center_x()).abs() < 0.01);
    assert!((square.center_y() - layout.plot.center_y()).abs() < 0.01);
    assert!((at(1.0).center_x() - layout.plot.x - layout.plot.width).abs() < 0.01);
}

/// The marks of `live` on a face of events.
fn events(live: &LaneLive) -> Vec<Shape> {
    let picture = LanePicture {
        form: LaneLayout::Events,
        ..LanePicture::default()
    };
    marks(&layout(), &picture, live, false, &DARK)
}

/// The line an event goes out on is in the gate's colour, the others are the
/// grid's, and now is one white line over the whole plot.
#[test]
fn an_event_goes_out_on_a_yellow_line() {
    let live = LaneLive {
        lines: vec![(0.25, false), (0.5, false), (0.75, true)],
        marks: vec![mark(LaneLook::In, 0.6, 0.6)],
        wait: Some([0.6, 0.75]),
        playhead: Some(0.7),
        ..LaneLive::default()
    };
    let shapes = events(&live);
    assert_eq!(filled(&shapes, DARK.faces.grid), 2);
    assert_eq!(filled(&shapes, DARK.roles.gate), 1);
    assert_eq!(filled(&shapes, DARK.faces.now), 1);
    assert_eq!(filled(&shapes, DARK.surfaces.text_dim), 1, "the wait");
}

/// The white line goes behind an event's square, so the square stays whole
/// while now is on it, both as it comes in and as it goes out.
#[test]
fn now_goes_behind_an_events_square() {
    for look in [LaneLook::In, LaneLook::Out] {
        let live = LaneLive {
            marks: vec![mark(look, 0.5, 0.5)],
            playhead: Some(0.5),
            ..LaneLive::default()
        };
        let shapes = events(&live);
        let side = DARK.faces.lane.event;
        let square = shapes.iter().rposition(|shape| (shape.rect()[2] - side).abs() < 0.01);
        let now = shapes.iter().position(|shape| shape.fill() == packed(DARK.faces.now));
        assert!(square.unwrap() > now.unwrap(), "{look:?}");
    }
}

/// An event that came in just before its line went out leaves one square, not
/// two that run into each other.
#[test]
fn a_square_covers_the_one_it_came_from() {
    let live = |came| LaneLive {
        marks: vec![mark(LaneLook::In, came, came), mark(LaneLook::Out, 0.5, 0.5)],
        ..LaneLive::default()
    };
    assert_eq!(events(&live(0.49)).len(), 1);
    assert_eq!(events(&live(0.3)).len(), 2);
}
