//! The larger view of a curve, through the headless `Ui`: how it opens and
//! closes, where the keys go, and that its widget is the tile's own
//! (panel-widgets.md, Larger view and The editor host; ADR-0079).

use super::{body_id, close_id};
use crate::Message;
use crate::canvas::View;
use crate::input_owner::InputOwner;
use crate::ui_test::Ui;
use accesskit::{Action, Role};
use loom_canvas::{CanvasEvent, WidgetViewKind};
use loom_core::{ModuleId, Pattern, SlotData, data_index};
use loom_modules::test_modules;
use loom_ui_core::{Key, Modifiers, Point, UiId};
use std::sync::Arc;

/// The "shape" curve of `test.sequence`: widget 6 of module 1, so a test
/// that passes is not one that only works for widget 0.
const SHAPE: (u32, usize) = (1, 6);

/// `test.sequence` alone, with `pattern` in its grid, centred at 100%, as
/// the reader's grid tests open it.
fn sequence(pattern: Pattern) -> Ui {
    let text = r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "test.sequence@1")])"#;
    let mut app = crate::tests::app_with_text(text);
    let slot = data_index!(test_modules::SEQUENCE, "pattern");
    app.session
        .controller
        .set_data_all(vec![(ModuleId(1), slot, SlotData::Pattern(Arc::new(pattern)))])
        .unwrap();
    let session = &mut app.session;
    session
        .data_widgets
        .refresh(&session.controller, &session.hierarchy, None);
    let mut ui = Ui::with_app(app);
    ui.centre_on(1);
    ui.zoom_canvas(1.0);
    let _ = ui.redraw();
    ui
}

/// The curve's group in the reader's tree, on the canvas.
fn shape() -> UiId {
    crate::a11y::tree::tile_id(1).with("curve").with("shape")
}

/// `test.sequence` with the keys on its "shape" curve, outside it.
fn on_the_shape() -> Ui {
    let mut ui = sequence(Pattern::empty());
    ui.a11y_action(&shape(), Action::Focus);
    let _ = ui.redraw();
    assert_eq!(ui.app().a11y.focus_in(View::Canvas), Some(SHAPE));
    ui
}

/// `on_the_shape`, then Ctrl+Enter (Cmd+Return on a Mac).
fn opened() -> Ui {
    let mut ui = on_the_shape();
    let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
    let _ = ui.redraw();
    let _ = ui.wake_after(std::time::Duration::from_millis(1));
    ui
}

/// Presses and lets go of `key` with no modifier.
fn tap(ui: &mut Ui, key: Key) {
    let _ = ui.tap(key, Modifiers::NONE);
    let _ = ui.redraw();
}

/// True while the larger view is open.
fn is_open(ui: &Ui) -> bool {
    ui.app().session.larger.shown.is_some()
}

/// Ctrl+Enter on a focused curve opens its larger view: a modal dialog
/// named "Curve: " and the module's label, which has the input, with the
/// keys on the same widget, by its own index, inside it.
#[test]
fn ctrl_enter_on_a_curve_opens_its_larger_view() {
    let mut ui = opened();
    let shown = ui.app().session.larger.shown.clone().expect("the larger view is open");
    assert_eq!((shown.module, shown.widget), SHAPE);
    assert_eq!(shown.from, View::Canvas);
    assert!(shown.title.starts_with("Curve: "), "{}", shown.title);
    assert_eq!(ui.app().input_owner(), InputOwner::Larger);
    assert_eq!(ui.app().a11y.focus_in(View::Larger), Some(SHAPE));
    assert!(ui.app().view_has_focus(View::Larger));
    let tree = ui.a11y_tree();
    let dialog = tree.node_by_id(&super::larger_id());
    assert_eq!(dialog.role(), Role::Dialog);
    assert_eq!(dialog.name(), Some(shown.title.as_str()));
    assert_eq!(tree.node_by_id(&close_id()).role(), Role::Button);
}

