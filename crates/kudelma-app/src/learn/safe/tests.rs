//! In learn mode a touch is safe, through the app and its window: nothing on
//! screen changes a value, by pointer, by keys, from a menu, or by a screen
//! reader, and each says why (midi-learn.md, Making a mapping).

use super::*;
use crate::a11y::tree::tile_id;
use crate::crossings::{input_tests as crossing, tests::with_matrix};
use crate::grid_edits::step_drag_tests as lanes;
use crate::ui_test::Ui;
use accesskit::Action;
use kudelma_core::{ModuleDescriptor, ModuleId};
use kudelma_modules::{env, eq, field, note, pattern, seq, test_modules, transport};
use kudelma_ui_core::{Key, Modifiers, Point, UiId};
use std::time::Duration;

/// A window on one module, module 1.
fn window(module: &ModuleDescriptor) -> Ui {
    let kind = module.kind();
    let text = format!(r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "{kind}")])"#);
    let mut ui = Ui::with_app(crate::tests::app_with_text(&text));
    // Room for a whole tall tile.
    ui.resize(1600.0, 1400.0);
    ui.centre_on(1);
    ui.zoom_canvas(1.0);
    let _ = ui.redraw();
    ui
}

/// Turns learn mode on.
fn learn(ui: &mut Ui) {
    ui.send(Message::Learn(crate::learn::Message::Toggle));
    let _ = ui.redraw();
}

/// How many steps Undo can take back: each change of the patch is one.
fn steps(ui: &Ui) -> usize {
    ui.app().session.edits.history.len()
}

/// A click at `at`.
fn click(ui: &mut Ui, at: Point) {
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
}

/// Does `act`, waits past a double-click, and gives the steps it made.
/// Clears the line first, so [`status`] is what `act` said.
fn made(ui: &mut Ui, act: impl FnOnce(&mut Ui)) -> usize {
    ui.app_mut().alerts.say(String::new());
    let before = steps(ui);
    act(ui);
    ui.wait(Duration::from_secs(2));
    let _ = ui.redraw();
    steps(ui) - before
}

/// What the status line says.
fn status(ui: &Ui) -> String {
    ui.app().ui_snapshot().status
}

/// `from`, 24 pixels to the right and up.
fn away(from: Point) -> Point {
    Point::new(from.x + 24.0, from.y - 24.0)
}

/// A place on the face of module 1 where a press takes a handle, in the window:
/// the middle of an EQ's dot or of a reticle, or a point on the Envelope's line,
/// which is not in the middle of its target. Ends with nothing in the hand.
fn handle(ui: &mut Ui) -> Point {
    let snapshot = ui.app().ui_snapshot();
    let mut widgets = snapshot.tile(1).expect("the tile").widgets.iter();
    let rect = widgets.find_map(|widget| widget.handles.iter().find(|rect| rect.width > 0.0));
    let rect = *rect.expect("a face with a handle");
    for down in [0.5_f32, 0.6, 0.7, 0.8, 0.9, 0.95] {
        let at = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height * down);
        let at = ui.canvas().to_window(at);
        click(ui, at);
        ui.wait(Duration::from_secs(2));
        if ui.app().a11y.handle.is_some() {
            // Another control takes the focus, so the next press moves it.
            ui.app_mut().a11y.request_control(None);
            let _ = ui.redraw();
            return at;
        }
    }
    panic!("no place takes a handle");
}

/// The first point of the first curve of module 1, in the window, and the slot
/// of the curve.
fn curve(ui: &mut Ui) -> (Point, usize) {
    let app = ui.app();
    let tile = app.session.scene.module(1).expect("the tile");
    let mut widgets = tile.panel.widgets.iter();
    let index = widgets
        .position(|w| matches!(w.kind, WidgetViewKind::Curve(_)))
        .expect("a curve");
    let bounds = tile.widget_bounds(index).expect("its place");
    let (module, slot, _) = app.curve_slot(1, index).expect("its slot");
    let first = app.shown_curve(module, slot).expect("its data").points()[0];
    let layout = kudelma_canvas::CurveLayout::new(bounds, &kudelma_style::DARK);
    let at = layout.to_world([first.x, first.y]);
    (ui.canvas().to_window(at), slot)
}

