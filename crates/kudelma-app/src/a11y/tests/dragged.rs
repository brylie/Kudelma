//! What a screen reader hears as a picture is dragged: the control whose
//! value the drag changes, as if its own knob were turned (module-faces.md,
//! What a drag says).

use crate::a11y::tree::tile_id;
use crate::ui_test::Ui;
use crate::ui_test::announced::Listener;
use kudelma_core::{ModuleDescriptor, ModuleId};
use kudelma_modules::{env::ENVELOPE, eq::EQ, field::VORONOI, pattern::ESCAPE_TIME};
use kudelma_ui_core::{Key, Modifiers, Point, UiId};

/// The middle band's place among EQ's handles.
const MID: usize = 2;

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

/// A place on screen where a press takes handle `handle` of module `id`: a
/// part of a line is not at the middle of its target, so the places down the
/// middle are tried, long enough apart to be no double-click.
fn grip(ui: &mut Ui, id: u32, handle: usize) -> Point {
    let tile = ui.app().ui_snapshot();
    let tile = tile.tiles.iter().find(|tile| tile.id == id).expect("the tile");
    let target = tile
        .widgets
        .iter()
        .find_map(|widget| widget.handles.get(handle))
        .copied()
        .expect("the handle");
    for down in [0.5_f32, 0.6, 0.7, 0.8, 0.9, 0.95] {
        let view = ui.canvas();
        let at = view.camera.to_screen(Point::new(
            target.x + target.width / 2.0,
            target.y + target.height * down,
        ));
        let at = Point::new(at.x + view.bounds.x, at.y + view.bounds.y);
        let _ = ui.move_to(at);
        let _ = ui.press();
        let _ = ui.release();
        ui.wait(std::time::Duration::from_secs(1));
        if ui.app().a11y.handle.map(|picked| picked.handle) == Some(handle) {
            // Another control takes the focus, so the next press moves it.
            ui.app_mut().a11y.request_control(None);
            let _ = ui.redraw();
            return at;
        }
    }
    panic!("no place takes handle {handle}");
}

/// The UI ID of the knob that sets `param` on module `id`.
fn knob(id: u32, param: &'static str) -> UiId {
    tile_id(id).with("param").with(param)
}

/// The value of `param` on module `id`, as its slider's number.
fn number(ui: &mut Ui, id: u32, param: &'static str) -> f64 {
    let node = knob(id, param);
    ui.a11y_tree().node_by_id(&node).number().expect("a number")
}

/// Drags handle `handle` of a new `d` in 6 steps of `step` pixels, and
/// checks that a reader hears the control of `param` by its own name
/// `label` alone, and every value it goes through.
fn drag_says(d: &'static ModuleDescriptor, handle: usize, step: (f32, f32), (param, label): (&'static str, &str)) {
    let (mut ui, id) = with(d);
    let at = grip(&mut ui, id, handle);
    let mut listener = Listener::starts(&mut ui);
    let _ = ui.press();
    let mut names = listener.follows_drag(&mut ui).0;
    let mut told = 0;
    for n in 1..=6_u8 {
        let n = f32::from(n);
        let before = number(&mut ui, id, param);
        let _ = ui.move_to(Point::new(at.x + step.0 * n, at.y + step.1 * n));
        let (moved, said) = listener.follows_drag(&mut ui);
        let after = number(&mut ui, id, param);
        assert_ne!(before, after, "{} {param}: the drag changes it", d.name);
        if moved.is_empty() && names.last().is_some_and(|name| name == label) {
            assert_eq!(said, [format!("{label} = {after}")], "{}", d.name);
            told += 1;
        }
        names.extend(moved);
    }
    let _ = ui.release();
    let (moved, _) = listener.follows_drag(&mut ui);
    assert!(moved.is_empty(), "{} {param}: nothing more to say: {moved:?}", d.name);
    assert_eq!(names.last().map(String::as_str), Some(label), "{} {param}", d.name);
    assert!(told >= 4, "{} {param}: said {told} times", d.name);
    assert!(
        names.iter().all(|name| !name.contains("handle")),
        "a control's own name: {names:?}"
    );
}

/// Each part of the Envelope's line says its own setting.
#[test]
fn the_envelopes_line_says_what_it_sets() {
    drag_says(&ENVELOPE, 1, (6.0, 0.0), ("attack", "Attack"));
    drag_says(&ENVELOPE, 3, (6.0, 0.0), ("decay", "Decay"));
    drag_says(&ENVELOPE, 4, (0.0, -4.0), ("sustain", "Sustain"));
    drag_says(&ENVELOPE, 5, (6.0, 0.0), ("release", "Release"));
}