/// Its scene is the tile with only the curve shown, the curve larger than
/// on the tile, and every other widget kept, hidden, at its index.
#[test]
fn the_larger_view_shows_only_its_widget_at_its_index() {
    let ui = opened();
    let app = ui.app();
    let tile = app.session.larger.scene.module(1).expect("the tile");
    let canvas = app.session.scene.module(1).expect("the canvas's tile");
    assert_eq!(tile.panel.widgets.len(), canvas.panel.widgets.len());
    for (index, widget) in tile.panel.widgets.iter().enumerate() {
        assert_eq!(widget.hidden, index != SHAPE.1, "widget {index}");
    }
    let shown = &tile.panel.widgets[SHAPE.1];
    assert!(matches!(shown.kind, WidgetViewKind::Curve(_)));
    let (width, height) = shown.size();
    let (small_width, small_height) = canvas.panel.widgets[SHAPE.1].size();
    assert!(width > small_width && height > small_height, "{width} by {height}");
}

/// Escape closes it and gives the keys back to the curve on the tile.
#[test]
fn escape_closes_it_and_returns_the_keys() {
    let mut ui = opened();
    tap(&mut ui, Key::Escape);
    assert!(!is_open(&ui));
    assert_eq!(ui.app().input_owner(), InputOwner::Canvas);
    assert_eq!(ui.app().a11y.focus_in(View::Canvas), Some(SHAPE));
    assert!(ui.app().view_has_focus(View::Canvas));
}

/// While a point is grabbed, Escape lets go of it and the view stays open;
/// once nothing inside the curve is selected, Escape closes it.
#[test]
fn escape_lets_go_of_a_grab_first() {
    let mut ui = opened();
    tap(&mut ui, Key::Enter);
    tap(&mut ui, Key::Space);
    tap(&mut ui, Key::Escape);
    assert!(is_open(&ui), "the grab lets go first");
    tap(&mut ui, Key::Escape);
    tap(&mut ui, Key::Escape);
    assert!(!is_open(&ui));
}

/// Tab moves from the curve to Close, and Tab and Shift+Tab from Close go
/// back to the curve: the dialog's two stops wrap.
#[test]
fn tab_wraps_inside_the_dialog() {
    let mut ui = opened();
    tap(&mut ui, Key::Tab);
    assert_eq!(ui.app().focus.as_ref(), Some(&close_id()));
    tap(&mut ui, Key::Tab);
    assert!(ui.app().view_has_focus(View::Larger));
    assert_eq!(ui.app().a11y.focus_in(View::Larger), Some(SHAPE));
    let _ = ui.tap(Key::Tab, Modifiers::SHIFT);
    let _ = ui.redraw();
    assert_eq!(ui.app().focus.as_ref(), Some(&close_id()));
    let _ = ui.tap(Key::Tab, Modifiers::SHIFT);
    let _ = ui.redraw();
    assert_eq!(ui.app().a11y.focus_in(View::Larger), Some(SHAPE));
    assert!(is_open(&ui));
}

/// Close closes it, from the reader's Click as from the pointer.
#[test]
fn close_closes_it() {
    let mut ui = opened();
    ui.a11y_action(&close_id(), Action::Click);
    let _ = ui.redraw();
    assert!(!is_open(&ui));
    assert_eq!(ui.app().a11y.focus_in(View::Canvas), Some(SHAPE));
}

/// A press outside the dialog closes it, and is taken: the canvas beneath
/// selects nothing.
#[test]
fn a_press_outside_closes_it_and_selects_nothing() {
    let mut ui = opened();
    let before = ui.app().session.selection.clone();
    let _ = ui.move_to(Point::new(4.0, 4.0));
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
    assert!(!is_open(&ui));
    assert_eq!(ui.app().session.selection, before);
}

/// A drag that starts on the curve and ends outside the dialog does not
/// close it.
#[test]
fn a_drag_from_inside_to_outside_does_not_close_it() {
    let mut ui = opened();
    let body = ui.places().larger.expect("the larger view's body").bounds;
    let _ = ui.drag(body.center(), Point::new(4.0, 4.0), 6);
    let _ = ui.redraw();
    assert!(is_open(&ui));
}

