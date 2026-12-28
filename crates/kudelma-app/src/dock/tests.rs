//! The dock through the headless `Ui`: how it opens and closes, which keys it
//! keeps from the canvas, and where the focus goes (note-editor.md, Where it
//! opens; ADR-0079).

use super::{below_id, close_id, dock_id, edge_id, editor_id, follow_id, hear_id, list_id, rows_id, snap_id};
use crate::dock::notes::fields::Field;
use crate::ui_test::Ui;
use kudelma_core::{ModuleId, Note, Notes, SlotData};
use kudelma_ui_core::{Key, Modifiers, Point};
use std::sync::Arc;

/// Two Note Cycles and an Oscillator, on a clear part of the canvas.
const PATCH: &str = r#"Patch(version: 1, modules: [
    PatchModule(id: 1, kind: "core.seq.note-cycle@1", position: Some((0.0, 0.0))),
    PatchModule(id: 2, kind: "core.seq.note-cycle@1", position: Some((600.0, 0.0))),
    PatchModule(id: 3, kind: "core.osc.oscillator@1", position: Some((1200.0, 0.0))),
    PatchModule(id: 4, kind: "core.clock.transport@1", position: Some((0.0, 420.0))),
])"#;

/// A note of the phrase, `pitch` semitones from middle C.
pub(super) fn note(pitch: f32, start: f32, length: f32) -> Note {
    Note {
        pitch: pitch / 120.0,
        start,
        length,
        velocity: 0.7,
        chance: 1.0,
    }
}

/// The notes of module `id` as the graph has them.
pub(super) fn notes_of(ui: &Ui, id: u32) -> Vec<Note> {
    let slot = ui.app().note_slot(id).expect("a module with notes");
    let node = ui.app().session.controller.graph().node(ModuleId(id)).unwrap();
    match node.data(slot) {
        Some(SlotData::Notes(notes)) => notes.notes().to_vec(),
        other => panic!("no notes: {other:?}"),
    }
}

/// [`PATCH`] with `notes` in module 1, which is selected by a press.
pub(super) fn selected(notes: Vec<Note>) -> Ui {
    selected_with("", notes)
}

/// [`selected`], with `more` modules in the patch.
fn selected_with(more: &str, notes: Vec<Note>) -> Ui {
    let patch = PATCH.strip_suffix("])").expect("the list of modules is last");
    let mut app = crate::tests::app_with_text(&format!("{patch}{more}])"));
    let slot = app.note_slot(1).expect("a Note Cycle has notes");
    let data = SlotData::Notes(Arc::new(Notes::new(notes).0));
    app.session
        .controller
        .set_data_all(vec![(ModuleId(1), slot, data)])
        .unwrap();
    let mut ui = Ui::with_app(app);
    ui.resize(1280.0, 800.0);
    ui.centre_on(1);
    let _ = ui.redraw();
    ui.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::SelectByKey(1)));
    // The canvas takes Delete only with the pointer over it.
    let _ = ui.move_to(Point::new(300.0, 90.0));
    let _ = ui.redraw();
    ui
}

/// [`selected`], with the dock opened by Ctrl+Enter (Cmd+Return on a Mac).
pub(super) fn opened(notes: Vec<Note>) -> Ui {
    opened_with("", notes)
}

/// [`opened`], with `more` modules in the patch.
pub(super) fn opened_with(more: &str, notes: Vec<Note>) -> Ui {
    let mut ui = selected_with(more, notes);
    let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
    // The key that opened it comes up.
    let _ = ui.hold(Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1), "the dock is open");
    assert!(
        ui.app()
            .focus
            .as_ref()
            .is_some_and(|focus| focus.is_under(&editor_id()))
    );
    ui
}

/// What a key that leaks would change: the modules, their places, the
/// selection, and the undo steps.
fn patch_state(ui: &Ui) -> String {
    let session = &ui.app().session;
    let modules: Vec<u32> = session.controller.graph().nodes().map(|(id, _)| id.0).collect();
    format!(
        "{modules:?} {:?} {:?} {:?}",
        session.positions,
        session.selection,
        session.edits.history.undo_step().map(|step| step.name().to_string()),
    )
}