/// A drag and a double-click on a face's handle change nothing in learn mode,
/// and the line points to the knobs: on an EQ dot, the Envelope's line, and both
/// reticles. Out of the mode each is a step. A refused press moves no knob, so
/// the focus stays on the handle.
#[test]
fn a_face_handle_changes_nothing() {
    // Each with a parameter of its first handle, off its default, so that a
    // double-click has something to reset.
    let faces = [
        (&eq::EQ, "low_cut", 100.0),
        (&env::ENVELOPE, "delay", 0.2),
        (&pattern::ESCAPE_TIME, "x", 0.2),
        (&field::VORONOI, "x", 0.2),
    ];
    for (module, param, value) in faces {
        for learning in [false, true] {
            let what = format!("{}, learning: {learning}", module.name);
            let mut ui = window(module);
            let index = module.params.iter().position(|p| p.name == param).expect("a parameter");
            ui.app_mut().set_param(1, index, value);
            ui.app_mut().commit();
            let _ = ui.redraw();
            if learning {
                learn(&mut ui);
            }
            let at = handle(&mut ui);
            let double = made(&mut ui, |ui| {
                click(ui, at);
                click(ui, at);
            });
            assert_eq!(double == 0, learning, "a double-click on {what}");
            assert_eq!(status(&ui) == KNOBS_INSTEAD, learning, "{what}: {}", status(&ui));
            let at = handle(&mut ui);
            let dragged = made(&mut ui, |ui| drop(ui.drag(at, away(at), 6)));
            assert_eq!(dragged == 0, learning, "a drag on {what}");
            assert_eq!(status(&ui) == KNOBS_INSTEAD, learning, "{what}: {}", status(&ui));
            let spoken = ui.app().a11y.handle.expect("the handle has the focus").spoken;
            assert_eq!(spoken.is_none(), learning, "the focus on {what}");
            assert!(ui.app().session.learn.armed().is_none(), "a handle arms nothing");
        }
    }
}

/// A drag of an XY pad or a range changes nothing in learn mode, so the focus
/// stays on the whole control. Out of the mode it speaks through one value
/// (panel-widgets.md, What a drag of two values says).
#[test]
fn a_drag_of_two_values_changes_nothing() {
    for (module, param) in [
        (&kudelma_modules::ui::XY_PAD, "x"),
        (&kudelma_modules::rand::RANDOM, "low"),
    ] {
        for learning in [false, true] {
            let what = format!("{}, learning: {learning}", module.name);
            let mut ui = window(module);
            if learning {
                learn(&mut ui);
            }
            // The middle of the pad, and of the range's band.
            let at = ui.control(1, param);
            let dragged = made(&mut ui, |ui| drop(ui.drag(at, away(at), 6)));
            assert_eq!(dragged == 0, learning, "a drag on {what}");
            assert_eq!(ui.app().a11y.part.is_none(), learning, "the focus on {what}");
        }
    }
}

/// A click and a drag on a step change nothing in learn mode, and say why.
#[test]
fn a_press_on_a_step_changes_nothing() {
    for learning in [false, true] {
        let mut ui = window(&seq::LANES);
        if learning {
            learn(&mut ui);
        }
        let at = lanes::cell(&mut ui, ModuleId(1), 0, 0);
        assert_eq!(made(&mut ui, |ui| click(ui, at)) == 0, learning, "a click");
        assert_eq!(status(&ui) == SAFE_HINT, learning, "{}", status(&ui));
        assert_eq!(made(&mut ui, |ui| drop(ui.drag(at, away(at), 6))) == 0, learning);
        assert_eq!(status(&ui) == SAFE_HINT, learning, "{}", status(&ui));
    }
}

