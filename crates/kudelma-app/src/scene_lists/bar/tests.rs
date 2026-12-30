//! Tests of a Scene's bar in the app (`docs/design/scene.md`, The bar on the
//! tile).

use crate::Message;
use crate::crossings::tests::steps;
use crate::scene_lists::tests::{keys_to, play, press, shown, state, turn, value, with_scene};
use crate::ui_test::Ui;
use accesskit::Role;
use kudelma_canvas::{ControlPart, ScenePart};
use kudelma_core::{ModuleId, ParamKey, input, output, param};
use kudelma_modules::{math::CONSTANT, ui::SCENE};
use kudelma_ui_core::{Key, Modifiers, Point};

/// The widget of From.
const FROM: usize = 1;
/// The widget of Position.
const BAR: usize = 2;
/// The widget of To.
const TO: usize = 3;

/// The values of From, Position, and To.
fn bar(ui: &Ui, scene: u32) -> [f32; 3] {
    [param!(SCENE, "from"), param!(SCENE, "position"), param!(SCENE, "to")].map(|key: ParamKey| value(ui, scene, key))
}

/// Why the control `widget` takes no edit, if it takes none.
fn refuses(ui: &Ui, scene: u32, widget: usize) -> Option<String> {
    ui.app().session.values.get(scene, widget)?.driven.clone()
}

/// Sets a control of the bar as one whole gesture.
fn set(ui: &mut Ui, scene: u32, widget: usize, position: f32) {
    ui.send(Message::Canvas(kudelma_canvas::CanvasEvent::SetControl {
        module: scene,
        widget,
        part: ControlPart::Main,
        position,
    }));
    ui.app_mut().close_slider_gesture();
    play(ui, 8);
}

/// A drag of the bar is one step, and undo puts back the place, the letter, and
/// the values, also of a control that was turned before it. Redo does the drag
/// again.
#[test]
fn a_drag_of_the_bar_is_one_step() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 8);
    ui.centre_on(scene);
    let before = steps(&ui);
    let was = (bar(&ui, scene), state(&ui, scene, target));
    assert_eq!(
        was,
        ([1.0, 1.0, 2.0], (0.8, 1.0)),
        "\"+\" has put the bar at the new scene"
    );
    let tile = ui.app().session.scene.module(scene).expect("the Scene's tile");
    let centre = tile.widget_bounds(BAR).expect("the bar").center();
    let start = ui.canvas().to_window(centre);
    let _ = ui.move_to(start);
    let _ = ui.press();
    for step in 1..=4 {
        let _ = ui.move_to(Point::new(start.x - 12.0 * step as f32, start.y));
        play(&mut ui, 4);
    }
    let _ = ui.release();
    play(&mut ui, 8);
    let held = (bar(&ui, scene), state(&ui, scene, target));
    let place = held.0[1];
    assert!(place > 0.05 && place < 0.95, "{place}");
    assert!((held.1.0 - (0.2 + 0.6 * place)).abs() < 1e-4, "{held:?}");
    assert_eq!(steps(&ui), before + 1);
    let hint = ui.app().undo_hint().expect("a step to undo");
    assert!(hint.contains("move Scene"), "{hint}");
    ui.send(Message::Undo);
    play(&mut ui, 8);
    assert_eq!((bar(&ui, scene), state(&ui, scene, target)), was);
    ui.send(Message::Redo);
    play(&mut ui, 8);
    let again = (bar(&ui, scene), state(&ui, scene, target));
    assert!(
        (again.0[1] - place).abs() < 1e-6 && (again.1.0 - held.1.0).abs() < 1e-4,
        "{again:?} {held:?}"
    );
}