/// An edit in the larger view is the tile's: a point grabbed and moved up
/// there changes the module's "shape" data, which the tile then shows.
#[test]
fn an_edit_in_the_larger_view_changes_the_tile() {
    let mut ui = opened();
    let slot = data_index!(test_modules::SEQUENCE, "shape");
    let data = |ui: &Ui| {
        format!(
            "{:?}",
            ui.app()
                .session
                .controller
                .graph()
                .node(ModuleId(1))
                .and_then(|node| node.data(slot))
        )
    };
    let before = data(&ui);
    tap(&mut ui, Key::Enter);
    tap(&mut ui, Key::Space);
    tap(&mut ui, Key::Up);
    tap(&mut ui, Key::Enter);
    assert_ne!(data(&ui), before, "the edit reached the module");
    assert!(is_open(&ui));
}

/// Alt+Enter on a point inside the larger view opens the point's menu over
/// it, which then has the input.
#[test]
fn the_point_menu_opens_over_the_larger_view() {
    let mut ui = opened();
    tap(&mut ui, Key::Enter);
    let _ = ui.tap(Key::Enter, Modifiers::ALT);
    let _ = ui.redraw();
    assert_eq!(ui.app().input_owner(), InputOwner::TileMenu);
    assert!(is_open(&ui));
}

/// Deleting the module closes the view, and the keys go nowhere they
/// cannot.
#[test]
fn deleting_the_module_closes_it() {
    let mut ui = opened();
    ui.send(Message::Canvas(CanvasEvent::Delete(vec![1])));
    let _ = ui.redraw();
    assert!(!is_open(&ui));
    assert_eq!(ui.app().input_owner(), InputOwner::Canvas);
}

/// A larger view opens nothing itself: Ctrl+Enter inside it does not open
/// another, nor the tile's sub-patch.
#[test]
fn ctrl_enter_inside_opens_nothing() {
    let mut ui = opened();
    let shown = ui.app().session.larger.shown.clone();
    let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
    let _ = ui.redraw();
    assert_eq!(ui.app().session.larger.shown, shown);
    assert!(ui.app().view_has_focus(View::Larger));
}

/// The Curve module's larger view keeps the bar's snap: over a Transport
/// in 3/4, its curve snaps across to 12 steps, as on the tile.
#[test]
fn the_larger_view_keeps_the_bars_snap() {
    let text = r#"Patch(version: 1, modules: [
        PatchModule(id: 1, kind: "loom.clock.transport@1", params: {"beats": 3.0}),
        PatchModule(id: 2, kind: "loom.mod.curve@1"),
    ])"#;
    let mut ui = Ui::with_app(crate::tests::app_with_text(text));
    let _ = ui.redraw();
    ui.app_mut().open_larger(View::Canvas, 2, 0);
    let _ = ui.redraw();
    let tile = ui.app().session.larger.scene.module(2).expect("the tile");
    let WidgetViewKind::Curve(curve) = &tile.panel.widgets[0].kind else {
        panic!("the curve");
    };
    assert_eq!(curve.snap, [12, 16]);
    assert!(ui.app().view_has_focus(View::Larger) || ui.app().focus.as_ref() == Some(&body_id()));
}

/// A screen reader meets the curve in the dialog as on the tile: Enter
/// selects its first point, and the reader's focus is that point's slider,
/// inside the dialog's body.
#[test]
fn a_reader_meets_the_curve_inside_the_dialog() {
    let mut ui = opened();
    tap(&mut ui, Key::Enter);
    let tree = ui.a11y_tree();
    let focused = tree.focused();
    let id = focused.ui_id().expect("a focused node").clone();
    assert!(id.is_under(&body_id()) && id != body_id(), "{id:?}");
    assert_eq!(focused.role(), Role::Slider);
}
