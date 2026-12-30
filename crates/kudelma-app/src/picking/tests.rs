//! Tests of Pick mode (`docs/design/scene.md`, Picking on the canvas).

use crate::Message;
use crate::a11y::tree::Piece;
use crate::crossings::input_tests::{labels, pick, right_click};
use crate::crossings::tests::{steps, with_matrix};
use crate::scene_lists::tests::{keys_to, with_scene};
use crate::ui_test::Ui;
use kudelma_canvas::{CanvasEvent, SceneAction, ScenePart};
use kudelma_core::{ModuleDescriptor, ModuleId, param};
use kudelma_modules::{
    env::ENVELOPE, eq::EQ, field::VORONOI, math::CONSTANT, osc::OSCILLATOR, pattern::ESCAPE_TIME, transport::TRANSPORT,
    ui::SCENE, ui::XY_PAD,
};
use kudelma_ui_core::{Key, Modifiers, Point};

const PICK_SAFE: &str = "Picking is on, so nothing changes here. Escape ends it.";

/// Presses Pick on the Scene's tile.
fn press_pick(ui: &mut Ui, scene: u32) {
    ui.send(Message::Canvas(CanvasEvent::Scenes {
        module: scene,
        widget: 0,
        action: SceneAction::Press(ScenePart::Pick),
    }));
    let _ = ui.redraw();
}

/// True while the mode is on.
fn on(ui: &Ui) -> bool {
    ui.app().session.picking.scene().is_some()
}

/// How many controls the Scene holds.
fn held(ui: &Ui, scene: u32) -> usize {
    let graph = ui.app().session.controller.graph();
    graph.scenes(ModuleId(scene)).map_or(0, |list| list.controls.len())
}

/// Adds a module to the patch.
fn add(ui: &mut Ui, descriptor: &'static ModuleDescriptor) -> u32 {
    let id = ui.app_mut().session.controller.add_module(descriptor);
    ui.app_mut().commit();
    let _ = ui.redraw();
    id.expect("a built-in module").0
}

/// A click on a control of a tile.
fn click(ui: &mut Ui, module: u32, name: &str) {
    ui.centre_on(module);
    let at = ui.control(module, name);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
}

/// The set value of the Constant.
fn value(ui: &Ui, module: u32) -> f32 {
    crate::crossings::tests::value(ui, module, param!(CONSTANT, "value"))
}

/// A click lets the control go and a second one picks it, each one undo step. No
/// value changes, the ring follows Undo, and the status line has the count for
/// as long as the mode is on.
#[test]
fn a_click_picks_and_lets_go() {
    let (mut ui, scene, target) = with_scene();
    let was = value(&ui, target);
    press_pick(&mut ui, scene);
    assert!(on(&ui));
    assert_eq!(ui.app().alerts.status(), "Picking for Scene: 1 control. Escape ends.");
    let before = steps(&ui);
    click(&mut ui, target, "value");
    assert_eq!((held(&ui, scene), steps(&ui)), (0, before + 1));
    assert_eq!(ui.app().alerts.status(), "Picking for Scene. Escape ends.");
    ui.app_mut().undo();
    assert_eq!(held(&ui, scene), 1);
    let rings: Vec<bool> = ui
        .app()
        .session
        .picking
        .shown()
        .expect("the mode")
        .controls
        .iter()
        .filter(|((id, _), _)| *id == target)
        .map(|(_, &picked)| picked)
        .collect();
    assert!(rings.contains(&true), "Undo brings the ring back: {rings:?}");
    click(&mut ui, target, "value");
    click(&mut ui, target, "value");
    assert_eq!(held(&ui, scene), 1);
    assert_eq!(value(&ui, target), was);
}

/// One press on an XY pad takes both of its values, and the next lets both go.
/// Each is one step.
#[test]
fn a_pad_gives_both_values() {
    let (mut ui, scene, _) = with_scene();
    let pad = add(&mut ui, &XY_PAD);
    press_pick(&mut ui, scene);
    for count in [3, 1] {
        let before = steps(&ui);
        click(&mut ui, pad, "x");
        assert_eq!((held(&ui, scene), steps(&ui)), (count, before + 1));
    }
}

