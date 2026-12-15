//! The larger view of a step grid, through the headless `Ui`: every step in
//! blocks, the keys, the readout, the scrolling, and how it opens
//! (panel-widgets.md, Step grid, In the larger view).

use super::*;
use loom_canvas::{GridPlace, GridView};
use loom_ui_core::{Rect, ScrollDelta};

/// The widget of the step grid on the slot `slot` of module 1.
fn grid_of(ui: &Ui, slot: &str) -> usize {
    let graph = ui.app().session.controller.graph();
    let widgets = graph.node(ModuleId(1)).expect("the module").descriptor.panel.widgets;
    (widgets.iter())
        .position(|widget| {
            matches!(widget.kind, loom_core::WidgetKind::Grid { .. }) && widget.data_slot() == Some(slot)
        })
        .expect("a grid on the slot")
}

/// Opens the larger view of `slot`'s grid in a window of `size`.
fn open_in(slot: &str, (width, height): (f32, f32)) -> Ui {
    let mut ui = sequence(Pattern::empty());
    ui.resize(width, height);
    let widget = grid_of(&ui, slot);
    ui.send(Message::OpenLarger { tile: 1, widget });
    settle(&mut ui);
    ui
}

/// Lets the view take its focus request and lay itself out.
fn settle(ui: &mut Ui) {
    for _ in 0..3 {
        let _ = ui.redraw();
        let _ = ui.wake_after(std::time::Duration::from_millis(1));
    }
}

/// The larger view's grid as it draws it, and where, in its own units.
fn drawn(ui: &Ui) -> (GridView, Rect) {
    let larger = &ui.app().session.larger;
    let widget = larger.shown.as_ref().expect("open").widget;
    let tile = larger.scene.module(1).expect("the tile");
    match &tile.panel.widgets[widget].kind {
        WidgetViewKind::Grid(view) => (GridView::clone(view), tile.widget_bounds(widget).expect("shown")),
        _ => panic!("the larger view shows the grid"),
    }
}

/// Where cell `(lane, step)` is drawn, in the window, in view or not.
fn cell(ui: &mut Ui, lane: usize, step: usize) -> Rect {
    let (view, rect) = drawn(ui);
    let cell = view.cell_rect(GridPlace::new(rect.position(), 0), lane, step);
    ui.view(View::Larger).expect("open").rect_to_window(cell)
}

/// The reader's ID of cell `(lane, step)` of `slot`'s grid.
fn cell_id(slot: &str, lane: u64, step: u64) -> UiId {
    let grid = body_id().with(1_u64).with("grid").with(slot);
    grid.with("lane").with(lane).with(step)
}

/// The body of the larger view, in the window.
fn body(ui: &mut Ui) -> Rect {
    ui.box_of(&body_id())
}

/// Turns the wheel by `y` pixels under the pointer.
fn wheel(ui: &mut Ui, y: f32) {
    let event = loom_ui_core::PointerEvent::Scrolled(ScrollDelta::Pixels { x: 0.0, y });
    let _ = ui.step(&[crate::ui_test::Input::pointer(event)]);
    settle(ui);
}

/// What the readout says.
fn readout(ui: &Ui) -> String {
    let shown = ui.app().session.larger.shown.as_ref().expect("open");
    ui.app().larger_readout(shown)
}

/// The larger view draws all 64 steps of the slot in blocks, with a node
/// for each, while the tile still draws 16 across.
#[test]
fn the_larger_grid_has_every_step_and_the_tile_stays() {
    let mut ui = open_in("length", (1440.0, 900.0));
    let (view, _) = drawn(&ui);
    assert_eq!((view.across, view.blocks()), (64, 4));
    assert_eq!(ui.app().session.larger.zoom, 1.0);
    let last = cell(&mut ui, 7, 63);
    assert!(last.width >= 24.0 && last.height >= 24.0, "{last:?}");
    let widget = grid_of(&ui, "length");
    let tile = ui.app().session.scene.module(1).expect("the tile");
    match &tile.panel.widgets[widget].kind {
        WidgetViewKind::Grid(view) => assert!(view.across == 16 && !view.larger),
        _ => panic!("the tile's grid"),
    }
}

/// One block draws as large as fits, up to 1.5 and never below 100%, and a
/// grid of more blocks at 100% however much room there is.
#[test]
fn one_block_draws_larger_where_it_fits() {
    let blocks = open_in("length", (2600.0, 2600.0));
    assert_eq!(blocks.app().session.larger.zoom, 1.0);
    let ui = open_in("scale", (1440.0, 900.0));
    assert_eq!(ui.app().session.larger.zoom, crate::style::LARGER_ZOOM);
    let ui = open_in("scale", (700.0, 420.0));
    let zoom = ui.app().session.larger.zoom;
    assert!((1.0..crate::style::LARGER_ZOOM).contains(&zoom), "{zoom}");
}

