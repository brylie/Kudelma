//! What the magnet draws and where its button stands (`docs/design/join.md`,
//! The magnet). What a press on it makes is tested through the window, in
//! the app.

use super::super::tests::{module, widget};
use super::*;
use crate::DataViews;
use crate::data_view::{GridCell, GridData, GridLaneView, GridView, LaneForm};
use crate::scene::{HEADER, ModuleView, PanelView};
use kudelma_ui_core::ScrollDelta;
use std::collections::BTreeSet;

/// The canvas of these tests, in the window. The camera is at 100% zoom, so
/// a place in the window is the same place in the world.
const VIEW: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 800.0,
    height: 600.0,
};

/// Where the tile that is dragged or clicked stands.
const HOME: Point = Point { x: 100.0, y: 300.0 };

/// Tile 1 is the one selected.
fn selected() -> BTreeSet<u32> {
    BTreeSet::from([1])
}

/// A canvas on which an output of tile 1 fits an input of tile 2.
fn canvas<'a>(scene: &'a Scene, selected: &'a BTreeSet<u32>) -> CanvasModel<'a> {
    let check = |from, to| if (from, to) == (1, 2) { vec![(0, 0)] } else { Vec::new() };
    CanvasModel::new(scene, selected).join_check(check, |_| true)
}

/// Tile `id` at `at`.
fn tile(id: u32, at: Point) -> ModuleView {
    ModuleView {
        position: at,
        ..module(id, 0.0)
    }
}

/// Tile 1 at home, and tile 2 `apart` units to its right.
fn two(apart: f32) -> Vec<ModuleView> {
    let first = tile(1, HOME);
    let right = first.bounds().x + first.bounds().width + apart;
    vec![first, tile(2, Point::new(right, HOME.y))]
}

/// Sends one event with the pointer at `at`.
fn send(canvas: &CanvasModel<'_>, state: &mut CanvasInput, event: Event, at: Point) -> Vec<CanvasEvent> {
    let mut out = Reaction::default();
    canvas.on_event(state, Some(&event), Some(at), VIEW, Instant::now(), &mut out);
    out.events
}

/// Sends one pointer event at `at`.
fn point(canvas: &CanvasModel<'_>, state: &mut CanvasInput, event: PointerEvent, at: Point) {
    send(canvas, state, Event::Pointer(event), at);
}

/// Clicks at `at`.
fn click(canvas: &CanvasModel<'_>, state: &mut CanvasInput, at: Point) {
    point(canvas, state, PointerEvent::Moved, at);
    point(canvas, state, PointerEvent::Pressed(PointerButton::Left), at);
    point(canvas, state, PointerEvent::Released(PointerButton::Left), at);
}

/// How opaque the dashed cable is while tile 1 is dragged one step, `apart`
/// units from tile 2. `None` when there is no cable.
fn opacity(apart: f32, reduced: bool) -> Option<f32> {
    let scene = Scene::new(two(apart), Vec::new());
    let selected = selected();
    let canvas = canvas(&scene, &selected).reduced_motion(reduced);
    let mut state = CanvasInput::default();
    let from = HOME + Vector::new(60.0, 4.0);
    point(&canvas, &mut state, PointerEvent::Pressed(PointerButton::Left), from);
    point(&canvas, &mut state, PointerEvent::Moved, from + Vector::new(0.0, GRID));
    let mut overlay = Overlay::default();
    canvas.draw_join(&state, &mut overlay);
    assert!(state.join_button(VIEW).is_none(), "no button while the tile is held");
    overlay.cables.first().map(|cable| cable.colour()[3])
}

/// The cable is faint at the edge of the range and grows to full strength
/// where the tiles are near. With reduced motion it is full or not there.
#[test]
fn the_cables_fade_with_the_distance() {
    let full = opacity(60.0, true).expect("a near neighbour");
    let share = |apart| opacity(apart, false).map(|alpha| alpha / full);
    let faint = DARK.canvas.join.faint;
    let close = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 0.01);
    assert!(close(share(60.0), 1.0));
    assert!(close(share(100.0), 1.0));
    assert!(close(share(150.0), (1.0 + faint) * 0.5), "{:?}", share(150.0));
    assert!(close(share(200.0), faint), "{:?}", share(200.0));
    assert_eq!(share(220.0), None);
    for apart in [100.0, 150.0, 200.0] {
        assert_eq!(opacity(apart, true), Some(full), "{apart} units with reduced motion");
    }
    assert_eq!(opacity(220.0, true), None);
}

