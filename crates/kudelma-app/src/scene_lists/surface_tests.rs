//! Tests of a Scene's item on the front panel and on the panel of a sub-patch
//! (`docs/design/scene.md`, On the front panel).

use super::tests::{LIST, play, press as press_letter, shown, state, turn, value, with_scene};
use crate::Message;
use crate::canvas::View;
use crate::crossings::input_tests::{labels, pick, right_click};
use crate::crossings::tests::steps;
use crate::pane::tests::{into_panel, tap, toggle};
use crate::surface::app_tests::app_of;
use crate::ui_test::Ui;
use accesskit::{Action, Role};
use kudelma_canvas::{CanvasEvent, SceneAction, SceneListValue, ScenePart, WidgetValue, WidgetViewKind};
use kudelma_core::{ModuleId, SCENE_ITEM_PLACES, SCENE_ITEM_SIZE, input, output, param};
use kudelma_modules::{math::CONSTANT, ui::SCENE};
use kudelma_patch::{FRONT_PANEL, ModulePath, Patch};
use kudelma_ui_core::{Key, Modifiers, Point, UiId};

/// The widgets of the item, when it is the first of its surface.
const BUTTONS: usize = 0;
const FROM: usize = 1;
const BAR: usize = 2;
const TO: usize = 3;

/// The three controls of the bar on the Scene's own tile.
const ON_TILE: [usize; 3] = [1, 2, 3];

/// What the menu of the list says.
const EXPOSE: &str = "Expose Scenes on front panel";

/// The Scene of [`with_scene`] with its item on the front panel, put there from
/// the menu of a letter, and the pane open.
fn on_panel() -> (Ui, u32, u32) {
    let (mut ui, scene, target) = with_scene();
    ui.resize(1700.0, 1000.0);
    play(&mut ui, 8);
    let at = letter_on_tile(&mut ui, scene, 0);
    right_click(&mut ui, at);
    pick(&mut ui, EXPOSE);
    toggle(&mut ui);
    (ui, scene, target)
}

/// Where the letter of `scene` is on the tile `tile`, in the window.
fn letter_on_tile(ui: &mut Ui, tile: u32, scene: usize) -> Point {
    ui.centre_on(tile);
    let rect = (ui.app().session.scene.module(tile).expect("the tile"))
        .widget_bounds(LIST)
        .expect("the list");
    let part = ScenePart::Letter(scene);
    let at = kudelma_canvas::scene_part_rect(rect, &shown(ui, tile), part, crate::canvas::canvas_style());
    ui.canvas().to_window(at.expect("a letter").center())
}

/// Where the button of `scene` is in the pane, in the window.
fn button(ui: &mut Ui, scene: usize) -> Point {
    let rect = (ui.app().session.pane.tile().expect("the panel"))
        .widget_bounds(BUTTONS)
        .expect("the buttons");
    let part = ScenePart::Letter(scene);
    let at = kudelma_canvas::scene_part_rect(rect, &buttons(ui), part, crate::canvas::canvas_style());
    let at = at.expect("a button").center();
    ui.pane().expect("the pane").to_window(at)
}

/// The middle of the item's widget `widget` in the pane, in the window.
fn on_item(ui: &mut Ui, widget: usize) -> Point {
    let tile = ui.app().session.pane.tile().expect("the panel");
    let at = tile.widget_bounds(widget).expect("the widget").center();
    ui.pane().expect("the pane").to_window(at)
}

/// What the buttons on the front panel show.
fn buttons(ui: &Ui) -> SceneListValue {
    shown(ui, FRONT_PANEL.0)
}

/// What the widget `widget` of the front panel shows.
fn on_front(ui: &Ui, widget: usize) -> WidgetValue {
    let values = &ui.app().session.values;
    values.get(FRONT_PANEL.0, widget).cloned().expect("a value")
}

/// The words as a tile and a panel write them.
fn words(list: &SceneListValue) -> String {
    list.words(10_000.0, 13.0)
}

/// Sets a control of the item as one whole gesture.
fn set(ui: &mut Ui, widget: usize, position: f32) {
    ui.send(Message::Pane(CanvasEvent::SetControl {
        module: FRONT_PANEL.0,
        widget,
        part: kudelma_canvas::ControlPart::Main,
        position,
    }));
    ui.app_mut().close_slider_gesture();
    play(ui, 8);
}