/// Delete on the canvas removes the selected tile here, so a test in which it
/// stays says something.
#[test]
fn delete_on_the_canvas_removes_the_tile() {
    let mut ui = selected(Vec::new());
    let _ = ui.tap(Key::Delete, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(ui.app().session.controller.graph().node(ModuleId(1)).is_none());
}

/// Every key that does something to a selected tile on the canvas does nothing
/// to it from the dock, with an empty phrase, where the editor has no note to
/// use the key on: the worst case for a leak.
#[test]
fn no_key_of_the_dock_reaches_the_canvas() {
    let mut ui = opened(Vec::new());
    assert!(ui.app().session.selection.contains(&1), "the tile is still selected");
    let before = patch_state(&ui);
    let shortcut = Modifiers::platform_shortcut();
    let plain = [
        Key::Delete,
        Key::Backspace,
        Key::Left,
        Key::Right,
        Key::Up,
        Key::Down,
        Key::Enter,
        Key::Character('m'),
        Key::Character('c'),
        Key::Character('o'),
        Key::Character('a'),
    ];
    let mut keys: Vec<(Key, Modifiers)> = plain.iter().map(|key| (*key, Modifiers::NONE)).collect();
    keys.extend(['a', 'x', 'c', 'v', 'd', 'g'].map(|letter| (Key::Character(letter), shortcut)));
    keys.extend([Key::Delete, Key::Backspace].map(|key| (key, shortcut)));
    for part in [
        editor_id(),
        edge_id(),
        close_id(),
        list_id(),
        snap_id(),
        rows_id(),
        below_id(),
        hear_id(),
        follow_id(),
    ] {
        for (key, modifiers) in &keys {
            // Enter on a button or a list is that control's own.
            if *key == Key::Enter && part != editor_id() && part != edge_id() {
                continue;
            }
            ui.focus(&part);
            let _ = ui.tap(*key, *modifiers);
            let _ = ui.redraw();
            assert_eq!(patch_state(&ui), before, "{key:?} with {modifiers:?} on {part:?}");
        }
    }
    assert!(ui.app().dock_open(), "and none of them closes the dock");
}

/// Undo still works from the dock.
#[test]
fn undo_works_from_the_dock() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let _ = ui.tap(Key::Delete, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(notes_of(&ui, 1), []);
    let _ = ui.tap(Key::Character('z'), Modifiers::platform_shortcut());
    let _ = ui.redraw();
    assert_eq!(notes_of(&ui, 1).len(), 1);
}

/// Escape goes back to the tile, and the dock stays open. Then Delete is the
/// canvas's again.
#[test]
fn escape_goes_to_the_patch_and_the_dock_stays() {
    let mut ui = opened(Vec::new());
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(ui.app().dock_open());
    assert!(ui.app().canvas_has_focus());
    let _ = ui.tap(Key::Delete, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(ui.app().session.controller.graph().node(ModuleId(1)).is_none());
    // The tile it showed is gone, so it closed.
    assert!(!ui.app().dock_open());
    let _ = ui.tap(Key::Character('z'), Modifiers::platform_shortcut());
    let _ = ui.redraw();
    assert!(ui.app().session.controller.graph().node(ModuleId(1)).is_some());
    assert!(!ui.app().dock_open(), "undo does not bring the dock back");
}

/// Selecting another tile keeps what the dock shows, and its list changes it.
#[test]
fn the_dock_stays_on_its_tile_until_the_list_changes_it() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    ui.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::SelectByKey(2)));
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1));
    ui.focus(&list_id());
    ui.send(crate::Message::Dock(super::Message::Choose(1)));
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(2));
    assert!(ui.app().dock_has_focus(), "the focus stays in the dock");
}

/// The dock leaves the canvas its least room in the lowest window, and its
/// edge changes its height by a drag and by a key.
#[test]
fn the_edge_changes_the_height() {
    let mut ui = opened(Vec::new());
    let before = ui.box_of(&dock_id()).height;
    let edge = ui.box_of(&edge_id()).center();
    let _ = ui.drag(edge, Point::new(edge.x, edge.y - 60.0), 4);
    let _ = ui.redraw();
    assert_eq!(ui.box_of(&dock_id()).height, before + 60.0);
    ui.focus(&edge_id());
    let _ = ui.tap(Key::Down, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(ui.box_of(&dock_id()).height, before + 40.0);
    ui.resize(1200.0, 300.0);
    let _ = ui.redraw();
    assert_eq!(ui.box_of(&dock_id()).height, crate::style::DOCK.min_height);
}

/// Home and End on the edge give the least and the greatest height, a screen
/// reader's steps move it by a row, and Escape goes to the patch.
#[test]
fn the_edge_has_every_key_of_a_splitter() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let (least, most) = ui.app().dock_range();
    ui.focus(&edge_id());
    for (key, height) in [(Key::End, most), (Key::Home, least)] {
        let _ = ui.tap(key, Modifiers::NONE);
        let _ = ui.redraw();
        assert_eq!(ui.app().dock_height(), Some(height.round()), "{key:?}");
    }
    for (action, rows) in [(accesskit::Action::Increment, 1.0), (accesskit::Action::Decrement, 0.0)] {
        ui.a11y_action(&edge_id(), action);
        let _ = ui.redraw();
        let height = least + rows * crate::style::DOCK.row;
        assert_eq!(ui.app().dock_height(), Some(height.round()), "{action:?}");
    }
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(ui.app().canvas_has_focus() && ui.app().dock_open());
}