/// The keys still go into a grid, from step to step, and out, and those that
/// would change a step say why they do not.
#[test]
fn the_keys_move_in_a_grid_and_change_nothing() {
    let mut ui = window(&seq::LANES);
    learn(&mut ui);
    let grid = tile_id(1).with("grid").with("pattern");
    let cell = |step: u64| grid.clone().with("lane").with(0_u64).with(step);
    let on = |ui: &mut Ui, id: &UiId| {
        let _ = ui.redraw();
        assert_eq!(ui.a11y_tree().focused().ui_id(), Some(id));
    };
    ui.a11y_action(&grid, Action::Focus);
    let _ = ui.redraw();
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    on(&mut ui, &cell(0));
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    on(&mut ui, &cell(1));
    for key in [Key::Space, Key::Enter, Key::Delete, Key::Backspace] {
        let changed = made(&mut ui, |ui| drop(ui.tap(key, Modifiers::NONE)));
        assert_eq!((changed, status(&ui).as_str()), (0, SAFE_HINT), "{key:?}");
        on(&mut ui, &cell(1));
    }
    // Nothing was grabbed, so an arrow moves.
    assert_eq!(made(&mut ui, |ui| drop(ui.tap(Key::Right, Modifiers::NONE))), 0);
    on(&mut ui, &cell(2));
    let _ = ui.tap(Key::Tab, Modifiers::NONE);
    let _ = ui.redraw();
    let out = ui.a11y_tree().focused().ui_id().is_some_and(|id| !id.is_under(&grid));
    assert!(out, "Tab leaves the grid");
    assert!(ui.app().session.learn.is_on());
    // As the line says.
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    assert!(!ui.app().session.learn.is_on(), "Escape ends the mode");
}

/// A curve takes no point, no drag, and no key that changes it.
#[test]
fn a_curve_changes_nothing() {
    for learning in [false, true] {
        let mut ui = window(&test_modules::SEQUENCE);
        if learning {
            learn(&mut ui);
        }
        let (at, slot) = curve(&mut ui);
        let drawn = ui.app().shown_curve(ModuleId(1), slot);
        assert_eq!(made(&mut ui, |ui| drop(ui.drag(at, away(at), 6))) == 0, learning);
        assert_eq!(ui.app().shown_curve(ModuleId(1), slot) == drawn, learning, "the curve");
        assert_eq!(status(&ui) == SAFE_HINT, learning, "{}", status(&ui));
    }
    // A click on empty space, where it would add a point. The middle of the
    // plot is empty.
    let mut ui = window(&test_modules::SEQUENCE);
    learn(&mut ui);
    let empty = {
        let tile = ui.app().session.scene.module(1).expect("the tile");
        let mut widgets = tile.panel.widgets.iter();
        let index = widgets.position(|w| matches!(w.kind, WidgetViewKind::Curve(_)));
        tile.widget_bounds(index.expect("a curve")).expect("its place").center()
    };
    let at = ui.canvas().to_window(empty);
    assert_eq!(made(&mut ui, |ui| click(ui, at)), 0);
    assert_eq!(status(&ui), SAFE_HINT);
    ui.a11y_action(&tile_id(1).with("curve").with("shape"), Action::Focus);
    let _ = ui.redraw();
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    for key in [Key::Space, Key::Enter, Key::Delete, Key::Character('+')] {
        let changed = made(&mut ui, |ui| drop(ui.tap(key, Modifiers::NONE)));
        assert_eq!((changed, status(&ui).as_str()), (0, SAFE_HINT), "{key:?}");
    }
}

/// The items of a cell's menu that change it are off in learn mode, and say
/// why. The others act.
#[test]
fn a_menu_changes_nothing() {
    let off = |ui: &Ui, labels: &[&str]| {
        let menu = ui.app().menu_model().expect("the cell's menu");
        for label in labels {
            let item = menu.items.iter().find(|item| item.label == *label);
            let item = item.unwrap_or_else(|| panic!("no {label}"));
            assert!(item.message.is_none(), "{label} is off");
            assert_eq!(item.description.as_deref(), Some(SAFE_HINT), "{label}");
        }
        let help = menu.items.iter().find(|item| item.label == "Help");
        assert!(help.is_some_and(|item| item.message.is_some()), "Help acts");
    };
    let (mut ui, matrix) = with_matrix();
    learn(&mut ui);
    let at = crossing::cell(&mut ui, matrix, (1, 2), Point::ORIGIN);
    crossing::right_click(&mut ui, at);
    off(&ui, &[crate::crossings::SET_LEVEL, "Mute", crate::menus::RESET_CELL]);
    // A step that holds a value.
    let mut ui = window(&seq::LANES);
    learn(&mut ui);
    let at = lanes::cell(&mut ui, ModuleId(1), 0, 0);
    crossing::right_click(&mut ui, at);
    off(&ui, &[crate::menus::RESET_CELL]);
    learn(&mut ui);
    let menu = ui.app().menu_model();
    let reset = menu.and_then(|menu| {
        menu.items
            .into_iter()
            .find(|item| item.label == crate::menus::RESET_CELL)
    });
    assert!(
        reset.is_none_or(|item| item.message.is_some()),
        "it acts again after the mode"
    );
}