/// The patch as Save writes it.
fn text(ui: &Ui) -> String {
    ui.app().current_patch().to_ron().expect("the text")
}

/// Clicks on `at`.
fn click(ui: &mut Ui, at: Point) {
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
}

/// The hint of a letter goes when its menu opens, and does not come back when an
/// item is picked and the pointer is away from the letter.
#[test]
fn the_hint_of_a_letter_goes_with_its_menu() {
    let (mut ui, scene, _) = with_scene();
    ui.resize(1700.0, 1000.0);
    play(&mut ui, 8);
    let at = letter_on_tile(&mut ui, scene, 0);
    let hint = |ui: &Ui| ui.app().session.grid.hint;
    let _ = ui.move_to(at);
    assert!(hint(&ui).is_some_and(|hint| hint.starts_with("Click to go to this scene.")));
    right_click(&mut ui, at);
    let item = ui.a11y_tree().node(EXPOSE).ui_id().cloned().expect("an ID");
    let item = ui.box_of(&item).center();
    click(&mut ui, item);
    let _ = ui.redraw();
    assert!(ui.app().menu_model().is_none(), "the item is picked");
    assert_eq!(hint(&ui), None, "after the pick");
    let _ = ui.move_to(Point::new(1.0, 1.0));
    assert_eq!(hint(&ui), None);
    let _ = ui.move_to(at);
    assert!(hint(&ui).is_some(), "back on the letter");
}

/// Sets a morph of `morph` seconds.
fn seconds(ui: &mut Ui, scene: u32, morph: f32) {
    let c = &mut ui.app_mut().session.controller;
    c.set(ModuleId(scene), param!(SCENE, "unit"), 2.0).unwrap();
    c.set(ModuleId(scene), param!(SCENE, "morph"), morph).unwrap();
    c.set(ModuleId(scene), param!(SCENE, "start_at"), 0.0).unwrap();
}

/// The tile's list and bar show the same as the panel's.
fn agree(ui: &Ui, scene: u32) {
    let (tile, panel) = (shown(ui, scene), buttons(ui));
    assert_eq!(tile.still.names, panel.still.names);
    assert_eq!(
        (tile.still.there, tile.still.coming),
        (panel.still.there, panel.still.coming)
    );
    assert_eq!((words(&tile), tile.changed), (words(&panel), panel.changed));
    let values = &ui.app().session.values;
    let bar = values.get(scene, ON_TILE[1]).expect("the bar");
    assert_eq!(
        (bar.position, &bar.words),
        (on_front(ui, BAR).position, &on_front(ui, BAR).words)
    );
}

/// The item goes on the panel with one step, and comes off with one. Saved and
/// opened again it is the same, and From on the tile says where it went.
#[test]
fn the_scenes_go_on_the_front_panel_as_one_item() {
    let (mut ui, scene, _) = on_panel();
    let panel = &ui.app().session.pane.tile().expect("the panel").panel;
    let kinds = panel.widgets.iter().map(|widget| &widget.kind).collect::<Vec<_>>();
    assert!(
        matches!(
            kinds[..],
            [
                WidgetViewKind::Scenes,
                WidgetViewKind::Select { .. },
                WidgetViewKind::Fader { vertical: false, .. },
                WidgetViewKind::Select { .. }
            ]
        ),
        "{kinds:?}"
    );
    let labels: Vec<_> = panel.widgets.iter().map(|widget| widget.label.as_str()).collect();
    assert_eq!(labels, ["", "From", "Position", "To"]);
    agree(&ui, scene);

    let saved = text(&ui);
    let file = Patch::from_ron(&saved).expect("the file opens");
    assert_eq!(file.exposed.len(), 1);
    let again = Ui::with_app(app_of(&saved));
    assert_eq!(text(&again), saved);

    let count = steps(&ui);
    ui.send(Message::Undo);
    assert!(
        ui.app()
            .session
            .pane
            .tile()
            .is_none_or(|tile| tile.panel.widgets.is_empty())
    );
    ui.send(Message::Redo);
    assert_eq!(steps(&ui), count);
    let at = letter_on_tile(&mut ui, scene, 0);
    right_click(&mut ui, at);
    pick(&mut ui, "Unexpose Scenes on front panel");
    let empty = ui.app().session.hierarchy.surface_items(&ModulePath::root()).is_empty();
    assert!(empty, "all of it comes off");
}