/// The view opens with the keys inside the grid, on the first cell, and the
/// readout says it.
#[test]
fn it_opens_on_a_cell_and_says_it() {
    let mut ui = open_in("length", (1440.0, 900.0));
    assert_eq!(readout(&ui), "Row 1, step 1 of 64, off");
    let focused = ui.a11y_tree().focused().ui_id().cloned();
    assert_eq!(focused, Some(cell_id("length", 0, 0)));
    tap(&mut ui, Key::Space);
    settle(&mut ui);
    assert_eq!(readout(&ui), "Row 1, step 1 of 64, on");
    tap(&mut ui, Key::Down);
    settle(&mut ui);
    assert_eq!(readout(&ui), "Row 2, step 1 of 64, off");
}

/// Left and Right go through the steps across a block's edge, and one
/// Escape closes the view, with no cell grabbed.
#[test]
fn the_arrows_cross_the_blocks_and_escape_closes() {
    let mut ui = open_in("length", (1440.0, 900.0));
    for _ in 0..16 {
        tap(&mut ui, Key::Right);
    }
    settle(&mut ui);
    assert_eq!(readout(&ui), "Row 1, step 17 of 64, off");
    tap(&mut ui, Key::Left);
    settle(&mut ui);
    assert_eq!(readout(&ui), "Row 1, step 16 of 64, off");
    tap(&mut ui, Key::Escape);
    settle(&mut ui);
    assert!(!is_open(&ui));
}

/// Eight lanes of 64 steps are taller than the view: the wheel alone
/// scrolls it down, and no farther than its last block.
#[test]
fn the_wheel_scrolls_the_blocks() {
    let mut ui = open_in("length", (1440.0, 900.0));
    let view = body(&mut ui);
    let before = cell(&mut ui, 0, 0);
    let _ = ui.move_to(view.center());
    wheel(&mut ui, -100.0);
    let after = cell(&mut ui, 0, 0);
    assert_eq!((after.x, after.y), (before.x, before.y - 100.0));
    wheel(&mut ui, -9000.0);
    let last = cell(&mut ui, 7, 63);
    let end = view.y + view.height;
    assert!(last.y + last.height <= end && last.y + last.height > end - 10.0);
}

/// A key that moves to a cell out of view scrolls it whole into view, and a
/// press scrolls nothing. The press also checks that the canvas under the
/// view does not answer the click's double-click wait on every turn: the
/// harness fails a turn that never ends.
#[test]
fn a_key_scrolls_its_cell_into_view_and_a_press_does_not() {
    let mut ui = open_in("length", (1440.0, 900.0));
    let view = body(&mut ui);
    for _ in 0..7 {
        tap(&mut ui, Key::Down);
    }
    tap(&mut ui, Key::End);
    settle(&mut ui);
    let last = cell(&mut ui, 7, 63);
    assert!(
        last.y >= view.y && last.y + last.height <= view.y + view.height,
        "{last:?} in {view:?}"
    );
    // Scrolled so the top edge cuts a cell, a press on that cell acts and
    // moves nothing.
    let (lane, step) = (2, 16);
    let top = cell(&mut ui, lane, step).y;
    let _ = ui.move_to(view.center());
    wheel(&mut ui, view.y - top - 15.0);
    let before = cell(&mut ui, lane, step);
    assert!(before.y < view.y && before.y + before.height > view.y, "{before:?}");
    let _ = ui.move_to(Point::new(before.center_x(), before.y + before.height - 3.0));
    let _ = ui.press();
    let _ = ui.release();
    settle(&mut ui);
    assert!(readout(&ui).ends_with("on"), "{}", readout(&ui));
    assert_eq!(cell(&mut ui, lane, step), before);
}

