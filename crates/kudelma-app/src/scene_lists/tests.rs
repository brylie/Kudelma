//! Tests of the Scene list in the app (`docs/design/scene.md`).

use super::MenuPick;
use crate::Message;
use crate::a11y::tree::Piece;
use crate::crossings::input_tests::{pick, right_click};
use crate::crossings::tests::steps;
use crate::ui_test::Ui;
use accesskit::Role;
use kudelma_canvas::{CanvasEvent, SceneAction, SceneListValue, ScenePart, SceneTrack};
use kudelma_core::{ModuleId, ParamKey, SceneCurve, input, output, param};
use kudelma_modules::{filter::SVF, math::CONSTANT, osc::OSCILLATOR, ui::SCENE};
use kudelma_ui_core::{Key, Modifiers, Point};

/// The list's widget on a Scene.
pub(super) const LIST: usize = 0;

/// A window on `sine.ron` with a Constant at 0.2, and a Scene with its value in
/// A, of 0.2, and in B, "Loud", of 0.8.
pub(crate) fn with_scene() -> (Ui, u32, u32) {
    let mut ui = Ui::open("sine.ron");
    let session = &mut ui.app_mut().session;
    let target = session.controller.add_module(&CONSTANT).expect("a built-in module");
    let scene = session.controller.add_module(&SCENE).expect("a built-in module");
    session.controller.set(target, param!(CONSTANT, "value"), 0.2).unwrap();
    session.controller.set(scene, param!(SCENE, "morph"), 0.0).unwrap();
    session.controller.set(scene, param!(SCENE, "start_at"), 0.0).unwrap();
    ui.app_mut().commit();
    let _ = ui.redraw();
    ui.app_mut()
        .set_scene_controls(scene.0, vec![(target.0, param!(CONSTANT, "value").index())], true);
    press(&mut ui, scene.0, ScenePart::Add);
    act(
        &mut ui,
        scene.0,
        SceneAction::Rename {
            scene: 1,
            name: "Loud".to_string(),
        },
    );
    turn(&mut ui, target.0, 0.8);
    press(&mut ui, scene.0, ScenePart::Store);
    (ui, scene.0, target.0)
}

/// Sends what a gesture on the list asks for.
pub(super) fn act(ui: &mut Ui, scene: u32, action: SceneAction) {
    ui.send(Message::Canvas(CanvasEvent::Scenes {
        module: scene,
        widget: LIST,
        action,
    }));
}

/// A press on a part.
pub(super) fn press(ui: &mut Ui, scene: u32, part: ScenePart) {
    act(ui, scene, SceneAction::Press(part));
}

/// Turns the Constant's knob, as one step.
pub(super) fn turn(ui: &mut Ui, target: u32, value: f32) {
    ui.app_mut()
        .turn_param(target, param!(CONSTANT, "value").index(), value);
    ui.app_mut().close_slider_gesture();
    let _ = ui.redraw();
}

/// Lets the engine play `blocks` blocks, and the app hear of it.
pub(super) fn play(ui: &mut Ui, blocks: usize) {
    ui.app_mut().process(blocks * 128);
    ui.app_mut().sync_midi_values();
    ui.app_mut().refresh_values();
}

/// The stored value of a parameter.
pub(super) fn value(ui: &Ui, module: u32, key: ParamKey) -> f32 {
    let graph = ui.app().session.controller.graph();
    graph.node(ModuleId(module)).unwrap().params[key.index()]
}

/// The value of the Constant, and the letter that is there.
pub(super) fn state(ui: &Ui, scene: u32, target: u32) -> (f32, f32) {
    (
        value(ui, target, param!(CONSTANT, "value")),
        value(ui, scene, param!(SCENE, "scene")),
    )
}

/// What the list shows.
pub(super) fn shown(ui: &Ui, scene: u32) -> SceneListValue {
    let value = ui.app().session.values.get(scene, LIST).expect("the list's value");
    value.scenes.clone().expect("a Scene list")
}

/// The list shows the scenes, the one that is there, and the control's value.
#[test]
fn the_list_shows_the_scenes_and_the_controls() {
    let (ui, scene, _) = with_scene();
    let list = shown(&ui, scene);
    assert_eq!(list.still.names, ["Scene A", "Loud"]);
    assert_eq!((list.still.there, list.still.coming, list.changed), (1, None, false));
    assert_eq!(list.still.lines.len(), 1);
    assert_eq!(list.name, "Loud");
}