/// With Loop on, a drag of the outline's lower edge moves the Sustain and says
/// it, at 100% zoom and at a larger one, and a press over the decay takes the
/// Decay.
#[test]
fn the_outlines_lower_edge_is_the_sustain() {
    for zoom in [1.0, 1.5] {
        let (mut ui, id) = with(&ENVELOPE);
        let looping = ENVELOPE.params.iter().position(|p| p.name == "loop").expect("a Loop");
        ui.app_mut().set_param(id, looping, 1.0);
        ui.app_mut().commit();
        ui.zoom_canvas(zoom);
        ui.centre_on(id);
        let _ = ui.redraw();
        let level = grip(&mut ui, id, 4);
        // A little right of the middle, where the decay is near its end.
        let edge = Point::new(level.x + 10.0, level.y + 5.0 * zoom);
        let (sustain, decay) = (number(&mut ui, id, "sustain"), number(&mut ui, id, "decay"));
        let _ = ui.drag(edge, Point::new(edge.x, edge.y - 20.0), 4);
        let _ = ui.redraw();
        assert!(number(&mut ui, id, "sustain") > sustain, "at {zoom}");
        assert_eq!(number(&mut ui, id, "decay"), decay, "at {zoom}");
        assert_eq!(ui.a11y_tree().focused().ui_id(), Some(&knob(id, "sustain")));
        ui.wait(std::time::Duration::from_secs(1));

        let at = grip(&mut ui, id, 3);
        let sustain = number(&mut ui, id, "sustain");
        let _ = ui.drag(
            Point::new(at.x, at.y - 3.0 * zoom),
            Point::new(at.x + 20.0, at.y - 3.0 * zoom),
            4,
        );
        let _ = ui.redraw();
        assert!(number(&mut ui, id, "decay") > decay, "at {zoom}");
        assert_eq!(number(&mut ui, id, "sustain"), sustain, "at {zoom}");
    }
}

/// An EQ dot says the frequency on a drag sideways, and the gain on one up.
#[test]
fn an_eq_dot_says_the_value_it_changes() {
    drag_says(&EQ, MID, (6.0, 0.0), ("mid_freq", "Mid freq"));
    drag_says(&EQ, MID, (0.0, -6.0), ("mid_gain", "Mid gain"));
}

/// Both reticles say X on a drag sideways, and Y on one up.
#[test]
fn a_reticle_says_the_value_it_changes() {
    for d in [&ESCAPE_TIME, &VORONOI] {
        drag_says(d, 0, (6.0, 0.0), ("x", "X"));
        drag_says(d, 0, (0.0, -6.0), ("y", "Y"));
    }
}

/// A slanting drag changes two values: one is heard all along, and the
/// other at the end.
#[test]
fn a_slanting_drag_says_both_values() {
    let (mut ui, id) = with(&EQ);
    let at = grip(&mut ui, id, MID);
    let mut listener = Listener::starts(&mut ui);
    let _ = ui.drag(at, Point::new(at.x + 30.0, at.y - 30.0), 1);
    let (names, _) = listener.follows_drag(&mut ui);
    assert_eq!(names.last().map(String::as_str), Some("Mid gain"), "{names:?}");
    let node = knob(id, "mid_gain");
    assert_eq!(ui.a11y_tree().focused().ui_id(), Some(&node));
}

/// The keys act on the handle after a drag, so the first one brings a reader
/// back to it.
#[test]
fn a_key_after_a_drag_goes_back_to_the_handle() {
    let (mut ui, id) = with(&ESCAPE_TIME);
    let at = grip(&mut ui, id, 0);
    let _ = ui.drag(at, Point::new(at.x + 12.0, at.y), 3);
    let _ = ui.redraw();
    let tree = |ui: &mut Ui| ui.a11y_tree().focused().ui_id().cloned();
    assert_eq!(tree(&mut ui), Some(knob(id, "x")));
    let before = ui
        .app()
        .session
        .controller
        .graph()
        .node(ModuleId(id))
        .unwrap()
        .params
        .clone();
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(tree(&mut ui), Some(tile_id(id).with("face").with("x")));
    let after = &ui.app().session.controller.graph().node(ModuleId(id)).unwrap().params;
    assert_ne!(&before, after, "the arrow moves the reticle");
}