/// A press on a button does what one on the letter does, at once and in one
/// step. The tile and the panel show the same before, on the way, and after.
#[test]
fn a_button_does_what_the_letter_does() {
    let (mut ui, scene, target) = on_panel();
    seconds(&mut ui, scene, 0.5);
    play(&mut ui, 8);
    let count = steps(&ui);
    let at = button(&mut ui, 0);
    let _ = ui.move_to(at);
    let _ = ui.press();
    play(&mut ui, 40);
    assert_eq!(buttons(&ui).still.coming, Some(0), "on press, not on release");
    assert!(
        words(&buttons(&ui)).starts_with("Scene A in "),
        "{}",
        words(&buttons(&ui))
    );
    agree(&ui, scene);
    let _ = ui.release();
    play(&mut ui, 400);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0));
    agree(&ui, scene);
    turn(&mut ui, target, 0.4);
    assert!(words(&buttons(&ui)).ends_with(", changed"));
    agree(&ui, scene);
    assert_eq!(steps(&ui), count + 2, "one for the press, one for the knob");
    ui.send(Message::Undo);
    ui.send(Message::Undo);
    assert_eq!(state(&ui, scene, target), (0.8, 1.0));
    agree(&ui, scene);
}

/// The bar on the panel is the bar: a hand fades there, and From and To take a
/// scene by its name.
#[test]
fn a_hand_fades_on_the_panel() {
    let (mut ui, scene, target) = on_panel();
    press_letter(&mut ui, scene, ScenePart::Add);
    play(&mut ui, 8);
    let options = |ui: &Ui, widget: usize| {
        let panel = &ui.app().session.pane.tile().expect("the panel").panel;
        let WidgetViewKind::Select { options, .. } = &panel.widgets[widget].kind else {
            panic!("a list");
        };
        options[..4].to_vec()
    };
    assert_eq!(options(&ui, FROM), ["Now", "Scene A", "Loud", "Scene C"]);
    let named = |ui: &Ui| [FROM, TO].map(|widget| on_front(ui, widget).text);
    assert_eq!(named(&ui), ["Loud", "Scene C"]);
    // To is the scene that is there, so From takes another one.
    assert_eq!([FROM, TO].map(|widget| on_front(&ui, widget).veiled), [false, true]);
    set(&mut ui, FROM, 1.0);
    assert_eq!(named(&ui), ["Scene A", "Scene C"]);
    set(&mut ui, BAR, 0.0);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0));
    agree(&ui, scene);
}

/// While the Scene's tile is not on screen, its item wakes for what the Scene
/// says, and it moves. With reduced motion the words and the bar take steps
/// together, and a hand moves the bar at once.
#[test]
fn the_panel_moves_while_the_tile_is_away() {
    let (mut ui, scene, _) = on_panel();
    ui.send(Message::Canvas(CanvasEvent::VisibleDisplays(Vec::new())));
    let _ = ui.redraw();
    let watched = ui.app().watched_lights().expect("the item's reads");
    let of = |tile: u32| watched.lights.iter().filter(|entry| entry.light.0 == tile).count();
    assert_eq!((of(scene), of(FRONT_PANEL.0)), (0, 4));

    let reduced = crate::settings::Message::ReducedMotion(crate::preferences::ReducedMotion::On);
    ui.send(Message::Preferences(reduced));
    seconds(&mut ui, scene, 4.0);
    play(&mut ui, 8);
    let at = button(&mut ui, 0);
    click(&mut ui, at);
    play(&mut ui, 8);
    let now = |ui: &Ui| (words(&buttons(ui)), on_front(ui, BAR).position);
    let first = now(&ui);
    play(&mut ui, 30);
    assert_eq!(now(&ui), first, "held between the steps");
    ui.app_mut().clock.advance(std::time::Duration::from_secs(2));
    play(&mut ui, 750);
    let next = now(&ui);
    assert!(next.0 != first.0 && next.1 < first.1 - 0.2, "{first:?} {next:?}");
}