/// "+" and Store are one step each, and undo takes them back one by one. A
/// turned knob makes the list say "changed", and moves no scene.
#[test]
fn each_edit_of_the_scenes_is_one_step() {
    let (mut ui, scene, target) = with_scene();
    let before = steps(&ui);
    turn(&mut ui, target, 0.5);
    assert!(shown(&ui, scene).changed);
    press(&mut ui, scene, ScenePart::Store);
    assert!(!shown(&ui, scene).changed);
    press(&mut ui, scene, ScenePart::Add);
    assert_eq!(shown(&ui, scene).still.names, ["Scene A", "Loud", "Scene C"]);
    assert_eq!(state(&ui, scene, target), (0.5, 2.0));
    assert_eq!(steps(&ui), before + 3);
    ui.send(Message::Undo);
    assert_eq!(shown(&ui, scene).still.names, ["Scene A", "Loud"]);
    assert_eq!(state(&ui, scene, target), (0.5, 1.0));
    ui.send(Message::Undo);
    assert!(shown(&ui, scene).changed, "the store is gone and the knob is not");
}

/// A press on a letter is one step called by the scene's name. Undo puts back
/// the values and the letter, and redo sets them at once.
#[test]
fn a_press_on_a_letter_is_one_step() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 4);
    turn(&mut ui, target, 0.6);
    let before = steps(&ui);
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0));
    assert_eq!(steps(&ui), before + 1);
    let hint = ui.app().undo_hint().expect("a step to undo");
    assert!(hint.contains("change scene to A"), "{hint}");
    ui.send(Message::Undo);
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.6, 1.0));
    ui.send(Message::Redo);
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0));
}

/// A trigger into Next changes the scene and is no step, and what was undone
/// can still be redone.
#[test]
fn a_trigger_is_no_step_and_keeps_the_redo_steps() {
    let (mut ui, scene, target) = with_scene();
    let c = &mut ui.app_mut().session.controller;
    let trigger = c.add_module(&CONSTANT).expect("a built-in module");
    c.connect_ports(
        trigger,
        output!(CONSTANT, "out"),
        ModuleId(scene),
        input!(SCENE, "next"),
    )
    .expect("a cable");
    c.set(trigger, param!(CONSTANT, "value"), 0.0).unwrap();
    ui.app_mut().commit();
    play(&mut ui, 4);
    turn(&mut ui, target, 0.6);
    ui.send(Message::Undo);
    let before = steps(&ui);
    assert!(ui.app().redo_hint().is_ok());
    let c = &mut ui.app_mut().session.controller;
    c.set(trigger, param!(CONSTANT, "value"), 1.0).unwrap();
    play(&mut ui, 40);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0), "from B, next is A");
    assert_eq!(steps(&ui), before);
    assert!(ui.app().redo_hint().is_ok(), "the redo step stays");
}

/// Remove moves the later scenes up and moves no control. The last scene has a
/// reason why it stays.
#[test]
fn removing_a_scene_moves_no_control() {
    let (mut ui, scene, target) = with_scene();
    let pick = |scene_at, item| Message::SceneMenu {
        tile: scene,
        scene: scene_at,
        item,
    };
    ui.send(pick(0, MenuPick::Remove));
    assert_eq!(shown(&ui, scene).still.names, ["Loud"]);
    assert_eq!(state(&ui, scene, target), (0.8, 0.0));
    let items = ui.app().scene_menu_items(scene, LIST, (0, 0)).expect("a letter's menu");
    let remove = items.last().expect("Remove scene");
    assert!(remove.message.is_none() && remove.description.is_some());
    ui.send(pick(0, MenuPick::Remove));
    assert_eq!(shown(&ui, scene).still.names, ["Loud"]);
}

/// Copy and paste give one scene the values of another, and no knob moves.
#[test]
fn a_scene_is_pasted_into_another() {
    let (mut ui, scene, target) = with_scene();
    for (at, item) in [(0, MenuPick::Copy), (1, MenuPick::Paste)] {
        ui.send(Message::SceneMenu {
            tile: scene,
            scene: at,
            item,
        });
    }
    assert_eq!(state(&ui, scene, target), (0.8, 1.0));
    assert!(shown(&ui, scene).changed);
    let graph = ui.app().session.controller.graph();
    let values = &graph.scenes(ModuleId(scene)).unwrap().controls[0].values;
    assert_eq!(values[0], values[1]);
}

