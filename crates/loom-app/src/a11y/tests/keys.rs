//! What a screen reader meets on the Keys widget: a toolbar named by its
//! module and the notes it plays, with a toggle button per key named by its
//! note and state; a click latches a key (panel-widgets.md, Keys).

use super::{reader, request, widget_id};
use crate::a11y::tree::{Piece, piece_id};
use crate::ui_test::Ui;
use accesskit::{Action, Role, Toggled};
use loom_canvas::WidgetViewKind;
use loom_core::{ModuleId, param};
use loom_modules::ui;

/// The Keyboard alone on a patch, drawn, its module ID 1.
fn keyboard() -> Ui {
    let patch = crate::module_view::hollow(&ui::KEYBOARD);
    let app = crate::module_sheet::open(patch, crate::preferences::ReducedMotion::Off).expect("the Keyboard opens");
    let mut ui = Ui::with_app(app);
    let _ = ui.redraw();
    ui
}

/// The hold of key `key`, counted from 0 at C.
fn hold(ui: &Ui, key: usize) -> f32 {
    let node = ui
        .app()
        .session
        .controller
        .graph()
        .node(ModuleId(1))
        .expect("the Keyboard");
    // The 12 holds are in a run from `key1` (panel-widgets.md, Keys).
    node.params[param!(ui::KEYBOARD, "key1").index() + key]
}

/// The toolbar says the notes and how many keys are held; each key is a
/// toggle button named by its note; a screen reader's click latches E,
/// which then says so and is pressed.
#[test]
fn the_keys_are_a_toolbar_of_toggle_buttons() {
    let mut ui = keyboard();
    let keys = widget_id(ui.app(), 1, 0);
    let tree = ui.a11y_tree();
    let toolbar = tree.node_by_id(&keys);
    assert_eq!(toolbar.role(), Role::Toolbar);
    assert_eq!(toolbar.name(), Some("Keyboard, C4 to B4"));
    assert_eq!(toolbar.description(), Some("0 keys held"));
    assert_eq!(toolbar.children().len(), 12, "one button per key");
    let key = |at: usize| piece_id(&keys, &WidgetViewKind::Keys, Piece::Key(at));
    let c_sharp = tree.node_by_id(&key(1));
    assert_eq!(c_sharp.role(), Role::Button);
    assert_eq!(c_sharp.name(), Some("C sharp 4"));
    assert_eq!(c_sharp.toggled(), Some(Toggled::False));
    assert!(c_sharp.offers(Action::Click));

    let e = tree.node_by_id(&key(4)).node_id();
    let _ = reader(&mut ui, request(Action::Click, e, None));
    assert_eq!(hold(&ui, 4), 1.0, "a click latches E");
    let tree = ui.a11y_tree();
    let e = tree.node_by_id(&key(4));
    assert_eq!(e.name(), Some("E4, latched"));
    assert_eq!(e.toggled(), Some(Toggled::True));
    assert_eq!(tree.node_by_id(&keys).description(), Some("1 key held"));
}