/// A press on a tile's name takes all that it shows, and the next lets it go.
/// The item in the tile's menu does the same with the keys, and is there only
/// during the mode.
#[test]
fn the_name_of_a_tile_picks_all() {
    let (mut ui, scene, _) = with_scene();
    let pad = add(&mut ui, &XY_PAD);
    let name = |ui: &mut Ui| {
        ui.centre_on(pad);
        let bounds = ui.app().session.scene.module(pad).expect("the tile").bounds();
        ui.canvas().to_window(Point::new(bounds.center_x(), bounds.y + 6.0))
    };
    let at = name(&mut ui);
    right_click(&mut ui, at);
    assert!(!labels(&ui).iter().any(|label| label.contains("all controls")));
    ui.tap(Key::Escape, Modifiers::NONE);
    press_pick(&mut ui, scene);
    let was = held(&ui, scene);
    for more in [true, false] {
        let at = name(&mut ui);
        let _ = ui.move_to(at);
        let _ = ui.press();
        let _ = ui.release();
        assert_eq!(held(&ui, scene) > was, more);
    }
    for (item, more) in [("Pick all controls", true), ("Let go of all controls", false)] {
        let at = name(&mut ui);
        right_click(&mut ui, at);
        pick(&mut ui, item);
        assert_eq!(held(&ui, scene) > was, more, "{item}");
    }
}

/// One Escape ends the mode from inside the Scene's list, from a control, and
/// from a selected tile.
#[test]
fn one_escape_ends_it_from_everywhere() {
    let (mut ui, scene, target) = with_scene();
    // The keys are on a letter.
    ui.centre_on(scene);
    let tile = ui.app().session.scene.module(scene).expect("the Scene's tile");
    let list = tile.widget_bounds(0).expect("the list");
    let shown = ui
        .app()
        .session
        .values
        .get(scene, 0)
        .and_then(|value| value.scenes.clone());
    let shown = shown.expect("the list's value");
    let style = crate::canvas::canvas_style();
    let button = kudelma_canvas::scene_part_rect(list, &shown, ScenePart::Pick, style).expect("Pick");
    let at = ui.canvas().to_window(button.center());
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    assert!(on(&ui), "a click on Pick");
    ui.tap(Key::Escape, Modifiers::NONE);
    assert!(!on(&ui), "from the list");
    press_pick(&mut ui, scene);
    click(&mut ui, target, "value");
    ui.tap(Key::Escape, Modifiers::NONE);
    assert!(!on(&ui), "from a control");
    press_pick(&mut ui, scene);
    ui.send(Message::Canvas(CanvasEvent::Select(vec![target])));
    ui.tap(Key::Escape, Modifiers::NONE);
    assert!(!on(&ui), "from a selected tile");
    assert_eq!(ui.app().alerts.status(), "Picking ended.");
}

/// Pick again ends it, MIDI learn ends it, and it ends MIDI learn. The letters
/// rest during the mode, and a Scene that is gone ends it.
#[test]
fn the_other_ways_to_end_it() {
    let (mut ui, scene, _) = with_scene();
    press_pick(&mut ui, scene);
    press_pick(&mut ui, scene);
    assert!(!on(&ui));
    press_pick(&mut ui, scene);
    ui.send(Message::Learn(crate::learn::Message::Toggle));
    assert!(!on(&ui) && ui.app().session.learn.is_on());
    press_pick(&mut ui, scene);
    assert!(on(&ui) && !ui.app().session.learn.is_on());
    let before = steps(&ui);
    ui.send(Message::Canvas(CanvasEvent::Scenes {
        module: scene,
        widget: 0,
        action: SceneAction::Press(ScenePart::Letter(0)),
    }));
    assert_eq!(steps(&ui), before, "a letter rests");
    ui.app_mut().session.controller.remove_module(ModuleId(scene)).unwrap();
    ui.app_mut().commit();
    assert!(!on(&ui));
}