/// The window point at the centre of a part.
fn at(ui: &mut Ui, scene: u32, part: ScenePart) -> Point {
    ui.centre_on(scene);
    let tile = ui.app().session.scene.module(scene).expect("the Scene's tile");
    let rect = tile.widget_bounds(LIST).expect("the list");
    let style = crate::canvas::canvas_style();
    let part = kudelma_canvas::scene_part_rect(rect, &shown(ui, scene), part, style).expect("the part shows");
    ui.canvas().to_window(part.center())
}

/// Rename in the menu of a letter opens a field with the name on the letter. An
/// empty name gives the letter back.
#[test]
fn the_field_on_a_letter_names_the_scene() {
    let (mut ui, scene, _) = with_scene();
    for (text, name) in [("Quiet verse", "Quiet verse"), ("", "Scene A")] {
        let letter = at(&mut ui, scene, ScenePart::Letter(0));
        right_click(&mut ui, letter);
        let before = steps(&ui);
        pick(&mut ui, "Rename scene\u{2026}");
        let field = ui.app().a11y.typed.clone().expect("the field is open");
        assert_eq!(field.cell, Some((0, 0)));
        ui.tap(Key::Backspace, Modifiers::NONE);
        ui.typewrite(text);
        ui.tap(Key::Enter, Modifiers::NONE);
        assert_eq!(shown(&ui, scene).still.names[0], name);
        assert_eq!(steps(&ui), before + 1);
    }
}

/// With the keys alone: the arrows move over the letters and start nothing, and
/// Enter starts the scene. A click does it too.
#[test]
fn the_keys_and_a_click_change_the_scene() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 4);
    let letter = at(&mut ui, scene, ScenePart::Letter(0));
    let _ = ui.move_to(letter);
    let _ = ui.press();
    let _ = ui.release();
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0), "a click");
    let before = steps(&ui);
    ui.tap(Key::Right, Modifiers::NONE);
    play(&mut ui, 8);
    assert_eq!(
        (state(&ui, scene, target), steps(&ui)),
        ((0.2, 0.0), before),
        "an arrow"
    );
    ui.tap(Key::Enter, Modifiers::NONE);
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.8, 1.0), "Enter");
}

/// A press on a line shows the tile of its control and selects it.
#[test]
fn a_press_on_a_line_selects_its_tile() {
    let (mut ui, scene, target) = with_scene();
    let line = at(&mut ui, scene, ScenePart::Line(0));
    let _ = ui.move_to(line);
    let _ = ui.press();
    let _ = ui.release();
    let selected: Vec<_> = ui.app().session.selection.iter().copied().collect();
    assert_eq!(selected, [target]);
}

/// A screen reader meets the list as a group that says the scene, with a button
/// for each line and each part of the row.
#[test]
fn a_screen_reader_hears_the_scene() {
    let (mut ui, scene, _) = with_scene();
    ui.centre_on(scene);
    let tree = crate::parity_tests::tree_text(&mut ui);
    assert!(tree.contains("Loud, B of 2, 1 control"), "{tree}");
    assert!(tree.contains("Add a scene") && tree.contains("Store"), "{tree}");
    let pieces = super::pieces(&shown(&ui, scene));
    let line = [Piece::Cell { lane: 1, step: 0 }, Piece::Cell { lane: 2, step: 0 }];
    assert_eq!(pieces[..2], line, "the line and then its curve");
    assert_eq!(pieces.len(), 2 + 2 + 3);
}