/// The button after a click on the header of tile 1, among `tiles`. It is
/// centred on the pointer and never under it, and covers no other tile and
/// no port.
fn button_among(tiles: Vec<ModuleView>) -> Rect {
    let scene = Scene::new(tiles, Vec::new());
    let selected = selected();
    let canvas = canvas(&scene, &selected);
    let mut state = CanvasInput::default();
    let first = scene.module(1).unwrap();
    let at = first.position + Vector::new(60.0, 4.0);
    click(&canvas, &mut state, at);
    let button = state.join_button(VIEW).expect("the click offers a join");
    assert!((button.center_x() - at.x).abs() < 0.01, "{button:?}");
    assert!(!button.contains(at), "{button:?}");
    for other in scene.modules().iter().filter(|other| other.id != 1) {
        assert!(!other.bounds().intersects(button), "{button:?}");
    }
    for (output, count) in [(false, first.inputs.len()), (true, first.outputs.len())] {
        assert!((0..count).all(|index| !first.port_row(output, index).intersects(button)));
    }
    button
}

/// The button stands just above the tile. Where another tile or the edge
/// of the view is in the way it goes under the header, and under the tile
/// when a port is there.
#[test]
fn the_button_goes_where_there_is_room() {
    let lift = DARK.canvas.join.lift;
    let close = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} and {b}");
    let plain = two(60.0);
    let button = button_among(plain.clone());
    close(button.y + button.height, HOME.y - lift);

    // One grid step under another tile.
    let mut covered = plain;
    let above = tile(3, Point::ORIGIN).bounds().height;
    covered.push(tile(3, Point::new(HOME.x, HOME.y - GRID - above)));
    let bottom = covered[0].bounds().y + covered[0].bounds().height;
    close(button_among(covered.clone()).y, bottom + lift);
    // With no input, the left half of its first row is free.
    covered[0].inputs.clear();
    close(button_among(covered).y, HOME.y + HEADER);

    // At the top of the view.
    let mut high = two(60.0);
    for tile in &mut high {
        tile.position.y = 10.0;
    }
    let bottom = high[0].bounds().y + high[0].bounds().height;
    close(button_among(high).y, bottom + lift);
}

/// Shift and the wheel scroll a step grid, and the button goes away. A
/// wheel that zooms the canvas leaves it.
#[test]
fn a_wheel_that_scrolls_a_grid_takes_the_button_away() {
    let mut tiles = two(60.0);
    let grid = GridView {
        layout: Default::default(),
        lanes: vec![GridLaneView {
            label: "Gate".into(),
            form: LaneForm::Gates,
            kind: None,
        }],
        across: 4,
        steps: 4,
        larger: false,
        notes: crate::NoteSet::No,
        names: crate::data_view::LABEL_UNITS,
        scrolls: true,
        picker: false,
        under_face: false,
        adds: false,
    };
    tiles[0].panel = PanelView {
        width: 11,
        height: 8,
        widgets: vec![widget(WidgetViewKind::Grid(Box::new(grid)), 0)],
        ..PanelView::default()
    };
    let scene = Scene::new(tiles, Vec::new());
    let mut data = DataViews::default();
    data.set(
        1,
        0,
        GridData {
            lanes: vec![vec![GridCell::new(false, 0.0); 12]],
            ..GridData::default()
        },
    );
    let selected = selected();
    let canvas = canvas(&scene, &selected).data(&data);
    let mut state = CanvasInput::default();
    click(&canvas, &mut state, HOME + Vector::new(60.0, 4.0));
    assert!(state.join_button(VIEW).is_some());

    let over = scene.module(1).unwrap().widget_bounds(0).unwrap().center();
    let wheel = |y| Event::Pointer(PointerEvent::Scrolled(ScrollDelta::Lines { x: 0.0, y }));
    send(&canvas, &mut state, wheel(1.0), over);
    assert_ne!(state.camera.zoom, 1.0);
    assert!(state.join_button(VIEW).is_some(), "a zoom leaves it");
    send(&canvas, &mut state, wheel(-1.0), over);

    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    send(&canvas, &mut state, Event::Key(KeyEvent::ModifiersChanged(shift)), over);
    assert!(state.join_button(VIEW).is_some(), "Shift alone leaves it");
    let events = send(&canvas, &mut state, wheel(-1.0), over);
    assert!(
        (events.iter()).any(|event| matches!(event, CanvasEvent::GridScrolled { .. })),
        "{events:?}"
    );
    assert!(state.join_button(VIEW).is_none());
}

/// A tile that MIDI makes larger while it is dragged still offers its join
/// once it is let go, and leaves no cables behind.
#[test]
fn a_tile_that_grew_in_the_drag_still_offers() {
    let selected = selected();
    let mut tiles = two(180.0);
    let scene = Scene::new(tiles.clone(), Vec::new());
    let mut state = CanvasInput::default();
    let from = HOME + Vector::new(60.0, 4.0);
    let to = from + Vector::new(0.0, GRID);
    let before = canvas(&scene, &selected);
    point(&before, &mut state, PointerEvent::Pressed(PointerButton::Left), from);
    point(&before, &mut state, PointerEvent::Moved, to);

    tiles[0].position.y += GRID;
    (tiles[0].panel.width, tiles[0].panel.height) = (14, 4);
    let grown = Scene::new(tiles, Vec::new());
    assert!(grown.module(1).unwrap().bounds().width > scene.module(1).unwrap().bounds().width);
    let after = canvas(&grown, &selected);
    point(&after, &mut state, PointerEvent::Released(PointerButton::Left), to);
    assert!(state.join_button(VIEW).is_some());
    assert!(state.join.pull.is_none());
}