/// A second Scene on the level takes the mode over, and the status line has its
/// name.
#[test]
fn a_second_scene_takes_the_mode_over() {
    let (mut ui, scene, _) = with_scene();
    let second = add(&mut ui, &SCENE);
    press_pick(&mut ui, scene);
    press_pick(&mut ui, second);
    assert_eq!(ui.app().session.picking.scene(), Some(ModuleId(second)));
    let line = ui.app().alerts.status().to_string();
    assert!(
        line.starts_with("Picking for Scene ") && line.ends_with(". Escape ends."),
        "{line}"
    );
}

/// A crossing grid is not picked, and the status line says where its controls
/// are added. No value changes.
#[test]
fn a_crossing_grid_says_where_to_add() {
    let (mut ui, matrix) = with_matrix();
    let scene = add(&mut ui, &SCENE);
    press_pick(&mut ui, scene);
    let grid = (0..8).find(|&widget| {
        let tile = ui.app().session.scene.module(matrix).expect("the tile");
        let kind = tile.panel.widgets.get(widget).map(|w| &w.kind);
        matches!(kind, Some(kudelma_canvas::WidgetViewKind::Crossings(_)))
    });
    let before = steps(&ui);
    ui.send(Message::Canvas(CanvasEvent::Pick {
        module: matrix,
        widget: grid,
    }));
    assert_eq!((held(&ui, scene), steps(&ui)), (0, before));
    refused(&ui, super::CROSSINGS);
}

/// The status line shows the refusal, and a screen reader hears it.
fn refused(ui: &Ui, words: &str) {
    assert_eq!(ui.app().alerts.status(), words);
    assert!(ui.app().alerts.spoken().is_some(), "{words} is spoken");
}

/// A screen reader hears whether the Scene holds a control. Its click picks, and
/// no action changes the value.
#[test]
fn a_screen_reader_picks() {
    let (mut ui, scene, target) = with_scene();
    let was = value(&ui, target);
    press_pick(&mut ui, scene);
    ui.centre_on(target);
    let widget = |ui: &Ui| {
        let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
        let controls = &ui.app().session.picking.shown().expect("the mode").controls;
        let at = controls.keys().find(|(id, _)| *id == target).expect("the knob").1;
        ids.get(target, at).expect("its ID").clone()
    };
    assert!(crate::parity_tests::tree_text(&mut ui).contains("In the Scene"));
    let id = widget(&ui);
    ui.a11y_action(&id, accesskit::Action::Increment);
    assert_eq!((value(&ui, target), held(&ui, scene)), (was, 1));
    ui.a11y_action(&id, accesskit::Action::Click);
    assert_eq!((value(&ui, target), held(&ui, scene)), (was, 0));
    assert!(crate::parity_tests::tree_text(&mut ui).contains("Not in the Scene"));
    // The button is one of the row's parts, and is on.
    let shown = ui
        .app()
        .session
        .values
        .get(scene, 0)
        .and_then(|value| value.scenes.clone());
    let shown = shown.expect("the list's value");
    assert!(shown.still.picking);
    let (lane, step) = shown.cell(ScenePart::Pick).expect("a cell");
    let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
    let kind = &ids.detail(scene, 0).expect("the list").kind;
    let button = crate::a11y::tree::piece_id(ids.get(scene, 0).expect("its ID"), kind, Piece::Cell { lane, step });
    ui.a11y_action(&button, accesskit::Action::Click);
    assert!(!on(&ui));
}

/// A drag on a handle of a face changes nothing, and says to use the knobs:
/// on the Envelope's line, an EQ dot, and both reticles. The same drag changes
/// a value once the mode is off.
#[test]
fn a_handle_says_to_pick_the_knobs() {
    for descriptor in [&ENVELOPE, &EQ, &ESCAPE_TIME, &VORONOI] {
        let (mut ui, scene, _) = with_scene();
        let module = add(&mut ui, descriptor);
        ui.app_mut().session.selection = [module].into_iter().collect();
        ui.centre_on(module);
        press_pick(&mut ui, scene);
        let at = refusing_place(&mut ui, module);
        let before = steps(&ui);
        let to = Point::new(at.x + 24.0, at.y - 24.0);
        let _ = ui.drag(at, to, 6);
        refused(&ui, super::KNOBS_INSTEAD);
        assert_eq!(steps(&ui), before, "{}", descriptor.name);
        press_pick(&mut ui, scene);
        assert!(!on(&ui));
        ui.wait(std::time::Duration::from_secs(1));
        let _ = ui.drag(at, to, 6);
        assert!(steps(&ui) > before, "{}: a drag, with the mode off", descriptor.name);
    }
}

