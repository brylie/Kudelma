//! The inspector's Formula field (expression.md, rule 13), through the
//! headless harness: typing, Enter, Apply, an error, Escape, and Undo.

use super::ids;
use crate::Message;
use crate::ui_test::Ui;
use loom_core::{ModuleId, SlotData};
use loom_modules::math::EXPRESSION;
use loom_ui_core::{Key, Modifiers, UiId};

/// A window with a new Expression, selected, and its formula field's ID.
fn with_expression() -> (Ui, u32, UiId) {
    let mut ui = Ui::open("sine.ron");
    let id = ui
        .app_mut()
        .session
        .controller
        .add_module(&EXPRESSION)
        .expect("a built-in module");
    ui.app_mut().commit();
    ui.send(Message::Canvas(loom_canvas::CanvasEvent::Select(vec![id.0])));
    let _ = ui.redraw();
    let field = ids::formula_field(&ids::panel(id.0), "formula");
    (ui, id.0, field)
}

/// The formula the slot holds, `None` at its default.
fn formula(ui: &Ui, module: u32) -> Option<String> {
    let node = ui.app().session.controller.graph().node(ModuleId(module)).unwrap();
    node.data(0).and_then(SlotData::text).map(str::to_string)
}

/// Clicks the field, deletes the default `a` it shows, and types `text`.
fn type_formula(ui: &mut Ui, field: &UiId, text: &str) {
    let at = ui.field(field);
    ui.move_to(at);
    ui.press();
    ui.release();
    ui.tap(Key::End, Modifiers::NONE);
    ui.tap(Key::Backspace, Modifiers::NONE);
    ui.typewrite(text);
}

/// A formula that reads is applied by Enter, as one undo step, and Undo
/// brings the default back.
#[test]
fn enter_applies_a_formula_that_reads() {
    let (mut ui, module, field) = with_expression();
    type_formula(&mut ui, &field, "a * b + 0.1");
    assert_eq!(formula(&ui, module), None, "typing alone changes nothing");
    ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(formula(&ui, module).as_deref(), Some("a * b + 0.1"));
    assert_eq!(ui.app().session.gestures.formula_draft(module, 0), None);
    ui.send(Message::Undo);
    assert_eq!(formula(&ui, module), None);
}

/// Enter and Apply refuse a formula with an error: the module keeps the last
/// formula that worked, the field keeps the text, and a screen reader hears
/// the error, with its place, as the field's description.
#[test]
fn an_error_is_refused_and_named() {
    let (mut ui, module, field) = with_expression();
    type_formula(&mut ui, &field, "a * q");
    ui.tap(Key::Enter, Modifiers::NONE);
    ui.click_text("Apply");
    assert_eq!(formula(&ui, module), None, "the default stays");
    assert_eq!(ui.app().session.gestures.formula_draft(module, 0), Some("a * q"));
    let tree = ui.a11y_tree();
    let node = tree.node_by_id(&field);
    assert_eq!(
        node.description(),
        Some("Character 5: \"q\" is not an input or a function.")
    );
}

/// Escape drops the draft, and the field shows the slot's formula again.
#[test]
fn escape_keeps_the_old_formula() {
    let (mut ui, module, field) = with_expression();
    type_formula(&mut ui, &field, "a * q");
    ui.tap(Key::Escape, Modifiers::NONE);
    assert_eq!(ui.app().session.gestures.formula_draft(module, 0), None);
    assert_eq!(formula(&ui, module), None);
}

/// A screen reader's text sets the formula as typing and Enter would.
#[test]
fn a_screen_readers_text_applies_it() {
    let (mut ui, module, _) = with_expression();
    let set = crate::panel_actions::SetText::Formula { module, index: 0 };
    for message in set.messages("max(a, b)") {
        ui.send(message);
    }
    assert_eq!(formula(&ui, module).as_deref(), Some("max(a, b)"));
}

/// The tile's readout reads the formula from the module's data, through the
/// scene, as the canvas draws it (expression.md, rule 16).
#[test]
fn the_tile_reads_the_applied_formula() {
    let (mut ui, module, field) = with_expression();
    type_formula(&mut ui, &field, "a * b + 0.1");
    ui.tap(Key::Enter, Modifiers::NONE);
    let loom_core::WidgetKind::Readout { text: Some(text), .. } = EXPRESSION.panel.widgets[0].kind else {
        panic!("the Expression's readout forms its own text")
    };
    let controller = &ui.app().session.controller;
    let node = controller.graph().node(ModuleId(module)).unwrap();
    let words = crate::scene::panel_text(controller, (ModuleId(module), node), text, None);
    assert_eq!(words, "a * b + 0.1 = 0.00");
}