/// A click on the grid's expand mark opens the view, and the mark's node is
/// a "Larger view" button after the lanes.
#[test]
fn the_grid_s_expand_mark_opens_it() {
    let mut ui = sequence(Pattern::empty());
    let grid = crate::a11y::tree::tile_id(1).with("grid").with("length");
    let button = grid.clone().with("expand");
    let tree = ui.a11y_tree();
    let node = tree.node_by_id(&button);
    assert_eq!((node.role(), node.name()), (Role::Button, Some("Larger view")));
    let group = tree.node_by_id(&grid);
    assert!(
        group
            .description()
            .is_some_and(|text| text.ends_with("opens a larger view."))
    );
    assert_eq!(group.children().last().and_then(|last| last.ui_id()), Some(&button));
    ui.resize(1600.0, 1600.0);
    ui.centre_on(1);
    settle(&mut ui);
    let widget = grid_of(&ui, "length");
    let mark = {
        let tile = ui.app().session.scene.module(1).expect("the tile");
        let WidgetViewKind::Grid(view) = &tile.panel.widgets[widget].kind else {
            panic!("the grid");
        };
        let rect = tile.widget_bounds(widget).expect("shown");
        view.expand(rect, 12.0).expect("a mark").center()
    };
    let at = ui.canvas().to_window(mark);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    settle(&mut ui);
    assert!(is_open(&ui));
    let mut ui = sequence(Pattern::empty());
    ui.a11y_action(&button, Action::Click);
    settle(&mut ui);
    assert!(is_open(&ui));
}

/// An edit past the tile's 16 steps is written to the slot, and closing the
/// view leaves the tile's own scroll where it was.
#[test]
fn an_edit_in_a_later_block_is_the_slot_s() {
    let mut ui = open_in("length", (1440.0, 900.0));
    let widget = grid_of(&ui, "length");
    ui.a11y_action(&cell_id("length", 2, 40), Action::Click);
    settle(&mut ui);
    let data = ui
        .app()
        .session
        .data_widgets
        .views_in(View::Larger)
        .grid(1, widget)
        .cloned();
    assert!(data.expect("the larger grid").lanes[2][40].on);
    tap(&mut ui, Key::Escape);
    settle(&mut ui);
    assert!(!is_open(&ui));
    let views = ui.app().session.data_widgets.views_in(View::Canvas);
    assert_eq!(views.first(1, widget), 0);
}

/// A screen reader's Click and Focus act on a cell of the larger view, one
/// below the view's edge too, and the curve's parts take Focus there.
#[test]
fn a_reader_acts_inside_the_larger_view() {
    let mut ui = open_in("length", (1440.0, 900.0));
    ui.a11y_action(&cell_id("length", 7, 63), Action::Focus);
    settle(&mut ui);
    assert_eq!(readout(&ui), "Row 8, step 64 of 64, off");
    let (last, view) = (cell(&mut ui, 7, 63), body(&mut ui));
    assert!(last.y + last.height <= view.y + view.height, "scrolled into view");
    ui.a11y_action(&cell_id("length", 7, 63), Action::Click);
    settle(&mut ui);
    assert_eq!(readout(&ui), "Row 8, step 64 of 64, on");
    let mut ui = opened();
    let point = body_id().with(1_u64).with("curve").with("shape").with("point");
    let point = point.with(0_u64).with("level");
    ui.a11y_action(&point, Action::Focus);
    settle(&mut ui);
    let tree = ui.a11y_tree();
    assert_eq!(tree.focused().ui_id(), Some(&point));
}

/// 4 lanes of 64 steps show whole in a window of 1440 by 900, the case the
/// design is sized for.
#[test]
fn four_lanes_of_64_fit_a_window_900_high() {
    let mut ui = open_in("length", (1440.0, 900.0));
    let (view, _) = drawn(&ui);
    let four = GridView {
        lanes: view.lanes[..4].to_vec(),
        ..view
    };
    let size = four.larger_size().expect("a larger grid");
    let room = body(&mut ui);
    let margin = 2.0 * crate::style::LARGER_GRID_MARGIN;
    assert!(size.height + margin <= room.height, "{size:?} in {room:?}");
    let place = GridPlace::new(Point::ORIGIN, 0);
    assert!(four.cell_rect(place, 3, 63).y < size.height);
}

/// The larger view of a set of notes is the same piano, larger, and its
/// readout gives the note's name and says the root.
#[test]
fn the_larger_keys_say_their_notes() {
    let text = r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "test.keys@1")])"#;
    let mut ui = Ui::with_app(crate::tests::app_with_text(text));
    ui.resize(1440.0, 900.0);
    ui.centre_on(1);
    let _ = ui.redraw();
    let button = crate::a11y::tree::tile_id(1).with("grid").with("scale").with("expand");
    ui.a11y_action(&button, Action::Click);
    settle(&mut ui);
    assert!(is_open(&ui));
    assert_eq!(readout(&ui), "Scale, C, on, root");
    let _ = ui.key_down(Key::Right, false);
    settle(&mut ui);
    assert_eq!(readout(&ui), "Scale, C sharp, off");
    let (view, _) = drawn(&ui);
    assert_eq!(view.layout, loom_canvas::GridLayout::Keys);
}
