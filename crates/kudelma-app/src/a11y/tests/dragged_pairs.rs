//! What a screen reader hears as a range or an XY pad is dragged: the slider
//! of the value that moves (panel-widgets.md, What a drag of two values says).

use crate::a11y::tree::tile_id;
use crate::ui_test::Ui;
use crate::ui_test::announced::Listener;
use kudelma_canvas::{ControlPart, WidgetViewKind};
use kudelma_core::{ModuleDescriptor, ModuleId};
use kudelma_modules::{rand::RANDOM, ui::XY_PAD};
use kudelma_ui_core::{Key, Modifiers, Point, UiId, Vector};

/// The two values of a widget: their parameters, each with the last word of
/// its slider's UI ID.
type Pair = [(&'static str, &'static str); 2];

/// Random's range.
const RANGE: Pair = [("low", "low"), ("high", "high")];

/// The XY pad's point.
const PAD: Pair = [("x", "x"), ("y", "y")];

/// The example patch at 100% with a module `d`, selected and in view.
fn with(d: &'static ModuleDescriptor) -> (Ui, u32) {
    let mut ui = Ui::open("subtractive.ron");
    let id = ui.app_mut().session.controller.add_module(d).unwrap().0;
    ui.app_mut().commit();
    ui.app_mut().session.selection = [id].into_iter().collect();
    ui.zoom_canvas(1.0);
    ui.centre_on(id);
    let _ = ui.redraw();
    (ui, id)
}

/// The place of parameter `name` in module `id`'s list.
fn index(ui: &Ui, id: u32, name: &str) -> usize {
    let node = ui.app().session.controller.graph().node(ModuleId(id));
    let params = node.expect("the module").descriptor.params;
    params
        .iter()
        .position(|param| param.name == name)
        .expect("the parameter")
}

/// Sets two parameters of module `id`.
fn set(ui: &mut Ui, id: u32, values: [(&str, f32); 2]) {
    for (name, value) in values {
        let index = index(ui, id, name);
        let controller = &mut ui.app_mut().session.controller;
        controller
            .set_param(ModuleId(id), index, value)
            .expect("the parameter is there");
    }
    ui.app_mut().commit();
    let _ = ui.redraw();
}

/// The UI ID of the slider for value `at` of the widget of `pair`.
fn slider(id: u32, pair: Pair, at: usize) -> UiId {
    tile_id(id).with("param").with(pair[0].0).with(pair[at].1)
}

/// The place on screen of the handle of value `at` of a range.
fn handle(ui: &mut Ui, id: u32, at: usize) -> Point {
    let rect = ui.control_bounds(id, RANGE[0].0);
    let tile = ui.app().session.scene.module(id).expect("the tile");
    let is_range = |kind: &WidgetViewKind| matches!(kind, WidgetViewKind::Range { .. });
    let widget = tile.panel.widgets.iter().position(|widget| is_range(&widget.kind));
    let widget = widget.expect("the range");
    let kind = tile.panel.widgets[widget].kind.clone();
    let shown = ui.app().ui_snapshot();
    let shown = shown.tiles.iter().find(|tile| tile.id == id).expect("the tile");
    let shown = &shown.widgets[widget];
    let (part, position) = match at {
        0 => (ControlPart::Main, shown.position),
        _ => (
            ControlPart::Second,
            shown.second.as_ref().expect("a high value").position,
        ),
    };
    let bounds = kudelma_canvas::part_bounds(&kind, rect, position, part, crate::canvas::canvas_style());
    let centre = bounds.expect("the handle").center();
    ui.canvas().to_window(centre)
}

/// Presses at `at`, moves in 6 steps of `step`, and lets go. Gives every
/// name the focus went to and every number that was heard.
fn drag(ui: &mut Ui, at: Point, step: Vector) -> (Vec<String>, Vec<String>) {
    let mut listener = Listener::starts(ui);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let (mut names, mut said) = listener.follows_drag(ui);
    for n in 1..=6_u8 {
        let n = f32::from(n);
        let _ = ui.move_to(Point::new(at.x + step.x * n, at.y + step.y * n));
        let (moved, heard) = listener.follows_drag(ui);
        names.extend(moved);
        said.extend(heard);
    }
    let _ = ui.release();
    let (moved, heard) = listener.follows_drag(ui);
    names.extend(moved);
    said.extend(heard);
    (names, said)
}