/// Undo of a letter pressed with the bar between two scenes puts back the
/// place, both ends, and the values. The left end is "Now" after the press.
#[test]
fn undo_of_a_press_between_two_scenes_puts_the_bar_back() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 8);
    set(&mut ui, scene, BAR, 0.5);
    let was = (bar(&ui, scene), state(&ui, scene, target));
    assert_eq!(was.0, [1.0, 0.5, 2.0]);
    press(&mut ui, scene, ScenePart::Add);
    assert_eq!(bar(&ui, scene), [2.0, 1.0, 3.0], "\"+\" keeps the place as a scene");
    play(&mut ui, 8);
    assert!(
        (state(&ui, scene, target).0 - was.1.0).abs() < 1e-6,
        "and moves nothing"
    );
    ui.send(Message::Undo);
    play(&mut ui, 8);
    assert_eq!((bar(&ui, scene), state(&ui, scene, target)), was);
    // The third scene again, and a letter that is at neither end.
    ui.send(Message::Redo);
    play(&mut ui, 8);
    set(&mut ui, scene, BAR, 0.5);
    let was = (bar(&ui, scene), state(&ui, scene, target));
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 8);
    let there = state(&ui, scene, target);
    assert!((there.0 - 0.2).abs() < 1e-6 && there.1 == 0.0, "{there:?}");
    ui.send(Message::Undo);
    play(&mut ui, 8);
    let now = (bar(&ui, scene), state(&ui, scene, target));
    assert_eq!(now.0, was.0);
    assert!(
        (now.1.0 - was.1.0).abs() < 1e-6 && now.1.1 == was.1.1,
        "{now:?} {was:?}"
    );
}

/// The end that the bar is at takes no other scene, and between the ends
/// neither does. The other end leaves out the scene that is there.
#[test]
fn an_end_takes_a_scene_only_while_the_bar_is_at_the_other() {
    let (mut ui, scene, _) = with_scene();
    press(&mut ui, scene, ScenePart::Add);
    play(&mut ui, 8);
    assert_eq!(bar(&ui, scene), [2.0, 1.0, 3.0]);
    assert!(refuses(&ui, scene, TO).is_some() && refuses(&ui, scene, FROM).is_none());
    let before = steps(&ui);
    set(&mut ui, scene, TO, 1.0);
    set(&mut ui, scene, FROM, 3.0);
    set(&mut ui, scene, FROM, 0.0);
    assert_eq!(
        (bar(&ui, scene), steps(&ui)),
        ([2.0, 1.0, 3.0], before),
        "nothing of it is taken"
    );
    set(&mut ui, scene, FROM, 1.0);
    assert_eq!((bar(&ui, scene), steps(&ui)), ([1.0, 1.0, 3.0], before + 1));
    set(&mut ui, scene, BAR, 0.4);
    assert!(refuses(&ui, scene, TO).is_some() && refuses(&ui, scene, FROM).is_some());
    assert!(refuses(&ui, scene, BAR).is_none());
    assert_eq!(shown(&ui, scene).words(1000.0, 13.0), "0.40 from Scene A to Scene C");
}

/// With one scene the bar and To do nothing, and say what to do first.
#[test]
fn one_scene_has_no_bar_to_move() {
    let (mut ui, scene, target) = with_scene();
    ui.send(Message::SceneMenu {
        tile: scene,
        scene: 1,
        item: super::super::MenuPick::Remove,
    });
    play(&mut ui, 8);
    for widget in [BAR, TO] {
        assert_eq!(refuses(&ui, scene, widget).as_deref(), Some(super::ONE_SCENE));
    }
    let was = (bar(&ui, scene), state(&ui, scene, target), steps(&ui));
    set(&mut ui, scene, BAR, 0.5);
    assert_eq!((bar(&ui, scene), state(&ui, scene, target), steps(&ui)), was);
}

/// Gives the Scene's Position a cable from a Constant at `place`.
fn cable(ui: &mut Ui, scene: u32, place: f32) -> ModuleId {
    let c = &mut ui.app_mut().session.controller;
    let source = c.add_module(&CONSTANT).expect("a built-in module");
    c.set(source, param!(CONSTANT, "value"), place).unwrap();
    let to = (ModuleId(scene), input!(SCENE, "position"));
    c.connect_ports(source, output!(CONSTANT, "out"), to.0, to.1)
        .expect("a cable");
    ui.app_mut().commit();
    play(ui, 8);
    source
}