/// Drags tile 1 one step at `zoom`, 60 units from tile 2, and lets it go,
/// and then clicks it: whether cables showed in the drag, and whether the
/// button showed after the drop or the click.
fn offers_at(zoom: f32) -> [bool; 3] {
    let selected = selected();
    let mut tiles = two(60.0);
    let scene = Scene::new(tiles.clone(), Vec::new());
    let mut state = CanvasInput::default();
    state.camera.zoom = zoom;
    let header = HOME + Vector::new(110.0, 10.0);
    let step = Vector::new(0.0, GRID);
    let (from, to) = (state.camera.to_screen(header), state.camera.to_screen(header + step));
    let before = canvas(&scene, &selected);
    point(&before, &mut state, PointerEvent::Pressed(PointerButton::Left), from);
    point(&before, &mut state, PointerEvent::Moved, to);
    let applied = matches!(state.interaction, Interaction::Moving { applied, .. } if applied == step);
    assert!(applied, "the tile moves at {zoom}");
    let mut overlay = Overlay::default();
    before.draw_join(&state, &mut overlay);

    tiles[0].position += step;
    let scene = Scene::new(tiles, Vec::new());
    let after = canvas(&scene, &selected);
    point(&after, &mut state, PointerEvent::Released(PointerButton::Left), to);
    let dropped = state.join_button(VIEW).is_some();
    click(&after, &mut state, to);
    [!overlay.cables.is_empty(), dropped, state.join_button(VIEW).is_some()]
}

/// Zoomed out so far that no port's name can be read, a tile still moves,
/// and the magnet is off: no cables in the drag, and no button after it or
/// after a click.
#[test]
fn zoomed_out_the_magnet_is_off() {
    assert_eq!(offers_at(JOIN_ZOOM * 1.05), [true; 3]);
    for zoom in [JOIN_ZOOM * 0.95, 0.33, 0.2] {
        assert_eq!(offers_at(zoom), [false; 3], "{zoom}");
    }
}

/// A tile that MIDI makes larger, into the way between the dragged tile and
/// its neighbour, takes the offer away in the drag and at the release.
#[test]
fn a_tile_that_grows_between_takes_the_offer_away() {
    let selected = selected();
    for moves_again in [true, false] {
        let mut tiles = two(180.0);
        let gap = tiles[0].bounds().x + tiles[0].bounds().width;
        // Under the ports, between the two.
        let mut small = tile(3, Point::new(gap + GRID, 0.0));
        small.position.y = HOME.y - small.bounds().height - GRID;
        tiles.push(small);
        let scene = Scene::new(tiles.clone(), Vec::new());
        let mut state = CanvasInput::default();
        let from = HOME + Vector::new(60.0, 4.0);
        let to = from + Vector::new(0.0, GRID);
        let before = canvas(&scene, &selected);
        point(&before, &mut state, PointerEvent::Pressed(PointerButton::Left), from);
        point(&before, &mut state, PointerEvent::Moved, to);
        assert!(state.join.pull.as_ref().is_some_and(|pull| pull.sides().len() == 1));

        tiles[0].position.y += GRID;
        (tiles[2].panel.width, tiles[2].panel.height) = (8, 14);
        let grown = Scene::new(tiles, Vec::new());
        let after = canvas(&grown, &selected);
        if moves_again {
            point(&after, &mut state, PointerEvent::Moved, to);
            assert!(state.join.pull.as_ref().is_some_and(|pull| pull.sides().is_empty()));
        }
        point(&after, &mut state, PointerEvent::Released(PointerButton::Left), to);
        assert!(state.join_button(VIEW).is_none());
    }
}

/// At the edge of the view the button is pushed inside, and it finds free
/// room from there.
#[test]
fn a_button_pushed_into_the_view_covers_no_tile() {
    let shift = Vector::new(-290.0, 0.0);
    let mut tiles = two(60.0);
    for tile in &mut tiles {
        tile.position += shift;
    }
    let above = tile(3, Point::ORIGIN).bounds().height;
    tiles.push(tile(3, Point::new(40.0, HOME.y - GRID - above)));
    let scene = Scene::new(tiles, Vec::new());
    let selected = selected();
    let canvas = canvas(&scene, &selected);
    let mut state = CanvasInput::default();
    click(&canvas, &mut state, Point::new(4.0, HOME.y + 4.0));
    let button = state.join_button(VIEW).expect("the click offers a join");
    assert!(button.x >= 0.0);
    for other in scene.modules().iter().filter(|other| other.id != 1) {
        assert!(!other.bounds().intersects(button), "{button:?}");
    }
}