/// No item of a menu names, copies, or removes a scene.
fn no_scene_items(labels: &[String]) {
    for own in ["Rename scene", "Copy scene", "Paste scene", "Remove scene"] {
        assert!(!labels.iter().any(|label| label.starts_with(own)), "{labels:?}");
    }
}

/// Only the scenes are there: no "+", Pick, or Store. No menu
/// changes a scene, and in MIDI learn and in Pick mode a press does
/// nothing.
#[test]
fn nothing_on_the_panel_changes_a_scene() {
    let (mut ui, scene, target) = on_panel();
    assert_eq!(buttons(&ui).row(), [ScenePart::Letter(0), ScenePart::Letter(1)]);
    assert!(buttons(&ui).still.lines.is_empty());
    // In Play a control of the pane has no menu. In Edit mode each place on the
    // item has the one menu of the item.
    let places = |ui: &mut Ui| [button(ui, 0), on_item(ui, FROM), on_item(ui, BAR), on_item(ui, TO)];
    for at in places(&mut ui) {
        right_click(&mut ui, at);
        assert!(ui.app().menu_model().is_none(), "no menu in Play");
    }
    let _ = ui.click_named("Edit panel");
    let _ = ui.redraw();
    for at in places(&mut ui) {
        right_click(&mut ui, at);
        let labels = labels(&ui);
        assert!(labels.iter().any(|label| label == "Unexpose"), "{labels:?}");
        no_scene_items(&labels);
        ui.tap(Key::Escape, Modifiers::NONE);
    }
    let _ = ui.click_named("Edit panel");
    let _ = ui.redraw();
    let at = button(&mut ui, 0);

    let (before, count) = (state(&ui, scene, target), steps(&ui));
    ui.send(Message::Learn(crate::learn::Message::Toggle));
    click(&mut ui, at);
    play(&mut ui, 8);
    ui.send(Message::Learn(crate::learn::Message::Toggle));
    press_letter(&mut ui, scene, ScenePart::Pick);
    click(&mut ui, at);
    play(&mut ui, 8);
    assert_eq!((state(&ui, scene, target), steps(&ui)), (before, count));
    // Nor does what a script sends past the buttons.
    for action in [
        SceneAction::Press(ScenePart::Store),
        SceneAction::Press(ScenePart::Add),
        SceneAction::Rename {
            scene: 0,
            name: "No".into(),
        },
    ] {
        ui.app_mut().scene_action(FRONT_PANEL.0, BUTTONS, action);
    }
    assert_eq!(steps(&ui), count);
}

/// The item is as large with eight scenes as with one, and its four widgets
/// fill it. Core and the canvas agree on the size of the buttons.
#[test]
fn the_item_keeps_its_size() {
    let (mut ui, scene, _) = on_panel();
    let places = |ui: &Ui| {
        let panel = &ui.app().session.pane.tile().expect("the panel").panel;
        let of = |widget: &kudelma_canvas::WidgetView| ((widget.x, widget.y), widget.size());
        (
            panel.width,
            panel.height,
            panel.widgets.iter().map(of).collect::<Vec<_>>(),
        )
    };
    let first = places(&ui);
    assert_eq!((first.0, first.1), SCENE_ITEM_SIZE);
    assert_eq!(first.2, SCENE_ITEM_PLACES);
    for _ in 2..kudelma_core::MAX_SCENES {
        press_letter(&mut ui, scene, ScenePart::Add);
        play(&mut ui, 4);
    }
    assert_eq!(buttons(&ui).row().len(), kudelma_core::MAX_SCENES);
    assert_eq!(places(&ui), first);
    let at = button(&mut ui, 4);
    click(&mut ui, at);
    play(&mut ui, 8);
    assert_eq!(buttons(&ui).still.there, 4, "a button of the second row");
}