/// The part a screen reader is on.
fn heard(ui: &mut Ui) -> Option<UiId> {
    ui.a11y_tree().focused().ui_id().cloned()
}

/// Each handle of a range says its own name once and then its values.
#[test]
fn a_ranges_handle_says_its_own_value() {
    for (at, label) in [(0, "Low"), (1, "High")] {
        let (mut ui, id) = with(&RANDOM);
        set(&mut ui, id, [("low", -0.5), ("high", 0.5)]);
        let from = handle(&mut ui, id, at);
        let (names, said) = drag(&mut ui, from, Vector::new(4.0, 0.0));
        assert_eq!(names, [label]);
        assert!(said.len() >= 5, "{label}: {said:?}");
        assert!(said.iter().all(|line| line.starts_with(label)), "{said:?}");
        assert_eq!(heard(&mut ui), Some(slider(id, RANGE, at)));
    }
}

/// The band moves both ends: the low one is heard all along, and the high
/// one at the release.
#[test]
fn a_ranges_band_says_low_and_then_high() {
    let (mut ui, id) = with(&RANDOM);
    set(&mut ui, id, [("low", -0.5), ("high", 0.5)]);
    let [low, high] = [0, 1].map(|at| handle(&mut ui, id, at));
    let middle = Point::new(low.x.midpoint(high.x), low.y.midpoint(high.y));
    let (names, said) = drag(&mut ui, middle, Vector::new(3.0, 0.0));
    assert_eq!(names, ["Low", "High"]);
    assert!(
        said.len() >= 5 && said.iter().all(|line| line.starts_with("Low")),
        "{said:?}"
    );
}

/// Handles on one place say nothing of either until the first movement has
/// taken one.
#[test]
fn handles_on_one_place_say_the_one_that_is_taken() {
    for (step, label) in [(-4.0, "Low"), (4.0, "High")] {
        let (mut ui, id) = with(&RANDOM);
        set(&mut ui, id, [("low", 0.0), ("high", 0.0)]);
        let from = handle(&mut ui, id, 0);
        let (names, _) = drag(&mut ui, from, Vector::new(step, 0.0));
        assert_eq!(names.last().map(String::as_str), Some(label), "{names:?}");
        let other = if label == "Low" { "High" } else { "Low" };
        assert!(names.iter().all(|name| name != other), "{names:?}");
    }
}

/// An XY pad says X on a drag sideways and Y on one up, and both on a slant.
#[test]
fn a_pad_says_the_value_that_moves() {
    for (step, last) in [((5.0, 0.0), "X"), ((0.0, -5.0), "Y"), ((5.0, -5.0), "Y")] {
        let (mut ui, id) = with(&XY_PAD);
        let from = ui.control(id, "x");
        let (names, said) = drag(&mut ui, from, Vector::new(step.0, step.1));
        assert_eq!(names.first().map(String::as_str), Some("X"), "{names:?}");
        assert_eq!(names.last().map(String::as_str), Some(last), "{names:?}");
        assert!(names.len() <= 2, "the two do not take turns: {names:?}");
        assert!(said.len() >= 4, "{said:?}");
    }
}

/// The keys act on the whole control after a drag, so the first one brings a
/// reader back to it, and still moves the point.
#[test]
fn a_key_after_a_drag_goes_back_to_the_control() {
    let (mut ui, id) = with(&XY_PAD);
    let from = ui.control(id, "x");
    let _ = drag(&mut ui, from, Vector::new(3.0, 0.0));
    assert_eq!(heard(&mut ui), Some(slider(id, PAD, 0)));
    let number = |ui: &mut Ui| ui.a11y_tree().node_by_id(&slider(id, PAD, 0)).number();
    let before = number(&mut ui);
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(heard(&mut ui), Some(tile_id(id).with("param").with("x")));
    assert_ne!(number(&mut ui), before, "the arrow moves the point");
}