/// A place on the face of `module` where a press takes a handle, which Pick
/// mode refuses.
fn refusing_place(ui: &mut Ui, module: u32) -> Point {
    let tile = ui.app().session.scene.module(module).expect("the tile");
    let is_face = |w: &kudelma_canvas::WidgetView| matches!(w.kind, kudelma_canvas::WidgetViewKind::Face(_));
    let face = tile.panel.widgets.iter().position(is_face).expect("a face");
    let bounds = tile.widget_bounds(face).expect("its place");
    let places = (1..20).flat_map(|across| (1..10).map(move |down| (across as f32 / 20.0, down as f32 / 10.0)));
    for (across, down) in places {
        let at = Point::new(bounds.x + bounds.width * across, bounds.y + bounds.height * down);
        let at = ui.canvas().to_window(at);
        ui.app_mut().alerts.say(String::new());
        let _ = ui.move_to(at);
        let _ = ui.press();
        let _ = ui.release();
        if ui.app().alerts.status() == super::KNOBS_INSTEAD {
            return at;
        }
    }
    panic!("no handle spoke");
}

/// The player can always stop the song: Space with no control in focus, and the
/// Transport's Run switch, work as usual. Its other controls say that they
/// cannot be in a Scene, also to a screen reader's click.
#[test]
fn the_song_can_be_stopped() {
    let (mut ui, scene, _) = with_scene();
    let transport = ui.app().session.controller.transport_module().expect("a Transport").0;
    press_pick(&mut ui, scene);
    let run = |ui: &Ui| crate::crossings::tests::value(ui, transport, param!(TRANSPORT, "run"));
    let was = run(&ui);
    click(&mut ui, transport, "run");
    assert_ne!(run(&ui), was, "the switch");
    ui.send(Message::Canvas(CanvasEvent::ToggleRun));
    assert_eq!(run(&ui), was, "the key");
    click(&mut ui, transport, "tempo");
    refused(&ui, super::NOT_IN_A_SCENE);
    ui.app_mut().alerts.say("");
    let tempo = {
        let snapshot = ui.app().ui_snapshot();
        let tile = snapshot.tile(transport).expect("the tile");
        let at = tile.widgets.iter().position(|w| w.label == "Tempo").expect("the tempo");
        ui.app()
            .a11y_widget_ids(&snapshot)
            .get(transport, at)
            .expect("its ID")
            .clone()
    };
    ui.a11y_action(&tempo, accesskit::Action::Click);
    refused(&ui, super::NOT_IN_A_SCENE);
    assert!(on(&ui) && held(&ui, scene) == 1);
}

/// Store keeps its job during the mode.
#[test]
fn store_still_stores() {
    let (mut ui, scene, target) = with_scene();
    press_pick(&mut ui, scene);
    ui.app_mut().turn_param(target, param!(CONSTANT, "value").index(), 0.4);
    ui.app_mut().close_slider_gesture();
    let before = steps(&ui);
    ui.send(Message::Canvas(CanvasEvent::Scenes {
        module: scene,
        widget: 0,
        action: SceneAction::Press(ScenePart::Store),
    }));
    assert_eq!(steps(&ui), before + 1);
    assert!(on(&ui));
}

/// A module that goes with its picked controls does not end the mode: the count
/// goes down.
#[test]
fn a_removed_module_lowers_the_count() {
    let (mut ui, scene, target) = with_scene();
    let pad = add(&mut ui, &XY_PAD);
    press_pick(&mut ui, scene);
    click(&mut ui, pad, "x");
    assert_eq!(ui.app().alerts.status(), "Picking for Scene: 3 controls. Escape ends.");
    ui.app_mut().session.controller.remove_module(ModuleId(pad)).unwrap();
    ui.app_mut().commit();
    assert!(on(&ui) && ui.app().session.scene.module(pad).is_none());
    assert_eq!(held(&ui, scene), 1);
    assert!(ui.app().session.scene.module(target).is_some());
}