/// With the keys alone: the buttons are one stop, the arrows and Enter play
/// them, and From, Position, and To are the next three.
#[test]
fn the_keys_play_the_item() {
    let (mut ui, scene, target) = on_panel();
    let none = Modifiers::NONE;
    into_panel(&mut ui);
    let front = FRONT_PANEL.0;
    let focus = |ui: &mut Ui| ui.app().a11y.focus_in(View::Pane);
    assert_eq!(focus(&mut ui), Some((front, BUTTONS)));
    tap(&mut ui, Key::Left, none);
    tap(&mut ui, Key::Enter, none);
    play(&mut ui, 8);
    assert_eq!(state(&ui, scene, target), (0.2, 0.0));
    for widget in [FROM, BAR, TO] {
        tap(&mut ui, Key::Tab, none);
        assert_eq!(focus(&mut ui), Some((front, widget)));
    }
    ui.tap(Key::Tab, Modifiers { shift: true, ..none });
    let place = value(&ui, scene, param!(SCENE, "position"));
    tap(&mut ui, Key::Right, none);
    tap(&mut ui, Key::Left, none);
    tap(&mut ui, if place > 0.5 { Key::Left } else { Key::Right }, none);
    play(&mut ui, 8);
    assert_ne!(value(&ui, scene, param!(SCENE, "position")), place);
}

/// The ID of the node called `name` under `within`.
fn node(ui: &mut Ui, within: &UiId, name: &str) -> UiId {
    let tree = ui.a11y_tree();
    tree.node_by_id(within).node(name).ui_id().cloned().expect("an ID")
}

/// A screen reader finds a group with the item's name, a button with each whole
/// name, and what the scene does. The names of the two ends are whole too.
#[test]
fn a_screen_reader_hears_whole_names() {
    let (mut ui, scene, target) = on_panel();
    let long = "Second verse, with the drums and no bass at all";
    let rename = SceneAction::Rename {
        scene: 0,
        name: long.into(),
    };
    super::tests::act(&mut ui, scene, rename);
    let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
    let [group, from, bar] = [BUTTONS, FROM, BAR].map(|at| ids.get(FRONT_PANEL.0, at).expect("an ID").clone());
    let tree = ui.a11y_tree();
    let list = tree.node_by_id(&group);
    assert_eq!((list.role(), list.name()), (Role::Group, Some("Scenes")));
    assert_eq!(list.description(), Some("Loud, 2 of 2"));
    let says = |name: &str| list.node(name).description().map(str::to_string);
    assert_eq!((says(long), says("Loud").as_deref()), (None, Some("there")));
    assert_eq!(list.node(long).role(), Role::Button);
    assert_eq!(tree.node_by_id(&from).value(), Some(long));
    assert!(
        tree.node_by_id(&bar)
            .description()
            .is_some_and(|words| words.contains(long))
    );

    turn(&mut ui, target, 0.5);
    let tree = ui.a11y_tree();
    let loud = tree.node_by_id(&group).node("Loud").description().map(str::to_string);
    assert_eq!(loud.as_deref(), Some("there, changed"));
    seconds(&mut ui, scene, 4.0);
    play(&mut ui, 8);
    let first = node(&mut ui, &group, long);
    ui.a11y_action(&first, Action::Click);
    play(&mut ui, 8);
    let tree = ui.a11y_tree();
    assert_eq!(tree.node_by_id(&first).description(), Some("coming"));
}

/// A name that does not fit is whole in the hover text, on a button and on the
/// list of an end.
#[test]
fn a_cut_name_is_whole_on_hover() {
    let (mut ui, scene, _) = on_panel();
    let long = "Second verse, with the drums and no bass at all, twice as long";
    let rename = SceneAction::Rename {
        scene: 0,
        name: long.into(),
    };
    super::tests::act(&mut ui, scene, rename);
    let _ = ui.redraw();
    assert!(ui.pane_text().iter().all(|(text, _)| text != long), "it is cut");
    let first = button(&mut ui, 0);
    let from = (ui.app().session.pane.tile().expect("the panel"))
        .widget_bounds(FROM)
        .expect("From")
        .center();
    let from = ui.pane().expect("the pane").to_window(from);
    for at in [first, from] {
        let _ = ui.move_to(at);
        let _ = ui.redraw();
        let _ = ui.wake_after(kudelma_canvas::HOVER_DELAY + std::time::Duration::from_millis(10));
        let _ = ui.redraw();
        let all: Vec<_> = ui.pane_text().into_iter().map(|(text, _)| text).collect();
        assert!(all.join(" ").contains(long), "{all:?}");
        let _ = ui.move_to(Point::new(1.0, 1.0));
        let _ = ui.redraw();
    }
}

