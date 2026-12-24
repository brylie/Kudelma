//! Tests for the pointer and the keys on a bars grid (panel-widgets.md,
//! Step grid, The bars layout, Pointer and Keyboard).

use super::*;
use crate::DataViews;
use crate::camera::Camera;
use crate::data_view::{GridCell, GridLaneView, GridLayout, LaneForm, bar_height};
use crate::scene::{HoverText, ModuleView, PanelView, WidgetView};
use std::collections::BTreeSet;

/// The tile's ID, and the grid's widget index on it.
const TILE: u32 = 1;
const GRID: usize = 0;

/// A tile with one bars grid of 32 places.
fn scene() -> Scene {
    let grid = GridView {
        layout: GridLayout::Bars { width: 22, height: 7 },
        lanes: vec![GridLaneView {
            label: "Partial".into(),
            form: LaneForm::Values,
        }],
        across: 32,
        steps: 32,
        larger: false,
        notes: crate::NoteSet::No,
        names: crate::data_view::LABEL_UNITS,
        scrolls: false,
        picker: false,
    };
    let widget = WidgetView {
        kind: WidgetViewKind::Grid(Box::new(grid)),
        x: 1,
        y: 1,
        label: String::new(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: false,
        level: false,
        joined: None,
    };
    let tile = ModuleView {
        size: None,
        unknown: false,
        voices: 1,
        id: TILE,
        title: "Bars".into(),
        hover: HoverText::default(),
        icon: None,
        position: Point::ORIGIN,
        inputs: vec![],
        outputs: vec![],
        panel: PanelView {
            width: 24,
            height: 10,
            widgets: vec![widget],
            ..PanelView::default()
        },
    };
    Scene::new(vec![tile], Vec::new())
}

/// The first 16 of the 32 levels in use, each at −30 dB.
fn views() -> DataViews {
    let gain = 10.0_f32.powf(-1.5);
    let mut views = DataViews::default();
    views.set(
        TILE,
        GRID,
        GridData {
            lanes: vec![vec![GridCell::new(false, bar_height(gain)); 16]],
            gains: vec![gain; 16],
            ..GridData::default()
        },
    );
    views
}

/// A state at zoom 1, so a screen point is the world point.
fn state() -> CanvasInput {
    CanvasInput {
        camera: Camera {
            origin: Point::ORIGIN,
            zoom: 1.0,
        },
        ..CanvasInput::default()
    }
}

/// The point over bar `step` at `height`.
fn at(canvas: &CanvasModel<'_>, step: usize, height: f32) -> Point {
    let (view, place, _) = canvas.grid_parts(TILE, GRID).unwrap();
    let own = view.cell_rect(place, 0, step);
    Point::new(own.center_x(), crate::data_view::bars::top_of(own, height))
}

/// Sends a pointer event at `at`, and gives the grid edits it made.
fn send(canvas: &CanvasModel<'_>, state: &mut CanvasInput, event: PointerEvent, at: Point) -> Vec<GridEdit> {
    let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
    let mut out = Reaction::default();
    canvas.handle(
        state,
        Some(&Event::Pointer(event)),
        Some(at),
        bounds,
        Instant::now(),
        &mut out,
    );
    out.events
        .into_iter()
        .filter_map(|event| match event {
            CanvasEvent::GridEdit { edit, .. } => Some(edit),
            _ => None,
        })
        .collect()
}

/// Moves to `at` and presses there.
fn press(canvas: &CanvasModel<'_>, state: &mut CanvasInput, at: Point) -> Vec<GridEdit> {
    send(canvas, state, PointerEvent::Moved, at);
    send(canvas, state, PointerEvent::Pressed(PointerButton::Left), at)
}

/// The one line in `edits`, from a bar and a height to a bar and a height.
fn line(edits: &[GridEdit]) -> ((usize, f32), (usize, f32)) {
    match edits {
        [GridEdit::Draw { lane: 0, from, to }] => (*from, *to),
        other => panic!("one line, not {other:?}"),
    }
}

/// The one bar `edits` set, and its height.
fn set(edits: &[GridEdit]) -> (usize, f32) {
    match edits {
        [GridEdit::Value { lane: 0, step, value }] => (*step, *value),
        other => panic!("one bar, not {other:?}"),
    }
}

/// True when two places on the bars are the same, but for rounding.
fn near((bar, height): (usize, f32), to: (usize, f32)) -> bool {
    bar == to.0 && (height - to.1).abs() < 1e-3
}

/// A plain press sets the bar to the pointer's height, and a fast drag is
/// one line from the last bar to the new one.
#[test]
fn a_press_sets_and_a_drag_draws() {
    let (scene, views, selected) = (scene(), views(), BTreeSet::new());
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    let pressed = press(&canvas, &mut state, at(&canvas, 0, 1.0));
    assert!(near(set(&pressed), (0, 1.0)), "{pressed:?}");
    let moved = send(&canvas, &mut state, PointerEvent::Moved, at(&canvas, 8, 1.0 / 3.0));
    let (from, to) = line(&moved);
    assert!(near(from, (0, 1.0)) && near(to, (8, 1.0 / 3.0)), "{from:?} to {to:?}");
}

/// A drag past the last bar in use reaches that bar on the line to the
/// pointer, and then draws nothing more, however the pointer moves there.
#[test]
fn nothing_is_drawn_past_the_last_bar() {
    let (scene, views, selected) = (scene(), views(), BTreeSet::new());
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    press(&canvas, &mut state, at(&canvas, 13, 1.0));
    let moved = send(&canvas, &mut state, PointerEvent::Moved, at(&canvas, 17, 0.0));
    let (_, to) = line(&moved);
    assert!(near(to, (15, 0.5)), "half of the way down at half of the way: {to:?}");
    for height in [1.0, 0.2] {
        let more = send(&canvas, &mut state, PointerEvent::Moved, at(&canvas, 20, height));
        assert_eq!(more, [], "the last bar stays");
    }
    let back = send(&canvas, &mut state, PointerEvent::Moved, at(&canvas, 15, 0.8));
    assert!(near(line(&back).1, (15, 0.8)), "and follows again under the pointer");
}

/// A place above the length takes no press.
#[test]
fn a_place_above_the_length_takes_no_press() {
    let (scene, views, selected) = (scene(), views(), BTreeSet::new());
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    assert_eq!(press(&canvas, &mut state(), at(&canvas, 16, 0.5)), []);
}

/// Shift at the press changes nothing yet, then moves that bar alone, ten
/// times finer than the grid's drag, and does not draw across.
#[test]
fn shift_changes_one_bar_a_little() {
    let (scene, views, selected) = (scene(), views(), BTreeSet::new());
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    state.modifiers.shift = true;
    let start = at(&canvas, 4, 0.9);
    assert_eq!(press(&canvas, &mut state, start), []);
    let to = Point::new(start.x + 60.0, start.y - 40.0);
    let fine = send(&canvas, &mut state, PointerEvent::Moved, to);
    let [
        GridEdit::Value {
            lane: 0,
            step: 4,
            value,
        },
    ] = fine[..]
    else {
        panic!("one bar's value, not {fine:?}");
    };
    assert!(value > 0.5 && value < 0.55, "{value}");
    // Shift let go in the middle: still that bar, and still fine.
    state.modifiers.shift = false;
    let to = Point::new(to.x, to.y - 40.0);
    let after = send(&canvas, &mut state, PointerEvent::Moved, to);
    let [
        GridEdit::Value {
            step: 4, value: next, ..
        },
    ] = after[..]
    else {
        panic!("one bar's value, not {after:?}");
    };
    assert!(next > value && next - value < 0.05, "{value} to {next}");
}

/// Alt changes nothing: the press draws as it does without it.
#[test]
fn alt_draws_as_a_plain_press_does() {
    let (scene, views, selected) = (scene(), views(), BTreeSet::new());
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    state.modifiers.alt = true;
    let pressed = press(&canvas, &mut state, at(&canvas, 2, 0.25));
    assert!(near(set(&pressed), (2, 0.25)), "{pressed:?}");
}

/// One step is one decibel, a fine one a tenth, and both stop at the ends.
#[test]
fn a_step_is_a_decibel() {
    assert!((arrow_by(false) * crate::BARS_DB - 1.0).abs() < 1e-5);
    assert!((arrow_by(true) * crate::BARS_DB - 0.1).abs() < 1e-5);
    assert_eq!(bar_step(1.0, true), 1.0);
    assert_eq!(bar_step(0.0, false), 0.0);
    assert_eq!(crate::bar_gain(bar_step(BAR_STEP, false)), 0.0, "the floor is silence");
}