/// A new patch ends the mode, and its line leaves the status line.
#[test]
fn a_new_patch_ends_the_mode() {
    let mut ui = Ui::open("verse-and-chorus.ron");
    let scene = ui.app().scenes_here()[0].0;
    press_pick(&mut ui, scene);
    assert!(ui.app().alerts.status().starts_with("Picking for Scene"));
    ui.send(Message::File(crate::FileAction::New));
    assert!(!on(&ui));
    assert!(!ui.app().alerts.status().starts_with("Picking"));
}

/// A control in the Panel pane is picked as the one on the canvas is, and Escape
/// ends the mode from there.
#[test]
fn a_control_in_the_pane_is_picked() {
    let mut ui = crate::pane::tests::open();
    let scene = add(&mut ui, &SCENE);
    press_pick(&mut ui, scene);
    for count in [1, 0] {
        let at = ui.pane_control("Cutoff");
        let _ = ui.move_to(at);
        let _ = ui.press();
        let _ = ui.release();
        let _ = ui.redraw();
        assert_eq!(held(&ui, scene), count);
    }
    ui.tap(Key::Escape, Modifiers::NONE);
    assert!(!on(&ui));
}

/// Goes to the first control of `module` with Tab and Enter alone, because Escape
/// ends the mode.
fn tab_to(ui: &mut Ui, module: u32) {
    let at_tile = |ui: &mut Ui| ui.canvas_focused_control().is_none() && ui.app().session.selection == [module].into();
    for _ in 0..200 {
        if at_tile(ui) {
            ui.tap(Key::Enter, Modifiers::NONE);
            assert_eq!(ui.canvas_focused_control().map(|(id, _)| id), Some(module));
            return;
        }
        ui.tap(Key::Tab, Modifiers::NONE);
    }
    panic!("Tab does not reach module {module}");
}

/// What the tree says of the part that has the keys, which a screen reader reads.
fn focused(ui: &mut Ui) -> String {
    let tree = crate::parity_tests::tree_text(ui);
    let line = tree.lines().find(|line| line.contains(" focused"));
    line.unwrap_or_else(|| panic!("no focus in {tree}")).to_string()
}

/// The whole way by ear, with the keys alone: every step says something, and a
/// control says in the tree whether the Scene holds it.
#[test]
fn the_whole_way_is_heard() {
    let (mut ui, scene, target) = with_scene();
    let pad = add(&mut ui, &XY_PAD);
    let none = Modifiers::NONE;
    let heard = |ui: &Ui| {
        let alerts = &ui.app().alerts;
        let words = alerts.spoken_words().unwrap_or(alerts.status()).to_string();
        (alerts.spoken().expect("it is spoken"), words)
    };
    // Pick is left of Store, at the end of the row.
    keys_to(&mut ui, scene, 0);
    ui.tap(Key::End, none);
    ui.tap(Key::Left, none);
    ui.tap(Key::Enter, none);
    let start = heard(&ui);
    assert_eq!(start.1, "Picking for Scene: 1 control. Escape ends.");
    // A control that is not in the Scene, and one press for both values.
    tab_to(&mut ui, pad);
    assert!(focused(&mut ui).contains("Not in the Scene"));
    ui.tap(Key::Enter, none);
    let picked = heard(&ui);
    assert_eq!(picked.1, "Added 2 controls to Scene. 3 controls");
    assert_ne!(picked.0, start.0, "a new message");
    assert_eq!(ui.canvas_focused_control(), Some((pad, 0)), "the keys stay");
    assert!(focused(&mut ui).contains("In the Scene"));
    // The one that was there, let go with Space.
    tab_to(&mut ui, target);
    assert!(focused(&mut ui).contains("In the Scene"));
    ui.tap(Key::Space, none);
    let gone = heard(&ui);
    assert!(
        gone.1.starts_with("Removed ") && gone.1.ends_with(" from Scene. 2 controls"),
        "{gone:?}"
    );
    assert!(focused(&mut ui).contains("Not in the Scene"));
    ui.tap(Key::Escape, none);
    assert_eq!(heard(&ui).1, "Picking ended.");
    assert!(!on(&ui));
}