/// The app keeps the height and Snap: they are in the preferences file, in the next
/// patch, and after a restart. A patch opens with the dock closed, and neither one
/// marks it as changed.
#[test]
fn the_app_keeps_the_height_and_snap() {
    let dir = kudelma_test::TempDir::new("note-editor-left");
    let file = dir.join(crate::preferences::FILE_NAME);
    let mut ui = opened(Vec::new());
    ui.app_mut().rig.store = crate::preferences::Store::at(Some(file.clone()));
    let kept = || crate::preferences::load(&file).preferences.note_editor;
    let (unsaved, height) = (ui.app().unsaved(), ui.box_of(&dock_id()).height);
    let edge = ui.box_of(&edge_id()).center();
    let _ = ui.drag(edge, Point::new(edge.x, edge.y - 40.0), 4);
    let height = height + 40.0;
    assert_eq!(kept().height, Some(height as u32), "a drag");
    ui.focus(&edge_id());
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    let height = height + crate::style::DOCK.row;
    assert_eq!(kept().height, Some(height as u32), "a key");
    ui.send(crate::Message::Dock(super::Message::Notes(
        super::notes::Message::Snap(1),
    )));
    assert_eq!(kept().snap, "Bar");
    assert_eq!(ui.app().unsaved(), unsaved, "the patch did not change");

    ui.app_mut().new_patch();
    let dock = &ui.app().session.dock;
    assert_eq!(
        (dock.shown, dock.height, dock.notes.snap.label()),
        (None, Some(height), "Bar")
    );
    let left = super::Dock::as_left(&kept());
    assert_eq!(
        (left.height, left.notes.snap.label()),
        (Some(height), "Bar"),
        "a restart"
    );
}

/// The dock opens lower in a low window, so a good part of the patch stays in
/// view. A height that the player set stays.
#[test]
fn the_dock_opens_lower_in_a_low_window() {
    let mut ui = opened(Vec::new());
    let height = |ui: &mut Ui, window: f32| {
        ui.resize(1200.0, window);
        let _ = ui.redraw();
        (ui.box_of(&dock_id()).height, ui.canvas().bounds.height)
    };
    let dock = crate::style::DOCK;
    assert_eq!(height(&mut ui, 900.0).0, dock.height);
    let (low, canvas) = height(&mut ui, 560.0);
    assert!(low < dock.height && canvas >= dock.canvas_open, "{low}, {canvas}");
    assert_eq!(height(&mut ui, 300.0).0, dock.min_height);
    ui.send(crate::Message::Dock(super::Message::Height(dock.min_height)));
    assert_eq!(height(&mut ui, 900.0).0, dock.min_height, "as the player set it");
}

/// The number box in the title bar looks as high as the lists beside it, whose
/// clear border is outside what is painted.
#[test]
fn the_length_is_as_high_as_the_lists() {
    let mut ui = opened(Vec::new());
    let list = ui.box_of(&list_id()).height - 2.0 * crate::style::select().border_width;
    assert_eq!(ui.box_of(&Field::Loop.id()).height, list);
}

/// A double-click on the tile's face opens its notes.
#[test]
fn a_double_click_on_the_face_opens_the_dock() {
    let mut ui = selected(vec![note(0.0, 0.0, 1.0)]);
    let node = ui.app().session.controller.graph().node(ModuleId(1)).unwrap();
    let (widget, _) = node.descriptor.face().expect("a phrase picture");
    let view = ui.canvas();
    let tile = ui.app().session.scene.module(1).expect("the tile");
    let world = tile.widget_bounds(widget).expect("the face").center();
    let face = view.camera.to_screen(world);
    let face = Point::new(view.bounds.x + face.x, view.bounds.y + face.y);
    let _ = ui.move_to(face);
    for _ in 0..2 {
        let _ = ui.press();
        let _ = ui.release();
    }
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1));
    assert!(ui.app().notes_have_focus());
}