/// A choice shows its value once at rest, and its two names while another scene
/// comes. The words call a scene with no name "Scene A".
#[test]
fn a_choice_shows_two_names_only_during_a_change() {
    let (mut ui, scene, _) = with_scene();
    let session = &mut ui.app_mut().session;
    let filter = session.controller.add_module(&SVF).expect("a built-in module");
    session
        .controller
        .set(ModuleId(scene), param!(SCENE, "unit"), 2.0)
        .unwrap();
    session
        .controller
        .set(ModuleId(scene), param!(SCENE, "morph"), 0.1)
        .unwrap();
    ui.app_mut().commit();
    let _ = ui.redraw();
    let key_track = (filter.0, param!(SVF, "key_track").index());
    ui.app_mut().set_scene_controls(scene, vec![key_track], true);
    play(&mut ui, 4);
    let track = |ui: &Ui| shown(ui, scene).still.lines[1].track.clone();
    assert_eq!(track(&ui), SceneTrack::Rest);
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 2);
    assert!(matches!(track(&ui), SceneTrack::Words { .. }), "{:?}", track(&ui));
    assert_eq!(shown(&ui, scene).name, "Scene A");
    play(&mut ui, 200);
    assert_eq!(shown(&ui, scene).still.there, 0);
    assert_eq!(track(&ui), SceneTrack::Rest);
}

/// A scene that changes a choice changes the icon that the choice picks, as a
/// hand on the control does (zoom.md, rule 12).
#[test]
fn a_scene_swaps_the_icon_of_a_choice() {
    let (mut ui, scene, _) = with_scene();
    let session = &mut ui.app_mut().session;
    let osc = session.controller.add_module(&OSCILLATOR).expect("a built-in module");
    ui.app_mut().commit();
    let _ = ui.redraw();
    let shape = param!(OSCILLATOR, "shape").index();
    ui.app_mut().set_scene_controls(scene, vec![(osc.0, shape)], true);
    ui.app_mut().turn_param(osc.0, shape, 2.0);
    ui.app_mut().close_slider_gesture();
    press(&mut ui, scene, ScenePart::Store);
    play(&mut ui, 4);
    let icon = |ui: &Ui| ui.app().session.far.tiles.tiles[&osc.0].choice;
    assert_eq!(icon(&ui), Some("Saw"));
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 8);
    assert_eq!(icon(&ui), Some("Sine"));
}

/// Goes to the control `widget` of `module` with the keys: Escape out of the
/// tile that has them, Tab to the other tile, Enter into it, and Tab along it.
pub(crate) fn keys_to(ui: &mut Ui, module: u32, widget: usize) {
    let none = Modifiers::NONE;
    while ui.canvas_focused_control().is_some() {
        ui.tap(Key::Escape, none);
    }
    for _ in 0..50 {
        if ui.app().session.selection == [module].into() {
            break;
        }
        ui.tap(Key::Tab, none);
    }
    ui.tap(Key::Enter, none);
    for _ in 0..widget {
        ui.tap(Key::Tab, none);
    }
    assert_eq!(ui.canvas_focused_control(), Some((module, widget)));
}

/// The three steps of the story with keys alone, from an empty Scene: pick a
/// control in its menu, store a verse and a chorus, and go back to the verse
/// at the next bar line.
#[test]
fn the_story_works_with_the_keys_alone() {
    let mut ui = Ui::open("sine.ron");
    let controller = &mut ui.app_mut().session.controller;
    let target = controller.add_module(&CONSTANT).expect("a built-in module").0;
    let scene = controller.add_module(&SCENE).expect("a built-in module").0;
    ui.app_mut().commit();
    let _ = ui.redraw();
    let none = Modifiers::NONE;
    let alt = Modifiers { alt: true, ..none };

    // 1. The menu of the knob, by its key on a compact keyboard.
    keys_to(&mut ui, target, 0);
    ui.tap(Key::Enter, alt);
    let menu = ui.app().menu_model().expect("the menu of the control");
    let labels: Vec<_> = menu.items.iter().map(|item| item.label.clone()).collect();
    let add = labels.iter().position(|label| label == "Add to Scene");
    for _ in 0..add.unwrap_or_else(|| panic!("Add to Scene in {labels:?}")) {
        ui.tap(Key::Down, none);
    }
    ui.tap(Key::Enter, none);
    assert_eq!(shown(&ui, scene).still.lines.len(), 1);

    // 2. The verse, "+", and the chorus.
    let verse = value(&ui, target, param!(CONSTANT, "value"));
    keys_to(&mut ui, scene, LIST);
    ui.tap(Key::Right, none);
    ui.tap(Key::Enter, none);
    assert_eq!(shown(&ui, scene).still.names, ["Scene A", "Scene B"]);
    keys_to(&mut ui, target, 0);
    for _ in 0..5 {
        ui.tap(Key::Up, none);
    }
    ui.app_mut().close_slider_gesture();
    let chorus = value(&ui, target, param!(CONSTANT, "value"));
    assert!(chorus > verse);
    keys_to(&mut ui, scene, LIST);
    ui.tap(Key::End, none);
    ui.tap(Key::Enter, none);
    assert!(!shown(&ui, scene).changed);

    // 3. The letter of the verse. The change waits for the bar, and then runs
    // for the four bars that Morph has from the start.
    ui.tap(Key::Home, none);
    ui.tap(Key::Enter, none);
    play(&mut ui, 1);
    let list = shown(&ui, scene);
    assert_eq!((list.still.there, list.still.coming), (1, Some(0)));
    for _ in 0..40 {
        play(&mut ui, 375);
    }
    assert_eq!(state(&ui, scene, target), (verse, 0.0));
}