/// A sub-patch with a Scene whose item is on its surface, and again on the front
/// panel.
fn nested() -> String {
    format!(
        r#"Patch(
    version: 1,
    metadata: Metadata(name: "Nested"),
    modules: [
        PatchModule(id: 1, kind: "core.struct.subpatch@1", subpatch: Some("part")),
    ],
    exposed: [Exposed(name: "Show", module: 1, control: "Set")],
    subpatches: {{
        "part": SubPatch(
            metadata: Metadata(name: "Part"),
            modules: [PatchModule(id: 2, kind: "{}")],
            exposed: [Exposed(name: "Set", module: 2, control: "scenes")],
        ),
    }},
)"#,
        SCENE.kind()
    )
}

/// The item on a sub-patch, and exposed again on the front panel, plays the
/// Scene inside. Both show what it does.
#[test]
fn the_item_plays_the_scene_inside_a_sub_patch() {
    let mut ui = Ui::with_app(app_of(&nested()));
    ui.resize(1700.0, 1000.0);
    let inner = {
        let hierarchy = &ui.app().session.hierarchy;
        hierarchy.id_at(&ModulePath::top(1), 2).expect("the Scene").0
    };
    ui.send(Message::OpenLevel(ModulePath::top(1)));
    press_letter(&mut ui, inner, ScenePart::Add);
    seconds(&mut ui, inner, 0.0);
    play(&mut ui, 8);
    ui.send(Message::OpenLevel(ModulePath::root()));
    toggle(&mut ui);
    assert_eq!(buttons(&ui).still.there, 1);
    let at = button(&mut ui, 0);
    click(&mut ui, at);
    play(&mut ui, 8);
    assert_eq!(value(&ui, inner, param!(SCENE, "scene")), 0.0);
    let at = letter_on_tile(&mut ui, 1, 1);
    right_click(&mut ui, at);
    no_scene_items(&labels(&ui));
    ui.tap(Key::Escape, Modifiers::NONE);
    click(&mut ui, at);
    play(&mut ui, 8);
    assert_eq!(value(&ui, inner, param!(SCENE, "scene")), 1.0);
    assert_eq!(shown(&ui, 1).still, buttons(&ui).still);
    let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
    let group = ids.get(FRONT_PANEL.0, BUTTONS).expect("an ID").clone();
    assert_eq!(ui.a11y_tree().node_by_id(&group).name(), Some("Show"));
}

/// A foot switch: a cable into Next goes through the set, and the panel follows.
#[test]
fn a_cable_into_next_moves_the_panel() {
    let (mut ui, scene, _) = on_panel();
    let c = &mut ui.app_mut().session.controller;
    let pedal = c.add_module(&CONSTANT).expect("a built-in module");
    c.set(pedal, param!(CONSTANT, "value"), 0.0).unwrap();
    c.connect_ports(pedal, output!(CONSTANT, "out"), ModuleId(scene), input!(SCENE, "next"))
        .expect("a cable");
    ui.app_mut().commit();
    play(&mut ui, 8);
    let c = &mut ui.app_mut().session.controller;
    c.set(pedal, param!(CONSTANT, "value"), 1.0).unwrap();
    play(&mut ui, 40);
    assert_eq!(buttons(&ui).still.there, 0, "round to the first");
    agree(&ui, scene);
}

/// In Edit mode the item is one: its marks go round all of it.
#[test]
fn the_item_is_one_in_edit_mode() {
    let (mut ui, ..) = on_panel();
    let _ = ui.click_named("Edit panel");
    let _ = ui.redraw();
    let shown = ui.app().pane_shown().and_then(|pane| pane.edit).expect("Edit mode");
    assert_eq!(shown.items.len(), 1);
    let tile = ui.app().session.pane.tile().expect("the panel");
    let all = [BUTTONS, FROM, BAR, TO]
        .into_iter()
        .filter_map(|widget| tile.widget_bounds(widget))
        .reduce(kudelma_ui_core::Rect::union);
    let marks = ui.app().session.pane.edit.marks().expect("the marks");
    assert_eq!(Some(marks.items[0].bounds), all);
}
