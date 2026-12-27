//! A drag of the root's bar of a keys grid (panel-widgets.md, Step grid,
//! Layouts, Marks on a key).

use super::*;

/// The app with one `test.keys`, whose set is C major, with F sharp as its
/// root, and its keys grid's widget.
fn keys_app() -> (App, ModuleId, usize) {
    let text = r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "test.keys@1", params: {"root": 6.0})])"#;
    let app = crate::tests::app_with_text(text);
    let module = ModuleId(1);
    let node = app.session.controller.graph().node(module).unwrap();
    let widgets = &node.descriptor.panel.widgets;
    let widget = widgets.iter().position(|w| matches!(w.kind, WidgetKind::Grid { .. }));
    (app, module, widget.unwrap())
}

/// The root of [`keys_app`]'s module, and the notes that are on.
fn root_and_notes(app: &App, module: ModuleId, widget: usize) -> (f32, Vec<bool>) {
    let node = app.session.controller.graph().node(module).unwrap();
    let data = app.session.data_widgets.views().grid(module.0, widget).unwrap();
    let on = data.lanes[0].iter().map(|cell| cell.on).collect();
    (node.params[node.descriptor.param_index("root").unwrap()], on)
}

/// Drags the root's bar of [`keys_app`]'s grid over the notes `steps`.
fn drag_root(app: &mut App, module: ModuleId, widget: usize, steps: &[usize]) {
    let cell = GridCell {
        tile: module.0,
        widget,
        lane: 0,
        step: 6,
    };
    press(app, cell, false);
    for &step in steps {
        let edit = CanvasEvent::GridEdit {
            module: module.0,
            widget,
            edit: GridEdit::Root { lane: 0, step },
            moving: true,
            shows: GridAttribute::Value,
        };
        let _ = canvas(app, edit);
    }
}

/// A drag of the root's bar sets the root's parameter, turns no note on or
/// off, and is one undo step (panel-widgets.md, Step grid, Layouts, Marks on
/// a key).
#[test]
fn a_drag_of_the_root_is_one_step_and_keeps_the_notes() {
    let (mut app, module, widget) = keys_app();
    let (before, notes) = root_and_notes(&app, module, widget);
    assert_eq!(before, 6.0);
    drag_root(&mut app, module, widget, &[5, 4, 2]);
    let release = CanvasEvent::GridRelease {
        module: module.0,
        widget,
        moved: true,
        hold_for: WINDOW,
    };
    let _ = canvas(&mut app, release);
    assert_eq!(root_and_notes(&app, module, widget), (2.0, notes.clone()));
    assert_eq!(app.session.edits.history.len(), 1);
    let _ = app.send(Message::Undo);
    assert_eq!(root_and_notes(&app, module, widget), (6.0, notes));
}

/// Escape during a drag of the root's bar brings the root back and makes no
/// undo step.
#[test]
fn escape_brings_the_root_back() {
    let (mut app, module, widget) = keys_app();
    drag_root(&mut app, module, widget, &[5, 4]);
    let cancel = CanvasEvent::GridCancel {
        module: module.0,
        widget,
    };
    let _ = canvas(&mut app, cancel);
    assert_eq!(root_and_notes(&app, module, widget).0, 6.0);
    assert_eq!(app.session.edits.history.len(), 0);
}