/// With a cable in Position a hand moves nothing. A letter pressed between two
/// scenes waits, and the words say what for.
#[test]
fn a_cable_holds_the_bar() {
    let (mut ui, scene, target) = with_scene();
    press(&mut ui, scene, ScenePart::Add);
    // From A to B again, with C at neither end.
    for letter in [0, 1] {
        press(&mut ui, scene, ScenePart::Letter(letter));
        play(&mut ui, 8);
    }
    assert_eq!(bar(&ui, scene), [1.0, 1.0, 2.0]);
    let _ = cable(&mut ui, scene, 0.4);
    let held = state(&ui, scene, target).0;
    assert!((held - 0.44).abs() < 1e-3, "{held}");
    assert_eq!(refuses(&ui, scene, BAR).as_deref(), Some(super::CABLED));
    let before = steps(&ui);
    set(&mut ui, scene, BAR, 0.9);
    assert_eq!((state(&ui, scene, target).0, steps(&ui)), (held, before));
    press(&mut ui, scene, ScenePart::Letter(2));
    let waits = "Scene C: waits for the bar to reach an end";
    assert_eq!(ui.app().alerts.status(), waits);
    play(&mut ui, 8);
    let list = shown(&ui, scene);
    assert_eq!(list.still.coming, Some(2));
    assert_eq!(list.words(1000.0, 13.0), waits);
    assert!(!list.enabled(ScenePart::Store) && list.enabled(ScenePart::Add));
    assert_eq!(state(&ui, scene, target).0, held, "no control moves");
    // The press is one step, though it has changed nothing in the patch yet.
    assert_eq!(steps(&ui), before + 1);
    let hint = ui.app().undo_hint().expect("a step to undo");
    assert!(hint.contains("change scene to C"), "{hint}");
    for (message, coming) in [(Message::Undo, None), (Message::Redo, Some(2))] {
        ui.send(message);
        play(&mut ui, 8);
        // Between the ends, the other one is what comes.
        let now = shown(&ui, scene).still.coming.filter(|&scene| scene == 2);
        assert_eq!(now, coming);
        assert_eq!(state(&ui, scene, target).0, held);
    }
}

/// The bar, From, and To work with the keys alone.
#[test]
fn the_keys_alone_move_the_bar() {
    let (mut ui, scene, target) = with_scene();
    press(&mut ui, scene, ScenePart::Add);
    turn(&mut ui, target, 1.0);
    press(&mut ui, scene, ScenePart::Store);
    play(&mut ui, 8);
    let none = Modifiers::NONE;
    keys_to(&mut ui, scene, FROM);
    let before = steps(&ui);
    ui.tap(Key::Up, none);
    ui.app_mut().close_slider_gesture();
    assert_eq!((bar(&ui, scene), steps(&ui)), ([1.0, 1.0, 3.0], before + 1));
    keys_to(&mut ui, scene, BAR);
    for _ in 0..3 {
        ui.tap(Key::Left, none);
        play(&mut ui, 4);
    }
    ui.app_mut().close_slider_gesture();
    let place = bar(&ui, scene)[1];
    assert!(place < 1.0 && place > 0.5, "{place}");
    assert_eq!(steps(&ui), before + 2);
    ui.typewrite("0");
    ui.tap(Key::Enter, none);
    play(&mut ui, 8);
    assert_eq!((bar(&ui, scene)[1], state(&ui, scene, target)), (0.0, (0.2, 0.0)));
    keys_to(&mut ui, scene, TO);
    ui.tap(Key::Enter, none);
    assert!(ui.app().a11y.list.is_some(), "the list is open");
    ui.tap(Key::Home, none);
    ui.tap(Key::Enter, none);
    assert_eq!(bar(&ui, scene), [1.0, 0.0, 2.0], "the first row is B: no Now, and no A");
}

/// A screen reader hears the place with both names, and the ends as lists. The
/// end that the bar is at is off, and a cabled bar is read-only.
#[test]
fn a_screen_reader_hears_the_place_and_both_names() {
    let (mut ui, scene, _) = with_scene();
    play(&mut ui, 8);
    set(&mut ui, scene, BAR, 0.4);
    ui.centre_on(scene);
    let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
    let [from, bar] = [FROM, BAR].map(|widget| ids.get(scene, widget).expect("an ID").clone());
    let tree = ui.a11y_tree();
    let slider = tree.node_by_id(&bar);
    assert_eq!((slider.role(), slider.name()), (Role::Slider, Some("Position")));
    assert_eq!(slider.description(), Some("0.40 from Scene A to Loud"));
    let end = tree.node_by_id(&from);
    assert_eq!((end.role(), end.value()), (Role::ComboBox, Some("A")));
    assert!(end.is_disabled() && !slider.is_disabled());
    ui.a11y_action(&bar, accesskit::Action::Increment);
    play(&mut ui, 8);
    assert!(super::super::tests::value(&ui, scene, param!(SCENE, "position")) > 0.4);
    let _ = cable(&mut ui, scene, 0.4);
    ui.centre_on(scene);
    let slider = ui.a11y_tree();
    assert!(slider.node_by_id(&bar).is_read_only());
}