/// A screen reader changes no value either, on a handle, a knob, or a step,
/// and hears why.
#[test]
fn a_screen_reader_changes_nothing() {
    for (module, part, action) in [
        (&eq::EQ, tile_id(1).with("face").with("low_freq"), Action::Increment),
        (&eq::EQ, tile_id(1).with("param").with("low_freq"), Action::Increment),
        (
            &seq::LANES,
            tile_id(1)
                .with("grid")
                .with("pattern")
                .with("lane")
                .with(0_u64)
                .with(0_u64),
            Action::Click,
        ),
    ] {
        for learning in [false, true] {
            let mut ui = window(module);
            if learning {
                learn(&mut ui);
            }
            let changed = made(&mut ui, |ui| ui.a11y_action(&part, action));
            assert_eq!(changed == 0, learning, "{}, learning: {learning}", module.id);
            assert_eq!(status(&ui) == SAFE_HINT, learning, "{}: {}", module.id, status(&ui));
        }
    }
}

/// The "+" of a row of chords adds no step.
#[test]
fn the_plus_adds_no_step() {
    let mut ui = window(&note::CHORD_SEQUENCER);
    learn(&mut ui);
    let plus = tile_id(1).with("grid").with("chords").with("add");
    let changed = made(&mut ui, |ui| ui.a11y_action(&plus, Action::Click));
    assert_eq!((changed, status(&ui).as_str()), (0, SAFE_HINT));
}

/// Undo, Redo, and the transport work as always.
#[test]
fn undo_and_run_still_work() {
    let mut ui = window(&seq::LANES);
    let at = lanes::cell(&mut ui, ModuleId(1), 0, 0);
    let empty = lanes::step(&ui, ModuleId(1), 0, 0);
    assert_eq!(made(&mut ui, |ui| drop(ui.drag(at, away(at), 6))), 1);
    let drawn = lanes::step(&ui, ModuleId(1), 0, 0);
    learn(&mut ui);
    ui.send(Message::Undo);
    assert_eq!(lanes::step(&ui, ModuleId(1), 0, 0), empty);
    ui.send(Message::Redo);
    assert_eq!(lanes::step(&ui, ModuleId(1), 0, 0), drawn);

    let mut ui = window(&transport::TRANSPORT);
    learn(&mut ui);
    let running = |ui: &Ui| {
        let (id, index) = crate::transport_run(&ui.app().session.controller).expect("a Transport");
        ui.app().session.controller.graph().node(id).unwrap().params[index]
    };
    let before = running(&ui);
    let widget = ui.app().session.scene.module(1).unwrap().panel.widgets.len();
    let run = (0..widget).find(|&widget| ui.app().is_run(1, widget)).expect("Run");
    ui.send(Message::Canvas(CanvasEvent::SetControl {
        module: 1,
        widget: run,
        part: ControlPart::Main,
        position: 1.0 - before,
    }));
    assert_eq!(running(&ui), 1.0 - before, "Run on the tile");
    ui.send(Message::Canvas(CanvasEvent::ToggleRun));
    assert_eq!(running(&ui), before, "Space");
}

