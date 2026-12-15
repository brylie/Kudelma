//! What a screen reader and the keys meet on a step grid in the keys
//! layout: notes by name, the root in words, and pitch order
//! (panel-widgets.md, Step grid, Layouts, Keys).

use crate::ui_test::Ui;
use accesskit::{Action, Role, Toggled};
use loom_ui_core::{Key, UiId};

/// The UI ID of `test.keys`'s grid on module 1.
fn grid() -> UiId {
    crate::a11y::tree::tile_id(1).with("grid").with("scale")
}

/// The UI ID of the cell `note` on that grid.
fn cell(note: usize) -> UiId {
    grid().with("lane").with(0_u64).with(note as u64)
}

/// A window with a `test.keys` module whose root is F sharp, which is off
/// in its set, C major, at 100% zoom.
fn keys() -> Ui {
    let text = r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "test.keys@1", params: {"root": 6.0})])"#;
    let mut ui = Ui::with_app(crate::tests::app_with_text(text));
    ui.centre_on(1);
    ui.zoom_canvas(1.0);
    let _ = ui.redraw();
    ui
}

/// Presses and lets go of `key`.
fn tap(ui: &mut Ui, key: Key) {
    let _ = ui.key_down(key, false);
    let _ = ui.key_up(key);
}

/// Each key is a switch named for its note, the grid says which notes are
/// on, and the root says so, though it is off.
#[test]
fn each_key_is_a_switch_named_for_its_note() {
    let mut ui = keys();
    let tree = ui.a11y_tree();
    let said = format!("{:?}", tree.node_by_id(&grid()).description());
    assert!(said.contains("Notes on: C, D, E, F, G, A, B"), "{said}");
    let names = [
        "C",
        "C sharp",
        "D",
        "E flat",
        "E",
        "F",
        "F sharp",
        "G",
        "A flat",
        "A",
        "B flat",
        "B",
    ];
    for (note, name) in names.into_iter().enumerate() {
        let node = tree.node_by_id(&cell(note));
        assert_eq!(node.role(), Role::Switch);
        assert_eq!(node.name(), Some(format!("Scale, {name}").as_str()));
        let on = if [1, 3, 6, 8, 10].contains(&note) {
            Toggled::False
        } else {
            Toggled::True
        };
        assert_eq!(node.toggled(), Some(on), "{name}");
        let words = node.description().unwrap_or_default();
        assert_eq!(words.contains("Root."), note == 6, "{name}: {words}");
    }
}

/// Left and Right go in pitch order, upper keys included, and stop at the
/// ends; Space and a reader's Click flip the key.
#[test]
fn the_arrows_go_in_pitch_order() {
    let mut ui = keys();
    ui.a11y_action(&cell(3), Action::Focus);
    let _ = ui.redraw();
    for note in [4, 5, 6, 7] {
        tap(&mut ui, Key::Right);
        let _ = ui.redraw();
        assert_eq!(ui.a11y_tree().focused().ui_id(), Some(&cell(note)));
    }
    for _ in 0..9 {
        tap(&mut ui, Key::Left);
    }
    let _ = ui.redraw();
    assert_eq!(ui.a11y_tree().focused().ui_id(), Some(&cell(0)));
    tap(&mut ui, Key::Space);
    let _ = ui.redraw();
    assert_eq!(ui.a11y_tree().node_by_id(&cell(0)).toggled(), Some(Toggled::False));
    ui.a11y_action(&cell(1), Action::Click);
    let _ = ui.redraw();
    assert_eq!(ui.a11y_tree().node_by_id(&cell(1)).toggled(), Some(Toggled::True));
}

/// The canvas sizes a keys grid as loom-core does, so the panel's room for
/// it and its picture agree.
#[test]
fn the_canvas_sizes_the_keys_as_the_registry_does() {
    let ui = keys();
    let tile = ui.app().session.scene.module(1).unwrap();
    let loom_canvas::WidgetViewKind::Grid(view) = &tile.panel.widgets[0].kind else {
        panic!("the keys");
    };
    let d = &loom_modules::test_modules::KEYS;
    assert_eq!(view.layout, loom_canvas::GridLayout::Keys);
    assert_eq!(view.size(), d.widget_size(&d.panel.widgets[0]));
}