/// In MIDI learn mode nothing on screen changes a value: a press on a letter
/// changes no scene, and the keys still move over the list (midi-learn.md).
#[test]
fn a_letter_does_nothing_in_learn_mode() {
    let (mut ui, scene, target) = with_scene();
    ui.send(Message::Learn(crate::learn::Message::Toggle));
    let before = steps(&ui);
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 8);
    assert_eq!((state(&ui, scene, target), steps(&ui)), ((0.8, 1.0), before));
    ui.send(Message::Learn(crate::learn::Message::Toggle));
    press(&mut ui, scene, ScenePart::Letter(0));
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0));
}

/// The words for a change say the line it starts on, and never promise that it
/// is over before then.
#[test]
fn the_words_say_when_a_change_starts() {
    let (mut ui, scene, _) = with_scene();
    let mut say = |running: bool, start_at: f32, morph: f32| {
        let c = &mut ui.app_mut().session.controller;
        c.set_running(running).unwrap();
        let scene_id = ModuleId(scene);
        c.set(scene_id, param!(SCENE, "start_at"), start_at).unwrap();
        c.set(scene_id, param!(SCENE, "unit"), 1.0).unwrap();
        c.set(scene_id, param!(SCENE, "morph"), morph).unwrap();
        play(&mut ui, 4);
        press(&mut ui, scene, ScenePart::Letter(0));
        ui.app().alerts.status().to_string()
    };
    let quantised = say(true, 2.0, 1.0);
    assert!(quantised.ends_with(" in 1 bar, from the next bar"), "{quantised}");
    let cut = say(true, 1.0, 0.0);
    assert!(cut.ends_with(": starts at the next beat"), "{cut}");
    let now = say(true, 0.0, 1.0);
    assert!(now.ends_with(" in 1 bar"), "{now}");
    let still = say(false, 2.0, 1.0);
    assert!(!still.contains("bar"), "{still}");
}

/// When the engine takes no letter, the list stays as it was too.
#[test]
fn a_removed_scene_comes_back_when_the_letter_fails() {
    let (mut ui, scene, _) = with_scene();
    play(&mut ui, 4);
    let before = shown(&ui, scene).still.names.clone();
    while ui.app_mut().session.controller.set_running(false).is_ok() {}
    ui.send(Message::SceneMenu {
        tile: scene,
        scene: 1,
        item: MenuPick::Remove,
    });
    let graph = ui.app().session.controller.graph();
    let list = graph.scenes(ModuleId(scene)).unwrap();
    assert_eq!((list.count(), &list.names[1]), (2, &before[1]));
}

/// Store after a change that the app has not heard of yet stores in the scene
/// that is there now.
#[test]
fn store_goes_to_the_scene_that_arrived() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 4);
    ui.app_mut().session.controller.ask_scene(ModuleId(scene), 0).unwrap();
    ui.app_mut().process(8 * 128);
    press(&mut ui, scene, ScenePart::Store);
    let graph = ui.app().session.controller.graph();
    let values = &graph.scenes(ModuleId(scene)).unwrap().controls[0].values;
    assert_eq!(values[..], [0.2.into(), 0.8.into()], "{target}");
}