/// Where the canvas draws the world point `world`, in the window.
fn in_window(ui: &mut Ui, world: Point) -> Point {
    let view = ui.canvas();
    let at = view.camera.to_screen(world);
    Point::new(view.bounds.x + at.x, view.bounds.y + at.y)
}

/// The square that takes a press of the mark under the picture of tile 1.
fn mark(ui: &Ui) -> kudelma_ui_core::Rect {
    let tile = ui.app().session.scene.module(1).expect("the tile");
    let faces = tile.panel.widgets.iter().enumerate();
    let mut marks = faces.filter_map(|(widget, view)| {
        let rect = tile.widget_bounds(widget)?;
        view.face()?.notes_mark_target(rect, crate::canvas::canvas_style())
    });
    marks.next().expect("a phrase picture has a mark")
}

/// The middle of the mark, in the window.
fn on_the_mark(ui: &mut Ui) -> Point {
    let middle = mark(ui).center();
    in_window(ui, middle)
}

/// A click on the mark under the picture opens the notes on release. With the
/// dock on this tile already it moves the focus there, and closes nothing.
#[test]
fn a_click_on_the_mark_opens_the_dock() {
    let mut ui = selected(vec![note(0.0, 0.0, 1.0)]);
    let at = on_the_mark(&mut ui);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, None, "only on release");
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1));
    assert!(ui.app().notes_have_focus());
    let _ = ui.tap(Key::Tab, Modifiers::CONTROL);
    let _ = ui.hold(Modifiers::NONE);
    let _ = ui.redraw();
    assert!(!ui.app().notes_have_focus(), "the canvas has the keys");
    // The dock took room from the canvas, so the mark may be under it.
    ui.centre_on(1);
    let _ = ui.redraw();
    let at = on_the_mark(&mut ui);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1), "still open");
    assert!(ui.app().notes_have_focus());
}

/// A drag from the mark moves the tile and opens nothing.
#[test]
fn a_drag_from_the_mark_moves_the_tile() {
    let mut ui = selected(vec![note(0.0, 0.0, 1.0)]);
    let place = |ui: &Ui| ui.app().session.scene.module(1).expect("the tile").position;
    let before = place(&ui);
    let at = on_the_mark(&mut ui);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.move_to(Point::new(at.x + 60.0, at.y));
    let _ = ui.release();
    let _ = ui.redraw();
    assert!(place(&ui).x > before.x, "it moved");
    assert_eq!(ui.app().session.dock.shown, None);
}

/// Where the press area of the mark reaches into the Voices box, the box
/// takes the press.
#[test]
fn a_box_under_the_mark_keeps_its_press() {
    let mut ui = selected(vec![note(0.0, 0.0, 1.0)]);
    let target = mark(&ui);
    let low = Point::new(target.center_x(), target.y + target.height - 1.0);
    let at = in_window(&mut ui, low);
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, None);
}

/// A screen reader meets the mark as an "Edit notes" button, whose Click
/// opens the dock.
#[test]
fn a_screen_reader_opens_the_notes_from_the_mark() {
    let mut ui = selected(vec![note(0.0, 0.0, 1.0)]);
    let id = crate::a11y::tree::tile_id(1).with("face").with("expand");
    let tree = ui.a11y_tree();
    assert_eq!(tree.node_by_id(&id).name(), Some("Edit notes"));
    ui.a11y_action(&id, accesskit::Action::Click);
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1));
}

/// Ctrl+Tab goes from the canvas to the dock and on, and back, and the line
/// says the dock's keys while it is there.
#[test]
fn the_region_cycle_reaches_the_dock() {
    let mut ui = opened(Vec::new());
    assert!(ui.app().ui_snapshot().status.starts_with("+ adds a note"));
    let _ = ui.tap(Key::Tab, Modifiers::CONTROL | Modifiers::SHIFT);
    let _ = ui.redraw();
    assert!(ui.app().canvas_has_focus(), "the canvas is before it");
    let _ = ui.tap(Key::Tab, Modifiers::CONTROL);
    let _ = ui.redraw();
    assert!(ui.app().notes_have_focus());
    let _ = ui.tap(Key::Tab, Modifiers::CONTROL);
    let _ = ui.redraw();
    assert!(!ui.app().dock_has_focus() && !ui.app().canvas_has_focus());
    assert!(!ui.app().ui_snapshot().status.starts_with("+ adds a note"));
}

