//! A drag of the root's bar past the edge of a row of notes that scrolls
//! (panel-widgets.md, Step grid, Scrolling).

use super::*;

/// A grid of 12 notes on one row, 4 in view, with note 3 as its root.
fn rooted() -> Rig {
    let mut rig = Rig::new(12);
    let mut tile = rig.scene.module(TILE).unwrap().clone();
    if let WidgetViewKind::Grid(view) = &mut tile.panel.widgets[GRID_WIDGET].kind {
        view.lanes.truncate(1);
        view.notes = crate::NoteSet::Rooted;
    }
    rig.scene = Scene::new(vec![tile], Vec::new());
    let data = GridData {
        lanes: vec![vec![GridCell::new(false, 0.0); 12]],
        notes: Some(crate::GridNotes {
            root: Some(ACROSS - 1),
            ..crate::GridNotes::default()
        }),
        ..GridData::default()
    };
    rig.views.set(TILE, GRID_WIDGET, data);
    rig
}

/// Held past the last note in view, the root's bar scrolls the row a note at
/// a time and takes the root along to the note now at that edge.
#[test]
fn autoscroll_takes_the_root_along() {
    let start = Instant::now();
    let mut rig = rooted();
    let bar = rig.cell(GATE, ACROSS - 1) + Vector::new(0.0, f32::from(crate::CELL_UNITS) * 0.5 * GRID + 0.5 * GRID);
    rig.press(bar, start);
    assert_eq!(rig.deadline(), None, "on the last note in view");
    let out = rig.beside(GATE, 1.0);
    rig.move_to(out, start);
    for turn in 1..=2 {
        let events = rig.send(None, Some(out), start + SCROLL_STEP * turn as u32);
        assert_eq!(scrolls(&events), [turn]);
        let step = ACROSS - 1 + turn;
        assert_eq!(edits(&events), [(GridEdit::Root { lane: GATE, step }, true)]);
    }
    rig.release(out, start + SCROLL_STEP * 2);
    assert_eq!(rig.deadline(), None);
}

/// A press on the bar at the edge of the last note in view, and a move of a
/// pixel past that edge, is still a click: nothing scrolls and the root stays.
#[test]
fn a_click_at_the_edge_moves_nothing() {
    let start = Instant::now();
    let mut rig = rooted();
    let (view, place, _) = rig.parts();
    let last = view.cell_rect(place, GATE, ACROSS - 1);
    let edge = Point::new(last.x + last.width - 0.5, last.y + last.height + 0.5 * GRID);
    rig.press(edge, start);
    let past = edge + Vector::new(1.0, 0.0);
    assert_eq!(view.beside(place, past.x), 1, "past the cells");
    let mut events = rig.move_to(past, start);
    assert_eq!(rig.deadline(), None);
    events.extend(rig.send(None, Some(past), start + SCROLL_STEP));
    events.extend(rig.release(past, start + SCROLL_STEP));
    assert_eq!((scrolls(&events), edits(&events)), (vec![], vec![]));
}