/// A screen reader's Click presses a part of the row, and does nothing on Store
/// while a scene comes.
#[test]
fn a_screen_reader_presses_the_parts() {
    let (mut ui, scene, target) = with_scene();
    play(&mut ui, 4);
    ui.centre_on(scene);
    let click = |ui: &mut Ui, part: ScenePart| {
        let (lane, step) = shown(ui, scene).cell(part).expect("a cell");
        let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
        let widget = ids.get(scene, LIST).expect("the list's ID");
        let kind = &ids.detail(scene, LIST).expect("the list").kind;
        let id = crate::a11y::tree::piece_id(widget, kind, Piece::Cell { lane, step });
        ui.a11y_action(&id, accesskit::Action::Click);
        play(ui, 8);
    };
    let before = steps(&ui);
    click(&mut ui, ScenePart::Letter(0));
    assert_eq!((state(&ui, scene, target), steps(&ui)), ((0.2, 0.0), before + 1));
    // Ten seconds, so that the scene still comes.
    let c = &mut ui.app_mut().session.controller;
    c.set(ModuleId(scene), param!(SCENE, "unit"), 2.0).unwrap();
    c.set(ModuleId(scene), param!(SCENE, "morph"), 10.0).unwrap();
    play(&mut ui, 4);
    click(&mut ui, ScenePart::Letter(1));
    assert!(!shown(&ui, scene).enabled(ScenePart::Store));
    let before = steps(&ui);
    click(&mut ui, ScenePart::Store);
    assert_eq!(steps(&ui), before, "Store waits for the scene");
}

/// The own curve of the one control.
fn own(ui: &Ui, scene: u32) -> Option<SceneCurve> {
    let graph = ui.app().session.controller.graph();
    graph.scenes(ModuleId(scene)).expect("the list").controls[0].curve
}

/// By pointer and by keys alone, a choice in the list on a line's icon is one
/// undo step. The same choice again is none, and a double click follows the
/// Scene again.
#[test]
fn a_curve_of_its_own_is_one_step() {
    let (mut ui, scene, _) = with_scene();
    let none = Modifiers::NONE;
    let before = steps(&ui);
    let icon = at(&mut ui, scene, ScenePart::Curve(0));
    let _ = ui.move_to(icon);
    let _ = ui.press();
    let _ = ui.release();
    assert!(ui.app().a11y.list.is_some(), "the list is open");
    ui.tap(Key::Down, none);
    ui.tap(Key::Down, none);
    ui.tap(Key::Enter, none);
    assert_eq!((own(&ui, scene), steps(&ui)), (Some(SceneCurve::SlowStart), before + 1));
    // The keys are still on the icon.
    ui.tap(Key::Enter, none);
    ui.tap(Key::Enter, none);
    assert_eq!(steps(&ui), before + 1, "the same again");
    ui.send(Message::Undo);
    assert_eq!(own(&ui, scene), None);
    ui.send(Message::Redo);
    assert_eq!(own(&ui, scene), Some(SceneCurve::SlowStart));
    ui.wait(std::time::Duration::from_secs(1));
    let icon = at(&mut ui, scene, ScenePart::Curve(0));
    let _ = ui.move_to(icon);
    for _ in 0..2 {
        let _ = ui.press();
        let _ = ui.release();
    }
    assert_eq!((own(&ui, scene), steps(&ui)), (None, before + 2));
}

/// A line that follows the Scene shows the Scene's curve, and says so. One with
/// its own keeps it.
#[test]
fn a_line_follows_the_curve_of_the_scene() {
    let (mut ui, scene, _) = with_scene();
    let words = |ui: &Ui| {
        let still = shown(ui, scene).still;
        (
            still.curves.words(still.lines[0].curve.expect("a curve")),
            still.curves.icons[0],
        )
    };
    let even = words(&ui);
    assert_eq!(even.0, "Even, as the Scene");
    let key = param!(SCENE, "curve");
    ui.app_mut().turn_param(scene, key.index(), 3.0);
    let _ = ui.redraw();
    let both = words(&ui);
    assert_eq!(both.0, "Slow both ends, as the Scene");
    assert_ne!(even.1, both.1);
    act(&mut ui, scene, SceneAction::Curve { line: 0, choice: 1 });
    assert_eq!(words(&ui).0, "Even");
}

