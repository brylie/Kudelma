//! The root's bar as a handle, on the keys and on the ring of the larger
//! view (panel-widgets.md, Step grid, Layouts, Marks on a key).

use super::*;
use crate::gpu::Arc as ArcShape;
use crate::input::LinesCache;
use crate::input::grid_input::ROOT_HINT;
use kudelma_style::DARK;

/// The root of [`rooted_ring`].
const ROOT: usize = 3;

/// A ring of 8 notes, all off, with [`ROOT`] as its root, and its data.
fn rooted_ring() -> (Scene, DataViews) {
    let mut tile = ring_scene().module(TILE).unwrap().clone();
    if let WidgetViewKind::Grid(view) = &mut tile.panel.widgets[GRID_WIDGET].kind {
        view.notes = crate::NoteSet::Rooted;
    }
    let mut views = DataViews::default();
    let data = GridData {
        lanes: vec![vec![GridCell::new(false, 0.0); 8]],
        notes: Some(crate::GridNotes {
            root: Some(ROOT),
            ..crate::GridNotes::default()
        }),
        ..GridData::default()
    };
    views.set(TILE, GRID_WIDGET, data);
    (Scene::new(vec![tile], Vec::new()), views)
}

/// The point `away` units outside the ring's cells, `notes` notes round from
/// the top. A negative `away` is towards the centre.
fn round(canvas: &CanvasModel<'_>, notes: f32, away: f32) -> Point {
    let (view, place, _) = canvas.grid_parts(TILE, GRID_WIDGET).unwrap();
    let reach = view.sector(place.origin, 0, 0, 0.0).outer + away * crate::GRID;
    let turn = notes / 8.0 * std::f32::consts::TAU;
    view.ring_centre(place.origin) + Vector::new(turn.sin() * reach, -turn.cos() * reach)
}

/// The arcs over the picture in the value colour, which a lit handle has.
fn lit_arcs(canvas: &CanvasModel<'_>, state: &CanvasInput) -> Vec<ArcShape> {
    let value = ArcShape::new(Point::ORIGIN, 1.0, 1.0, 0.0, 1.0, DARK.roles.value).colour();
    let mut arcs = canvas.overlay(state, &LinesCache::default()).arcs;
    arcs.retain(|arc| arc.colour() == value);
    arcs
}

/// On a ring the bar is an arc outside its note. Under the pointer it is lit,
/// the cursor says that it goes sideways, and the status line says what a drag
/// does. Beside it, over its note, and past the marks' room, it is not lit.
#[test]
fn the_ring_s_arc_is_lit_under_the_pointer() {
    let (scene, views) = rooted_ring();
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    let now = Instant::now();
    let over = |state: &mut CanvasInput, at: Point| {
        let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
        let mut out = Reaction::default();
        let moved = Event::Pointer(PointerEvent::Moved);
        canvas.on_event(state, Some(&moved), Some(at), bounds, now, &mut out);
        hints(&out.events)
    };
    let root = ROOT as f32;
    assert_eq!(over(&mut state, round(&canvas, root, 0.5)), [Some(ROOT_HINT)]);
    assert_eq!(canvas.lit_root(&state), Some((TILE, GRID_WIDGET, ROOT)));
    assert_eq!(state.cursor(&canvas, true), Cursor::ResizeHorizontal);
    let lit = lit_arcs(&canvas, &state);
    let [arc] = lit.as_slice() else {
        panic!("one lit arc: {lit:?}");
    };
    let middle = (arc.start() + arc.sweep() * 0.5).rem_euclid(std::f32::consts::TAU);
    let note = root / 8.0 * std::f32::consts::TAU;
    assert!((middle - note).abs() < 1e-4, "outside its note: {middle}");
    for (notes, away, what) in [
        (root + 1.0, 0.5, "beside the next note"),
        (root, -0.5, "on its own note"),
        (root, 1.5, "past the marks' room"),
    ] {
        over(&mut state, round(&canvas, notes, away));
        assert_eq!(canvas.lit_root(&state), None, "{what}");
        assert!(lit_arcs(&canvas, &state).is_empty(), "{what}");
    }
}

/// A press on the ring's arc takes it and sets nothing. A drag then moves the
/// root to the nearest note by angle, however far from the ring the pointer
/// is, and the arc stays lit off the ring.
#[test]
fn a_drag_of_the_ring_s_arc_goes_to_the_nearest_note() {
    let (scene, views) = rooted_ring();
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    let now = Instant::now();
    let arc = round(&canvas, ROOT as f32, 0.5);
    let first = grid_events(press(&canvas, &mut state, arc, now));
    assert_eq!(first, [pressed(GATE, ROOT, false)], "a press sets nothing");
    let root = |step| edit(GridEdit::Root { lane: GATE, step }, true);
    for (notes, away, step) in [(3.6, 0.5, 4), (5.4, 2.0, 5), (7.3, -2.0, 7), (7.6, 0.5, 0)] {
        let at = round(&canvas, notes, away);
        let along = grid_events(drag(&canvas, &mut state, at, now));
        assert_eq!(along, [root(step)], "{notes} notes round, {away} away");
        assert_eq!(lit_arcs(&canvas, &state).len(), 1, "lit during the drag");
    }
    assert_eq!(state.cursor(&canvas, true), Cursor::ResizeHorizontal);
    let same = grid_events(drag(&canvas, &mut state, round(&canvas, 0.2, 0.5), now));
    assert_eq!(same, [], "the same note is not sent again");
    let end = round(&canvas, 0.0, 0.5);
    assert_eq!(grid_events(release(&canvas, &mut state, end, now)), [released(true)]);
}

/// On the keys the lit bar is a box in the value colour, over the grey one.
#[test]
fn the_keys_bar_is_lit_as_a_box() {
    let (scene, views) = rooted_keys();
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected).data(&views);
    let mut state = state();
    let boxes = |state: &CanvasInput| canvas.overlay(state, &LinesCache::default()).shapes.len();
    let away = cell(&canvas, GATE, 0, Vector::new(0.0, 0.0));
    let _ = pointer(&canvas, &mut state, PointerEvent::Moved, away, Instant::now());
    let before = boxes(&state);
    let bar = cell(&canvas, GATE, 3, Vector::new(0.0, -1.5 * crate::GRID));
    let _ = pointer(&canvas, &mut state, PointerEvent::Moved, bar, Instant::now());
    assert_eq!(canvas.lit_root(&state), Some((TILE, GRID_WIDGET, 3)));
    assert_eq!(boxes(&state), before + 1);
    assert!(lit_arcs(&canvas, &state).is_empty(), "no arc on the keys");
}
