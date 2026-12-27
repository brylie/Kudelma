//! Moving tiles over others: the outline of the landing, and what a drag
//! reports (free-places.md).

use super::super::tests::module;
use super::*;
use crate::free_place::is_free;
use crate::scene::ModuleView;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{PointerButton, PointerEvent};
use std::collections::BTreeSet;

/// The canvas of these tests, in the window.
const VIEW: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 800.0,
    height: 600.0,
};

/// Sends one pointer event at `at` in the world, and gives what the canvas reported.
fn send(canvas: &CanvasModel<'_>, state: &mut CanvasInput, event: PointerEvent, at: Point) -> Vec<CanvasEvent> {
    let mut out = Reaction::default();
    let event = Event::Pointer(event);
    let at = state.camera.to_screen(at);
    canvas.handle(state, Some(&event), Some(at), VIEW, Instant::now(), &mut out);
    out.events
}

/// A tile with room on screen on every side.
fn tile(id: u32, x: f32) -> ModuleView {
    ModuleView {
        position: Point::new(x, 15.0 * GRID),
        ..module(id, 0.0)
    }
}

/// A press on the middle of `tile`'s header.
fn press(canvas: &CanvasModel<'_>, state: &mut CanvasInput, tile: &ModuleView) -> Point {
    let at = Point::new(tile.bounds().center_x(), tile.bounds().y + GRID * 0.5);
    send(canvas, state, PointerEvent::Pressed(PointerButton::Left), at);
    at
}

/// What the overlay draws that the canvas at rest does not: the box round
/// the dashes of the landing.
fn outline(canvas: &CanvasModel<'_>, state: &CanvasInput) -> Option<Rect> {
    let mut overlay = Overlay::default();
    canvas.landing_outline(state, state.camera.visible(VIEW.size()), &mut overlay);
    let rects = overlay.edges.iter().map(|shape| {
        let [x, y, width, height] = shape.rect();
        Rect { x, y, width, height }
    });
    rects.reduce(Rect::union)
}

/// The outline shows only while the dragged tile is over a place that is
/// not free, and the release moves the tile to it, before the gesture ends.
#[test]
fn the_outline_stands_where_the_tile_lands() {
    let scene = Scene::new(vec![tile(1, 0.0), tile(2, 20.0 * GRID)], Vec::new());
    let selected = BTreeSet::from([1]);
    let canvas = CanvasModel::new(&scene, &selected);
    let mut state = CanvasInput::default();
    let first = scene.module(1).unwrap();
    let from = press(&canvas, &mut state, first);
    assert_eq!(outline(&canvas, &state), None);
    // One step down is free.
    send(&canvas, &mut state, PointerEvent::Moved, from + Vector::new(0.0, GRID));
    assert_eq!(outline(&canvas, &state), None);
    // The other tile's place is not.
    let over = Vector::new(20.0 * GRID, 0.0);
    send(&canvas, &mut state, PointerEvent::Moved, from + over);
    let landing = outline(&canvas, &state).expect("an outline");
    let other = scene.module(2).unwrap().bounds();
    assert!(is_free(&[landing], &[other]), "{landing:?}");
    assert_eq!(landing.size(), first.bounds().size());
    let events = send(
        &canvas,
        &mut state,
        PointerEvent::Released(PointerButton::Left),
        from + over,
    );
    let delta = landing.position() - (first.bounds().position() + over);
    assert_eq!(
        events,
        [CanvasEvent::Move { ids: vec![1], delta }, CanvasEvent::GestureEnd]
    );
    assert_eq!(outline(&canvas, &state), None);
}

