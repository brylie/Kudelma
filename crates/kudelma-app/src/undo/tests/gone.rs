//! What an edit keeps of a module that is gone: memory must not grow with
//! every module a session ever had (NFR-REL-03).

use super::*;
use crate::{CanvasEvent, Message};

/// Deletes the tile `id` as the player does.
fn delete(app: &mut crate::App, id: u32) {
    let _ = app.send(Message::Canvas(CanvasEvent::Delete(vec![id])));
    app.process(600);
}

/// The ids a snapshot of the patch now holds.
fn ids_of(app: &crate::App) -> Vec<ModuleId> {
    snapshot_of(app).hierarchy.ids().paths().map(|(_, id)| id).collect()
}

/// After many modules came and went, a step holds the ids of the patch as it
/// is, not of every module there was, and an id is still never given twice.
#[test]
fn a_step_does_not_keep_the_modules_that_are_gone() {
    let mut app = app_with_room(ONE_SLOT, 16);
    let before = ids_of(&app);
    let mut given = BTreeSet::new();
    for _ in 0..30 {
        let there: BTreeSet<_> = graph_of(&app).0.into_iter().collect();
        app.add_module(&filter::SVF, kudelma_ui_core::Point::ORIGIN);
        let added = graph_of(&app).0.into_iter().find(|id| !there.contains(id));
        let id = added.expect("a filter was added");
        assert!(given.insert(id), "{id:?} was given twice");
        assert!(ids_of(&app).contains(&id));
        delete(&mut app, id.0);
        app.undo();
        assert!(
            app.session.controller.graph().node(id).is_some(),
            "undo gives the old id back"
        );
        app.redo();
        assert!(app.session.controller.graph().node(id).is_none());
    }
    assert_eq!(ids_of(&app), before);
}

/// A slot whose part came and went keeps the ids of its undo: each undo and
/// redo brings the same part back with the id it had.
#[test]
fn a_swapped_part_comes_back_with_its_id() {
    let mut app = app_with_room(ONE_SLOT, 16);
    swap(&mut app, 9, crate::slots::SwapTarget::Module(filter::SVF.kind()));
    let part = app.session.hierarchy.part_of_slot(ModuleId(9));
    assert!(part.is_some());
    swap(&mut app, 9, crate::slots::SwapTarget::Empty);
    app.process(4800);
    assert!(app.commit());
    for _ in 0..3 {
        app.undo();
        app.process(4800);
        assert_eq!(app.session.hierarchy.part_of_slot(ModuleId(9)), part);
        app.redo();
        app.process(4800);
        assert_eq!(app.session.hierarchy.part_of_slot(ModuleId(9)), None);
    }
}

/// The canvas forgets the values of a deleted module, and undo brings them
/// back.
#[test]
fn the_canvas_forgets_a_deleted_module_and_undo_fills_it_again() {
    let mut app = app_with_room(ONE_SLOT, 16);
    let shown = |app: &crate::App| {
        (0..8)
            .filter_map(|widget| app.session.values.get(5, widget).cloned())
            .count()
    };
    let _ = app.send(Message::Canvas(CanvasEvent::VisibleDisplays(vec![5])));
    let all = shown(&app);
    assert!(all > 0, "the Noise has a control");
    delete(&mut app, 5);
    assert_eq!(shown(&app), 0);
    app.undo();
    assert_eq!(shown(&app), all);
}