/// What the module `id` holds: its parameters and its data, as text.
fn contents(ui: &Ui, id: u32) -> String {
    let graph = ui.app().session.controller.graph();
    let node = graph.node(ModuleId(id)).expect("the module");
    let data: Vec<_> = (0..node.descriptor.data.len()).map(|slot| node.data(slot)).collect();
    format!("{:?} {data:?}", node.params)
}

/// The note editor changes nothing in Pick mode and says why, by the pointer and
/// by the keys. Escape in it ends the mode.
#[test]
fn the_note_editor_is_safe() {
    let (mut ui, scene, _) = with_scene();
    ui.resize(1280.0, 900.0);
    let notes = add(&mut ui, &kudelma_modules::seq::NOTE_CYCLE);
    ui.app_mut().open_dock(notes);
    let _ = ui.redraw();
    press_pick(&mut ui, scene);
    let before = (contents(&ui, notes), steps(&ui));
    let place = ui.box_of(&crate::dock::editor_id()).center();
    let _ = ui.move_to(place);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!((contents(&ui, notes), steps(&ui)), before, "a click");
    refused(&ui, PICK_SAFE);
    let _ = ui.typewrite("+");
    let _ = ui.redraw();
    assert_eq!((contents(&ui, notes), steps(&ui)), before, "a key");
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(!on(&ui), "Escape ends the mode");
}

/// A chord's Root list changes no chord in Pick mode, and says why.
#[test]
fn a_chord_list_is_safe() {
    let (mut ui, scene, _) = with_scene();
    let chords = add(&mut ui, &kudelma_modules::note::CHORD_SEQUENCER);
    ui.centre_on(chords);
    press_pick(&mut ui, scene);
    let before = (contents(&ui, chords), steps(&ui));
    let list = crate::a11y::tree::tile_id(chords)
        .with("chord")
        .with("root")
        .with("chords");
    ui.a11y_action(&list, accesskit::Action::Focus);
    let _ = ui.redraw();
    let _ = ui.tap(Key::Down, Modifiers::NONE);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Down, Modifiers::NONE);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    ui.a11y_action(&list, accesskit::Action::Increment);
    assert_eq!((contents(&ui, chords), steps(&ui)), before);
    refused(&ui, PICK_SAFE);
}

/// The items of a menu that would change a value are off in Pick mode, and say
/// why. The others act.
#[test]
fn a_menu_is_safe() {
    let (mut ui, scene, _) = with_scene();
    let matrix = add(&mut ui, &kudelma_modules::route::MATRIX);
    ui.centre_on(matrix);
    press_pick(&mut ui, scene);
    let at = crate::crossings::input_tests::cell(&mut ui, matrix, (1, 2), Point::ORIGIN);
    right_click(&mut ui, at);
    let menu = ui.app().menu_model().expect("the cell's menu");
    let item = |label: &str| menu.items.iter().find(|item| item.label == label).expect("an item");
    for label in [crate::crossings::SET_LEVEL, "Mute", crate::menus::RESET_CELL] {
        assert!(item(label).message.is_none(), "{label} is off");
        assert_eq!(item(label).description.as_deref(), Some(PICK_SAFE), "{label}");
    }
    assert!(item("Help").message.is_some());
}

/// A screen reader that asks for a control's list in Pick mode picks the
/// control, as a press does, and no list opens.
#[test]
fn a_request_for_a_list_picks() {
    let (mut ui, scene, _) = with_scene();
    let oscillator = add(&mut ui, &OSCILLATOR);
    ui.centre_on(oscillator);
    press_pick(&mut ui, scene);
    let list = crate::a11y::tree::tile_id(oscillator).with("param").with("shape");
    let before = held(&ui, scene);
    ui.a11y_action(&list, accesskit::Action::Expand);
    let _ = ui.redraw();
    assert_eq!(held(&ui, scene), before + 1);
    let tree = crate::parity_tests::tree_text(&mut ui);
    assert!(!tree.contains("Expanded"), "no list is open: {tree}");
}