/// Back over the place it left, a tile that overlapped there has no
/// landing: nothing has moved.
#[test]
fn a_drag_back_to_an_old_overlap_moves_nothing() {
    let scene = Scene::new(vec![tile(1, 0.0), tile(2, 2.0 * GRID)], Vec::new());
    let selected = BTreeSet::from([2]);
    let canvas = CanvasModel::new(&scene, &selected);
    let mut state = CanvasInput::default();
    let from = press(&canvas, &mut state, scene.module(2).unwrap());
    send(&canvas, &mut state, PointerEvent::Moved, from + Vector::new(GRID, 0.0));
    assert!(outline(&canvas, &state).is_some());
    send(&canvas, &mut state, PointerEvent::Moved, from);
    assert_eq!(outline(&canvas, &state), None);
    let events = send(&canvas, &mut state, PointerEvent::Released(PointerButton::Left), from);
    assert_eq!(events, [CanvasEvent::GestureEnd]);
}

/// The landing outline is under everything else on the tiles' edges, so the
/// margins of the dragged tile's ports lie over its dashes.
#[test]
fn the_dashes_are_under_the_port_margins() {
    let scene = Scene::new(vec![tile(1, 0.0), tile(2, 20.0 * GRID)], Vec::new());
    let selected = BTreeSet::from([1]);
    let canvas = CanvasModel::new(&scene, &selected);
    let mut state = CanvasInput::default();
    let from = press(&canvas, &mut state, scene.module(1).unwrap());
    let visible = state.camera.visible(VIEW.size());
    let lines = crate::input::LinesCache::default();
    let rest = canvas.overlay_in(&state, &lines, visible).edges;
    let over = from + Vector::new(20.0 * GRID, 0.0);
    send(&canvas, &mut state, PointerEvent::Moved, over);
    let dragged = canvas.overlay_in(&state, &lines, visible).edges;
    assert!(!rest.is_empty() && dragged.len() > rest.len());
    let bytes = |shapes: &[Shape]| bytemuck::cast_slice::<_, u8>(shapes).to_vec();
    let last = &dragged[dragged.len() - rest.len()..];
    assert_eq!(bytes(last), bytes(&rest), "the dashes come first");
}

/// A tile that MIDI makes larger while another is dragged is not landed on:
/// the release goes by the sizes of that moment, also for the dragged tile.
#[test]
fn a_release_goes_by_the_sizes_of_that_moment() {
    // A larger panel, as a setting gives it.
    let larger = |tile: ModuleView| {
        let mut large = tile.clone();
        (large.panel.width, large.panel.height) = (30, 20);
        assert!(large.bounds().width > tile.bounds().width + 2.0 * GRID);
        large
    };
    let step = Vector::new(0.0, GRID);
    let (near, far) = (tile(1, 0.0), tile(2, 20.0 * GRID));
    // Beside the other tile, one step from it.
    let beside = far.bounds().x - GRID - near.bounds().width;
    let near = tile(1, beside);
    for grown in [1, 2] {
        let scene = Scene::new(vec![near.clone(), far.clone()], Vec::new());
        let selected = BTreeSet::from([1]);
        let mut state = CanvasInput::default();
        let canvas = CanvasModel::new(&scene, &selected);
        let from = press(&canvas, &mut state, &near);
        send(&canvas, &mut state, PointerEvent::Moved, from + step);
        assert_eq!(outline(&canvas, &state), None, "a free place");
        // The canvas is given the larger tile, and the moved one.
        let mut tiles = vec![near.clone(), far.clone()];
        tiles[0].position += step;
        let i = grown - 1;
        tiles[i] = larger(tiles[i].clone());
        if grown == 2 {
            // It grows to the left, over the dragged tile.
            tiles[i].position -= Vector::new(10.0 * GRID, 0.0);
        }
        let scene = Scene::new(tiles.clone(), Vec::new());
        let canvas = CanvasModel::new(&scene, &selected);
        let events = send(
            &canvas,
            &mut state,
            PointerEvent::Released(PointerButton::Left),
            from + step,
        );
        let [CanvasEvent::Move { ids, delta }, CanvasEvent::GestureEnd] = events.as_slice() else {
            panic!("no landing: {events:?}");
        };
        assert_eq!(ids, &[1]);
        let dropped = tiles[0].bounds();
        let landed = Rect::new(dropped.position() + *delta, dropped.size());
        assert!(
            is_free(&[landed], &[tiles[1].bounds()]),
            "tile {grown} grew: {landed:?}"
        );
    }
}