/// With reduced motion the bar holds between the steps of a timed morph, and
/// follows a hand at once.
#[test]
fn with_reduced_motion_the_bar_steps_with_the_list() {
    let (mut ui, scene, _) = with_scene();
    let reduced = crate::settings::Message::ReducedMotion(crate::preferences::ReducedMotion::On);
    ui.send(Message::Preferences(reduced));
    play(&mut ui, 8);
    let place = |ui: &Ui| ui.app().session.values.get(scene, BAR).expect("the bar").position;
    set(&mut ui, scene, BAR, 0.8);
    assert!((place(&ui) - 0.8).abs() < 1e-6, "a hand");
    set(&mut ui, scene, BAR, 1.0);
    let c = &mut ui.app_mut().session.controller;
    c.set(ModuleId(scene), param!(SCENE, "unit"), 2.0).unwrap();
    c.set(ModuleId(scene), param!(SCENE, "morph"), 4.0).unwrap();
    play(&mut ui, 8);
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 8);
    let first = place(&ui);
    play(&mut ui, 30);
    assert!(bar(&ui, scene)[1] < first, "the bar itself goes on");
    assert_eq!(place(&ui), first, "held between the steps");
    ui.app_mut().clock.advance(std::time::Duration::from_secs(2));
    play(&mut ui, 750);
    assert!(place(&ui) < first - 0.2, "a step");
}

/// A move that the engine has not heard of when its step is recorded, as that
/// of a typed number, still gives a step with the values. So undo puts them
/// back, and redo sets them again, also those of a control that was turned.
#[test]
fn a_move_that_the_engine_has_not_heard_of_is_whole() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 8);
    for turned in [None, Some(0.5)] {
        if let Some(turned) = turned {
            turn(&mut ui, target, turned);
            play(&mut ui, 8);
        }
        for place in [0.5, 0.25, 0.0] {
            let was = (bar(&ui, scene), state(&ui, scene, target));
            // No audio between the move and the end of its step.
            set(&mut ui, scene, BAR, place);
            let moved = (bar(&ui, scene), state(&ui, scene, target));
            assert!((moved.1.0 - was.1.0).abs() > 0.05, "{was:?} {moved:?}");
            ui.send(Message::Undo);
            play(&mut ui, 8);
            assert_eq!((bar(&ui, scene), state(&ui, scene, target)), was, "undo of {place}");
            ui.send(Message::Redo);
            play(&mut ui, 8);
            let again = (bar(&ui, scene), state(&ui, scene, target));
            assert_eq!((again.0, again.1.1), (moved.0, moved.1.1), "redo of {place}");
            assert!((again.1.0 - moved.1.0).abs() < 1e-4, "{again:?} {moved:?}");
        }
        set(&mut ui, scene, BAR, 1.0);
    }
}

/// Undo of a move puts back what the end "Now" held then, also when a trigger
/// has given "Now" other values since.
#[test]
fn undo_of_a_move_puts_back_what_now_held() {
    let (mut ui, scene, target) = with_scene();
    press(&mut ui, scene, ScenePart::Add);
    play(&mut ui, 8);
    turn(&mut ui, target, 0.5);
    set(&mut ui, scene, BAR, 0.75);
    assert_eq!(bar(&ui, scene)[2], 0.0, "To is Now, and holds 0.5");
    set(&mut ui, scene, BAR, 0.25);
    let c = &mut ui.app_mut().session.controller;
    c.ask_scene(ModuleId(scene), 0).unwrap();
    play(&mut ui, 8);
    assert_eq!(bar(&ui, scene), [0.0, 1.0, 1.0], "From is Now, and holds another value");
    ui.send(Message::Undo);
    play(&mut ui, 8);
    assert_eq!(bar(&ui, scene), [2.0, 0.75, 0.0]);
    set(&mut ui, scene, BAR, 1.0);
    let back = state(&ui, scene, target).0;
    assert!((back - 0.5).abs() < 1e-6, "{back}");
}
