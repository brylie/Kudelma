//! Two-way boxes on tiles, as the pointer, the keyboard, and a screen
//! reader meet them, on `test.two-way` (panel-widgets.md, Two-way box).

use crate::Message;
use crate::a11y::tree::tile_id;
use crate::ui_test::{Ui, key_press, key_released};
use accesskit::{Action, Role};
use kudelma_core::{ModuleId, param};
use kudelma_modules::test_modules::TWO_WAY;
use kudelma_ui_core::{Key, Modifiers, UiId};

/// A window on `sine.ron` with a `test.two-way` module, selected and in
/// view.
fn with_two_way() -> (Ui, u32) {
    let mut ui = Ui::open("sine.ron");
    let id = ui
        .app_mut()
        .session
        .controller
        .add_module(&TWO_WAY)
        .expect("a test module");
    ui.app_mut().commit();
    ui.send(Message::Canvas(kudelma_canvas::CanvasEvent::Select(vec![id.0])));
    let _ = ui.redraw();
    ui.centre_on(id.0);
    (ui, id.0)
}

/// The UI ID of the two-way box for Time mode.
fn time_mode(module: u32) -> UiId {
    tile_id(module).with("param").with("time_mode")
}

/// Clicks the middle of the Time mode box on the canvas.
fn click(ui: &mut Ui, module: u32) {
    let at = ui.control(module, "time_mode");
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
}

/// The stored value of Time mode.
fn stored(ui: &Ui, module: u32) -> f32 {
    let node = ui.app().session.controller.graph().node(ModuleId(module)).unwrap();
    node.params[param!(TWO_WAY, "time_mode").index()]
}

/// A click on a two-way box changes to the other choice at once, with no
/// list, and one undo puts it back.
#[test]
fn a_click_changes_to_the_other_choice_in_one_undo_step() {
    let (mut ui, module) = with_two_way();
    let id = time_mode(module);
    click(&mut ui, module);
    assert_eq!(stored(&ui, module), 1.0, "Notes");
    assert_eq!(ui.a11y_tree().node_by_id(&id).expanded(), None, "no list opens");
    let _ = ui.app_mut().send(Message::Undo);
    assert_eq!(stored(&ui, module), 0.0, "one undo is back to Seconds");
}

/// A double-click is two changes, which ends where it began: it does not
/// reset to the default, as other controls do.
#[test]
fn a_double_click_changes_twice_and_does_not_reset() {
    let (mut ui, module) = with_two_way();
    click(&mut ui, module);
    let at = ui.control(module, "time_mode");
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.press();
    let _ = ui.release();
    assert_eq!(stored(&ui, module), 1.0, "three clicks: Notes, not the default");
}

/// Focused, Down and Right pick the second choice and Up and Left the first,
/// stopping at the ends; Space and Enter change to the other choice, and a
/// held key changes it once.
#[test]
fn the_keys_set_its_ends_and_space_changes_it_once() {
    let (mut ui, module) = with_two_way();
    let id = time_mode(module);
    ui.a11y_action(&id, Action::Focus);
    let none = Modifiers::NONE;
    for (key, now) in [
        (Key::Down, 1.0),
        (Key::Down, 1.0),
        (Key::Up, 0.0),
        (Key::Up, 0.0),
        (Key::Right, 1.0),
        (Key::Left, 0.0),
    ] {
        let _ = ui.tap(key, none);
        assert_eq!(stored(&ui, module), now, "{key:?}");
    }
    let _ = ui.tap(Key::Space, none);
    assert_eq!(stored(&ui, module), 1.0, "Space");
    let _ = ui.tap(Key::Enter, none);
    assert_eq!(stored(&ui, module), 0.0, "Enter");
    let _ = ui.step(&[key_press(Key::Space, none, None, false)]);
    for _ in 0..3 {
        let _ = ui.step(&[key_press(Key::Space, none, None, true)]);
    }
    let _ = ui.step(&[key_released(Key::Space, none)]);
    assert_eq!(stored(&ui, module), 1.0, "a held Space changes it once");
}

/// A screen reader meets a button named by its caption and choice, "Time
/// mode: Seconds", with "Press for Notes." as its description and no
/// pressed state. A Click changes it, and its name follows.
#[test]
fn a_screen_reader_meets_a_button_whose_name_follows_the_choice() {
    let (mut ui, module) = with_two_way();
    let id = time_mode(module);
    let tree = ui.a11y_tree();
    let node = tree.node_by_id(&id);
    assert_eq!((node.role(), node.name()), (Role::Button, Some("Time mode: Seconds")));
    assert_eq!(node.description(), Some("Press for Notes."));
    assert_eq!(node.toggled(), None, "no pressed state");
    assert!(node.offers(Action::Click) && !node.offers(Action::Expand));
    assert!(node.children().is_empty(), "no options inside");

    ui.a11y_action(&id, Action::Click);
    assert_eq!(stored(&ui, module), 1.0);
    let tree = ui.a11y_tree();
    let node = tree.node_by_id(&id);
    assert_eq!(node.name(), Some("Time mode: Notes"));
    assert_eq!(node.description(), Some("Press for Seconds."));
}