/// A screen reader opens the list on a line and picks in it.
#[test]
fn a_screen_reader_chooses_a_curve() {
    let (mut ui, scene, _) = with_scene();
    ui.centre_on(scene);
    let id = |ui: &Ui, piece: Piece| {
        let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
        let widget = ids.get(scene, LIST).expect("the list's ID");
        crate::a11y::tree::piece_id(widget, &ids.detail(scene, LIST).expect("the list").kind, piece)
    };
    let icon = id(&ui, Piece::Cell { lane: 2, step: 0 });
    let tree = ui.a11y_tree();
    let combo = tree.node_by_id(&icon);
    assert_eq!((combo.role(), combo.expanded()), (Role::ComboBox, Some(false)));
    assert!(combo.name().is_some_and(|name| name.ends_with(" curve")));
    assert_eq!(combo.value(), Some("Even, as the Scene"));
    ui.a11y_action(&icon, accesskit::Action::Expand);
    let option = id(&ui, Piece::CurveOption { line: 0, choice: 3 });
    let tree = ui.a11y_tree();
    let combo = tree.node_by_id(&icon);
    assert!(combo.expanded() == Some(true) && combo.is_focused());
    let following = id(&ui, Piece::CurveOption { line: 0, choice: 0 });
    assert_eq!(combo.active_descendant(), Some(&following));
    assert_eq!(tree.node_by_id(&option).name(), Some("Slow end"));
    ui.a11y_action(&option, accesskit::Action::Click);
    assert_eq!(own(&ui, scene), Some(SceneCurve::SlowEnd));
    let tree = ui.a11y_tree();
    let combo = tree.node_by_id(&icon);
    assert_eq!((combo.value(), combo.expanded()), (Some("Slow end"), Some(false)));
    assert!(combo.is_focused(), "the pick keeps the keys on the icon");
}

/// The first of a choice's two names is the one that is there, also on the way
/// back from To to From.
#[test]
fn the_way_back_names_what_is_there_first() {
    let (mut ui, scene, _) = with_scene();
    let c = &mut ui.app_mut().session.controller;
    let voice = c.add_module(&OSCILLATOR).expect("a built-in module");
    c.set(ModuleId(scene), param!(SCENE, "unit"), 2.0).unwrap();
    c.set(ModuleId(scene), param!(SCENE, "morph"), 0.1).unwrap();
    ui.app_mut().commit();
    let _ = ui.redraw();
    let shape = param!(OSCILLATOR, "shape").index();
    ui.app_mut().set_scene_controls(scene, vec![(voice.0, shape)], true);
    let other = (value(&ui, voice.0, param!(OSCILLATOR, "shape")) + 1.0) % 2.0;
    ui.app_mut().turn_param(voice.0, shape, other);
    ui.app_mut().close_slider_gesture();
    play(&mut ui, 4);
    press(&mut ui, scene, ScenePart::Store);
    for letter in [0, 1] {
        press(&mut ui, scene, ScenePart::Letter(letter));
        play(&mut ui, 2);
        let list = shown(&ui, scene);
        let SceneTrack::Words { from, to } = &list.still.lines[1].track else {
            panic!("{:?}", list.still.lines[1].track);
        };
        assert_ne!(from, to);
        assert_eq!(*from, list.live[1].text, "to {letter}");
        play(&mut ui, 200);
    }
}

/// When the engine has room for only a part of an edit, it gets none of it, so
/// the list and the bar stay a pair.
#[test]
fn an_edit_with_too_little_room_changes_nothing() {
    let (mut ui, scene, _) = with_scene();
    press(&mut ui, scene, ScenePart::Add);
    play(&mut ui, 4);
    let own = |ui: &Ui| {
        let keys = [param!(SCENE, "scene"), param!(SCENE, "from"), param!(SCENE, "to")];
        keys.map(|key| value(ui, scene, key))
    };
    let was = own(&ui);
    let mut room = 0;
    while ui.app_mut().session.controller.set_running(false).is_ok() {
        room += 1;
    }
    play(&mut ui, 4);
    for _ in 0..room - 2 {
        ui.app_mut().session.controller.set_running(false).unwrap();
    }
    ui.send(Message::SceneMenu {
        tile: scene,
        scene: 0,
        item: MenuPick::Remove,
    });
    let graph = ui.app().session.controller.graph();
    assert_eq!(graph.scenes(ModuleId(scene)).unwrap().count(), 3);
    assert_eq!(own(&ui), was);
}
