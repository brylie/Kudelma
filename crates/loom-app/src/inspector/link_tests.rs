//! A link's name in the inspector (routing.md, Send and receive): typing a
//! Send's new name takes its Receives with it, in one undo step, and the
//! tiles say what each end is joined to.

use super::ids;
use crate::Message;
use crate::ui_test::Ui;
use loom_core::{ModuleId, SlotData};
use loom_modules::route::{RECEIVE, SEND};
use loom_ui_core::{Key, Modifiers};

/// A window with a Send and two Receives, all at the default name, and a
/// third Receive named "other", with the Send selected.
fn with_links() -> (Ui, [u32; 4]) {
    let mut ui = Ui::open("sine.ron");
    let app = ui.app_mut();
    let mut add = |d| app.session.controller.add_module(d).expect("a built-in module").0;
    let ids = [add(&SEND), add(&RECEIVE), add(&RECEIVE), add(&RECEIVE)];
    app.session
        .controller
        .set_data(ModuleId(ids[3]), 0, SlotData::Text("other".into()))
        .unwrap();
    app.commit();
    ui.send(Message::Canvas(loom_canvas::CanvasEvent::Select(vec![ids[0]])));
    let _ = ui.redraw();
    (ui, ids)
}

/// The name module `id` holds, `None` at its default.
fn name(ui: &Ui, id: u32) -> Option<String> {
    let node = ui.app().session.controller.graph().node(ModuleId(id)).unwrap();
    node.data(0).and_then(SlotData::text).map(str::to_string)
}

/// The tile text of module `id`'s readout.
fn readout(ui: &Ui, id: u32) -> String {
    ui.app()
        .session
        .values
        .get(id, 0)
        .map(|value| value.text.clone())
        .unwrap_or_default()
}

/// Renaming a Send renames the Receives joined to it, and no other, in one
/// undo step (rule 9).
#[test]
fn a_send_renamed_takes_its_receives() {
    let (mut ui, [send, joined, also, other]) = with_links();
    assert_eq!(readout(&ui, send), "send → 2");
    assert_eq!(readout(&ui, other), "No send named other");
    let field = ids::formula_field(&ids::panel(send), "name");
    let at = ui.field(&field);
    ui.move_to(at);
    ui.press();
    ui.release();
    ui.tap(Key::End, Modifiers::NONE);
    for _ in 0.."send".len() {
        ui.tap(Key::Backspace, Modifiers::NONE);
    }
    ui.typewrite("drums");
    ui.tap(Key::Enter, Modifiers::NONE);
    for id in [send, joined, also] {
        assert_eq!(name(&ui, id).as_deref(), Some("drums"), "module {id}");
    }
    assert_eq!(name(&ui, other).as_deref(), Some("other"));
    let _ = ui.redraw();
    assert_eq!(readout(&ui, send), "drums → 2");
    assert_eq!(readout(&ui, joined), "← drums");
    ui.send(Message::Undo);
    for id in [send, joined, also] {
        assert_eq!(name(&ui, id), None, "module {id} is back at the default");
    }
}