/// A chord's Root list edits the chord, so it opens nothing and picks nothing in
/// learn mode, by a click, by the keys, or by a screen reader.
#[test]
fn a_chord_list_changes_nothing() {
    use kudelma_modules::note::CHORD_SEQUENCER;
    /// An act on the list with this ID, at this place.
    type Act = fn(&mut Ui, &UiId, Point);
    let acts: [(&str, Act); 3] = [
        ("an arrow", |ui, list, _| {
            ui.a11y_action(list, Action::Focus);
            let _ = ui.redraw();
            let _ = ui.tap(Key::Down, Modifiers::NONE);
        }),
        ("a pick", |ui, _, at| {
            click(ui, at);
            let _ = ui.redraw();
            let _ = ui.tap(Key::Down, Modifiers::NONE);
            let _ = ui.tap(Key::Enter, Modifiers::NONE);
        }),
        ("a screen reader", |ui, list, _| {
            ui.a11y_action(list, Action::Increment);
        }),
    ];
    for (what, act) in acts {
        for learning in [false, true] {
            let mut ui = window(&CHORD_SEQUENCER);
            let app = ui.app();
            let tile = app.session.scene.module(1).expect("the tile");
            let mut widgets = tile.panel.widgets.iter();
            let root = widgets.position(|widget| widget.app_list().is_some_and(|list| list.edits));
            let root = root.expect("a list that edits");
            let list = tile_id(1).with("chord").with("root").with("chords");
            let at = tile.widget_bounds(root).expect("its place").center();
            let at = ui.canvas().to_window(at);
            if learning {
                learn(&mut ui);
            }
            let steps = made(&mut ui, |ui| act(ui, &list, at));
            assert_eq!(steps == 0, learning, "{what}, learning: {learning}");
            assert_eq!(status(&ui) == SAFE_HINT, learning, "{what}: {}", status(&ui));
            assert!(ui.app().session.learn.armed().is_none());
        }
    }
}

/// The letters of a Phrase Sequencer turn no phrase and add none in learn mode.
#[test]
fn a_phrase_s_letters_change_nothing() {
    use kudelma_canvas::LetterPart;
    for learning in [false, true] {
        let mut ui = window(&seq::PHRASE_SEQUENCER);
        let tile = ui.app().session.scene.module(1).expect("the tile");
        let mut widgets = tile.panel.widgets.iter();
        let letters = widgets.position(|widget| matches!(widget.kind, WidgetViewKind::Letters(_)));
        let widget = letters.expect("letters");
        if learning {
            learn(&mut ui);
        }
        let steps = made(&mut ui, |ui| {
            ui.send(Message::Canvas(CanvasEvent::LetterPressed {
                module: 1,
                widget,
                part: LetterPart::Add,
            }));
        });
        assert_eq!(steps == 0, learning, "learning: {learning}");
        assert_eq!(status(&ui) == SAFE_HINT, learning, "{}", status(&ui));
    }
}

/// A drag that is held when learn mode begins ends there. Moves during the mode
/// change nothing, and after it the held button moves nothing, so the value
/// never jumps by what the drag missed.
#[test]
fn a_held_drag_ends_when_the_mode_begins() {
    let mut knob = window(&eq::EQ);
    let place = knob.control(1, "low_freq");
    let mut face = window(&eq::EQ);
    let on_face = handle(&mut face);
    for (mut ui, at, what) in [(knob, place, "a knob"), (face, on_face, "a handle")] {
        let now = |ui: &Ui| {
            let graph = ui.app().session.controller.graph();
            graph.node(ModuleId(1)).expect("the module").params.to_vec()
        };
        let first = now(&ui);
        let before = steps(&ui);
        let _ = ui.move_to(at);
        let _ = ui.press();
        let _ = ui.move_to(away(at));
        let _ = ui.redraw();
        let dragged = now(&ui);
        assert_ne!(dragged, first, "{what} moves");
        learn(&mut ui);
        let _ = ui.move_to(away(away(at)));
        learn(&mut ui);
        let _ = ui.move_to(away(away(away(at))));
        let _ = ui.release();
        let _ = ui.redraw();
        assert_eq!(now(&ui), dragged, "{what} moved after learn mode began");
        assert_eq!(steps(&ui), before + 1, "{what}: one undo step");
    }
}

/// The same for the point of a curve.
#[test]
fn a_held_point_ends_when_the_mode_begins() {
    let mut ui = window(&test_modules::SEQUENCE);
    let (at, slot) = curve(&mut ui);
    let now = |ui: &Ui| {
        let shown = ui.app().shown_curve(ModuleId(1), slot).expect("its data");
        shown.points().to_vec()
    };
    let first = now(&ui);
    let to = |n: f32| Point::new(at.x, at.y - 8.0 * n);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.move_to(to(2.0));
    let _ = ui.redraw();
    let dragged = now(&ui);
    assert_ne!(dragged, first, "the point moves");
    learn(&mut ui);
    let _ = ui.move_to(to(4.0));
    learn(&mut ui);
    let _ = ui.move_to(to(5.0));
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(now(&ui), dragged);
}