/// Tab goes from the edge to the title bar, as one stop, and to the editor.
/// Left and Right move along the title bar.
#[test]
fn tab_goes_through_the_dock() {
    let mut ui = opened(Vec::new());
    ui.focus(&edge_id());
    let mut went = Vec::new();
    for (key, modifiers) in [
        (Key::Tab, Modifiers::NONE),
        (Key::Right, Modifiers::NONE),
        (Key::Tab, Modifiers::NONE),
        (Key::Tab, Modifiers::SHIFT),
        (Key::Left, Modifiers::NONE),
        (Key::Left, Modifiers::NONE),
    ] {
        let _ = ui.tap(key, modifiers);
        let _ = ui.redraw();
        went.push(ui.app().focus.clone().unwrap());
    }
    assert_eq!(
        went,
        [
            list_id(),
            Field::Loop.id(),
            editor_id(),
            Field::Loop.id(),
            list_id(),
            close_id()
        ]
    );
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(!ui.app().dock_open(), "Enter on Close closes it");
    assert!(ui.app().canvas_has_focus());
}

/// Tab comes back to the part of the title bar that was last used, also when a
/// press or a screen reader took the focus there.
#[test]
fn tab_comes_back_to_the_part_last_used() {
    let mut ui = opened(Vec::new());
    let goes_back_to = |ui: &mut Ui, part: kudelma_ui_core::UiId| {
        let _ = ui.redraw();
        assert_eq!(ui.app().focus, Some(part.clone()));
        for (modifiers, stop) in [(Modifiers::NONE, editor_id()), (Modifiers::SHIFT, part)] {
            let _ = ui.tap(Key::Tab, modifiers);
            let _ = ui.redraw();
            assert_eq!(ui.app().focus, Some(stop));
        }
    };
    ui.a11y_action(&hear_id(), accesskit::Action::Focus);
    goes_back_to(&mut ui, hear_id());
    let length = ui.box_of(&Field::Loop.id()).center();
    let _ = ui.move_to(length);
    let _ = ui.press();
    let _ = ui.release();
    goes_back_to(&mut ui, Field::Loop.id());
}

/// The keys that open the dock on its tile go into it while it is open, and
/// close it from inside.
#[test]
fn the_keys_that_opened_it_close_it() {
    let mut ui = opened(Vec::new());
    let enter = |ui: &mut Ui| {
        let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
        let _ = ui.redraw();
    };
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    enter(&mut ui);
    assert!(ui.app().notes_have_focus());
    enter(&mut ui);
    assert!(!ui.app().dock_open());
    assert!(ui.app().canvas_has_focus());
}

/// They close it from every part of it, and keep what is typed in a field.
#[test]
fn the_keys_close_it_from_every_part() {
    let stops = opened(vec![note(0.0, 0.0, 1.0)]).app().dock_stops();
    assert!(stops.len() > 8, "the fields are among them: {stops:?}");
    for stop in stops {
        let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
        ui.focus(&stop);
        let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
        let _ = ui.redraw();
        assert!(!ui.app().dock_open(), "from {stop:?}");
        assert!(ui.app().canvas_has_focus(), "from {stop:?}");
    }
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    ui.focus(&Field::Velocity.id());
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    let _ = ui.typewrite("20");
    let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
    let _ = ui.redraw();
    assert!(!ui.app().dock_open(), "from a field that is typed in");
    assert!(
        (notes_of(&ui, 1)[0].velocity - 0.2).abs() < 1e-4,
        "what was typed stays"
    );
}

/// A screen reader's Click presses the controls of the title bar, as the pointer
/// does.
#[test]
fn a_screen_reader_presses_the_title_bar() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let hear = ui.app().session.dock.notes.hear;
    ui.a11y_action(&hear_id(), accesskit::Action::Click);
    assert_eq!(ui.app().session.dock.notes.hear, !hear);
    let _ = ui.redraw();
    ui.a11y_action(&close_id(), accesskit::Action::Click);
    assert!(!ui.app().dock_open());
}
