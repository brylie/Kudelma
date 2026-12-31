use super::*;
use crate::Message;
use crate::patch_info::{Message as Info, authors_part, tags_part};
use crate::ui_test::Ui;
use kudelma_canvas::CanvasEvent;
use kudelma_core::{input, output, param};
use kudelma_modules::{clock, filter, fx, gate, lfo, osc};
use kudelma_test::{PARTS, in_parts};
use kudelma_ui_core::{Key, Modifiers};

mod every_node;
mod mapping_line;
mod own_phase;
mod param_rows;
mod patch_info;
mod ports;
mod set_to_now;

/// The example patch with nothing selected, so the inspector shows patch
/// info, drawn by the runtime.
fn patch_info() -> Ui {
    let mut ui = Ui::open("../../examples/dev/blank-info.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(Vec::new())));
    let _ = ui.redraw();
    assert!(ui.app().inspector_ours(), "patch info is the runtime's");
    ui
}

/// The first module of the example patch.
fn first_module(ui: &Ui) -> u32 {
    ui.app()
        .session
        .controller
        .graph()
        .nodes()
        .map(|(id, _)| id.0)
        .min()
        .expect("the example patch has modules")
}

/// The centre of the runtime's part `id`, as last laid out.
fn centre(ui: &mut Ui, id: &UiId) -> kudelma_ui_core::Point {
    ui.lay_out_panels();
    let at = ui.runtime().bounds(id).unwrap_or_else(|| panic!("no part {id}"));
    kudelma_ui_core::Point::new(at.x + at.width / 2.0, at.y + at.height / 2.0)
}

/// Presses and releases the pointer at `at`.
fn click(ui: &mut Ui, at: kudelma_ui_core::Point) {
    let _ = ui.move_to(at);
    let _ = ui.press();
    let _ = ui.release();
}

/// The inspector's panel draws every variant, a sub-patch's included, and
/// none of the other tabs, which have panels of their own.
#[test]
fn the_runtime_draws_every_variant_and_no_other_tab() {
    let mut ui = nested_patch_info();
    ui.lay_out_panels();
    assert!(ui.runtime().bounds(&tags_part()).is_some(), "patch info is laid out");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![SUB_PATCH])));
    let _ = ui.redraw();
    assert!(ui.app().inspector_ours(), "a sub-patch's inspector is the runtime's");
    ui.lay_out_panels();
    assert!(
        ui.runtime()
            .bounds(&ids::part(&ids::panel(SUB_PATCH), "name"))
            .is_some()
    );

    ui.send(Message::Canvas(CanvasEvent::Select(Vec::new())));
    ui.send(Message::Matrix(crate::MatrixEvent::Tab(Tab::Matrix)));
    assert!(!ui.app().inspector_ours(), "the matrix tab shows, not the inspector");
    ui.lay_out_panels();
    assert!(
        ui.runtime().bounds(&tags_part()).is_none(),
        "the runtime draws no column"
    );
}

/// The sub-patch tile of the nested example patch.
const SUB_PATCH: u32 = 2;

/// The nested example patch with nothing selected.
fn nested_patch_info() -> Ui {
    let mut ui = Ui::open("nested-subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(Vec::new())));
    let _ = ui.redraw();
    assert!(ui.app().inspector_ours(), "patch info is the runtime's");
    ui
}

/// The root panel's fill still passes a press on to the canvas and to the
/// tabs above the column: the slot takes only its own room.
#[test]
fn the_canvas_and_the_tabs_still_take_presses() {
    let mut ui = patch_info();
    let module = first_module(&ui);
    let control = ui
        .app()
        .session
        .controller
        .graph()
        .node(kudelma_core::ModuleId(module))
        .and_then(|node| node.descriptor.params.first())
        .map(|param| param.name)
        .expect("a module with a parameter");
    let at = ui.control(module, control);
    click(&mut ui, at);
    assert!(
        ui.app().session.selection.contains(&module),
        "the canvas took the press"
    );

    ui.send(Message::Canvas(CanvasEvent::Select(Vec::new())));
    let _ = ui.redraw();
    let _ = ui.click_text("Matrix");
    assert_eq!(ui.app().right_tab, Tab::Matrix, "the tab took the press");
}

/// The column scrolls with the wheel over it when patch info is taller
/// than the window leaves it.
#[test]
fn the_wheel_scrolls_the_column() {
    let mut ui = patch_info();
    ui.resize(900.0, 260.0);
    let _ = ui.redraw();
    let column = ids::patch();
    let at = centre(&mut ui, &authors_part());
    let _ = ui.move_to(at);
    let before = ui.runtime().scroll_offset(&column).expect("the column scrolls");
    let _ = ui.step(
        &[crate::ui_test::Input::pointer(kudelma_ui_core::PointerEvent::Scrolled(
            kudelma_ui_core::ScrollDelta::Lines { x: 0.0, y: -6.0 },
        ))],
    );
    let after = ui.runtime().scroll_offset(&column).expect("the column scrolls");
    // The offset, then the most it can be.
    assert!(after.0 > before.0, "it scrolled: {before:?} to {after:?}");
}

/// A selection that replaces what the column shows while the focus is in
/// it leaves no focus on a part that went, and a tag being typed is added,
/// since leaving the Tags field by any means adds it (Brylie's decision,
/// 2026-11-25). Each variant is the runtime's since row 4d.3.
#[test]
fn a_selection_that_replaces_the_column_drops_the_focus_it_had() {
    let mut ui = nested_patch_info();
    ui.focus(&tags_part());
    let _ = ui.typewrite("half");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![SUB_PATCH])));
    let _ = ui.redraw();
    assert!(
        ui.app()
            .focus
            .as_ref()
            .is_none_or(|focus| !focus.is_under(&ids::patch())),
        "the app's copy of the focus left patch info"
    );
    assert_eq!(ui.app().session.patch_info.tag_draft, "", "the draft is done with");
    // The nested example has tags of its own; the typed one comes last.
    assert_eq!(
        ui.app().session.document.info().tags.last().map(String::as_str),
        Some("half"),
        "and added"
    );
}

/// Under an overlay the column is drawn but inert: a click on one of its
/// buttons does nothing (ui-layer.md, section 7, rule 24).
#[test]
fn under_an_overlay_the_column_takes_no_click() {
    let mut ui = patch_info();
    ui.send(Message::PatchInfo(Info::ChooseLicence));
    let _ = ui.redraw();
    let shortcuts = ids::part(&ids::patch(), "shortcuts");
    assert!(ui.app().inspector_click(&shortcuts).is_none());
    assert!(ui.app().inspector_stops().is_empty());

    // A real press on Keyboard shortcuts, under the chooser, opens nothing:
    // the routing, not only the guard.
    let at = centre(&mut ui, &shortcuts);
    click(&mut ui, at);
    assert!(ui.app().overlays.help.is_none(), "no shortcut help opened");
    assert!(ui.app().overlays.chooser.is_some(), "the chooser stays open");
}

/// The runtime's focus now.
fn focused(ui: &Ui) -> Option<UiId> {
    ui.runtime().focused().cloned()
}

/// Presses Tab, or Shift+Tab when `back`.
fn tab(ui: &mut Ui, back: bool) {
    let shift = if back { Modifiers::SHIFT } else { Modifiers::NONE };
    let _ = ui.tap(Key::Tab, shift);
}

/// A press on Keyboard shortcuts opens the shortcut help: the column's
/// buttons take a real pointer's click.
#[test]
fn a_press_on_keyboard_shortcuts_opens_help() {
    let mut ui = patch_info();
    let at = centre(&mut ui, &ids::part(&ids::patch(), "shortcuts"));
    click(&mut ui, at);
    assert!(ui.app().overlays.help.is_some(), "the shortcut help opened");
}

/// A module's column taller than the window scrolls with the wheel, and
/// its rows' nodes move with the rows (section 7, rule 7); the column's
/// node is as tall as what shows, not as what it holds, so a screen reader
/// does not take rows out of view as visible.
#[test]
fn a_modules_column_scrolls_its_rows_and_says_what_shows() {
    let mut ui = Ui::open("subtractive.ron");
    ui.resize(900.0, 420.0);
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let column = ids::panel(4);
    // The first parameter row, so it shows before the scroll. Text is set
    // in the system's fonts, so the description above it wraps differently
    // on each OS; a lower row can start just past the window's edge.
    let row = ids::row(4, ids::Kind::Param, "cutoff");
    let tree = ui.a11y_tree();
    let shown = tree.node_by_id(&column).bounds().expect("the column's bounds");
    let before = tree.node_by_id(&row).bounds().expect("the row's bounds");
    assert!(before.height() > 0.0, "the row shows before the scroll: {before:?}");
    ui.lay_out_panels();
    let (_, most) = ui.runtime().scroll_offset(&column).expect("the column scrolls");
    assert!(most > 0.0, "the rows are taller than the window leaves them");
    let slot = ui.runtime().bounds(&column).expect("the column is laid out");
    let scale = f64::from(ui.app().window_scale);
    assert!(
        (shown.height() - f64::from(slot.height) * scale).abs() < 1.0,
        "the column's node is as tall as what shows: {shown:?} {slot:?}"
    );

    let at = centre(&mut ui, &ids::part(&ids::panel(4), "description"));
    let _ = ui.move_to(at);
    let _ = ui.step(
        &[crate::ui_test::Input::pointer(kudelma_ui_core::PointerEvent::Scrolled(
            kudelma_ui_core::ScrollDelta::Lines { x: 0.0, y: -3.0 },
        ))],
    );
    let _ = ui.redraw();
    let after = ui.a11y_tree().node_by_id(&row).bounds().expect("the row's bounds");
    assert!(
        after.y0 < before.y0,
        "the row's node moved up with the row: {before:?} to {after:?}"
    );
}

/// A sub-patch's inspector on the runtime (plan 3.2, row 4d.3): the Mode
/// select changes the mode, a layer's members are rows of
/// `<t>/members/<member>` with Up turned off on the first and Down on the
/// last, Copies sets a stack's count, and a spread's slider moves it as one
/// undo step.
#[test]
fn the_sub_patch_mode_rows_act() {
    let mut ui = nested_patch_info();
    ui.send(Message::Canvas(CanvasEvent::Select(vec![SUB_PATCH])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let panel = ids::panel(SUB_PATCH);
    let mode = |ui: &Ui| match ui.app().inspector_model() {
        crate::inspector::Inspector::SubPatch(s) => s.mode,
        _ => panic!("a sub-patch's inspector"),
    };
    let layer = kudelma_patch::Mode::ALL
        .iter()
        .position(|m| *m == kudelma_patch::Mode::Layer)
        .expect("a layer mode");
    let chose = ui
        .app()
        .inspector_chose(&ids::part(&panel, "mode"), layer)
        .expect("a choice");
    ui.send(chose);
    let _ = ui.redraw();
    assert_eq!(mode(&ui), kudelma_patch::Mode::Layer);
    let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model() else {
        panic!("a sub-patch's inspector");
    };
    let members = ids::part(&panel, "members");
    let tree = ui.a11y_tree();
    let first = members.clone().with(sub.members[0].id);
    assert!(
        tree.node_by_id(&first.clone().with("up")).is_disabled(),
        "the first can't go up"
    );
    let last = members.with(sub.members.last().unwrap().id);
    assert!(
        tree.node_by_id(&last.with("down")).is_disabled(),
        "the last can't go down"
    );

    let stack = kudelma_patch::Mode::ALL
        .iter()
        .position(|m| *m == kudelma_patch::Mode::Stack)
        .expect("a stack mode");
    ui.send(ui.app().inspector_chose(&ids::part(&panel, "mode"), stack).unwrap());
    ui.send(ui.app().inspector_chose(&ids::part(&panel, "copies"), 2).unwrap());
    let _ = ui.redraw();
    let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model() else {
        panic!("a sub-patch's inspector");
    };
    assert_eq!(sub.copies, 3, "the third option is three copies");
    // The fixture exposes the filter's cutoff, so stack mode spreads it.
    let spread = sub.spread.first().expect("an exposed item to spread");
    let id = ids::part(&panel, "spread").with(spread.name.as_str());
    let steps = ui.app().session.edits.history.len();
    let before = spread.amount;
    ui.a11y_action(&id, accesskit::Action::Increment);
    let _ = ui.wake_after(std::time::Duration::from_millis(600));
    let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model() else {
        panic!("a sub-patch's inspector");
    };
    assert!(sub.spread[0].amount > before, "the spread moved");
    assert_eq!(ui.app().session.edits.history.len(), steps + 1, "one undo step");
}

/// A sub-patch's name field takes typing as a draft and Enter applies it,
/// and its Authors box is a multi-line text input whose SetValue, with no
/// focus, is saved and shown at once as one undo step.
#[test]
fn the_sub_patch_name_and_authors_are_runtime_fields() {
    let mut ui = nested_patch_info();
    ui.send(Message::Canvas(CanvasEvent::Select(vec![SUB_PATCH])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let name = ids::part(&ids::panel(SUB_PATCH), "name");
    // The name the patch holds, not the one being typed.
    let stored = |ui: &Ui| {
        ui.app()
            .session
            .hierarchy
            .tile_name(kudelma_core::ModuleId(SUB_PATCH))
            .unwrap_or_default()
    };
    let before = stored(&ui);
    ui.focus(&name);
    let _ = ui.tap(Key::End, Modifiers::NONE);
    let _ = ui.typewrite("X");
    assert_eq!(stored(&ui), before, "typing is only a draft");
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(stored(&ui), format!("{before}X"), "Enter saved the name");
    let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model() else {
        panic!("a sub-patch's inspector");
    };
    assert!(sub.name.ends_with('X'), "renamed: {}", sub.name);

    ui.unfocus_all();
    let authors = crate::patch_info::part_authors_id(SUB_PATCH);
    let tree = ui.a11y_tree();
    assert_eq!(tree.node_by_id(&authors).role(), accesskit::Role::MultilineTextInput);
    let steps = ui.app().session.edits.history.len();
    ui.a11y_set_value(&authors, " Ada\n\nSam");
    let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model() else {
        panic!("a sub-patch's inspector");
    };
    assert_eq!(sub.authors, ["Ada", "Sam"]);
    assert_eq!(
        ui.app().session.patch_info.part_authors(SUB_PATCH),
        Some("Ada\nSam"),
        "shown at once"
    );
    assert_eq!(ui.app().session.edits.history.len(), steps + 1, "one undo step");
}

/// The selection now, as text, to compare before and after a key.
fn selection(ui: &Ui) -> String {
    format!("{:?}", ui.app().session.selection)
}

/// Tab and Shift+Tab from a control that a click focused step within the
/// column and never select a tile (WAI-ARIA APG, keyboard navigation
/// within a page; UX review of #900, finding 1): from Authors in patch
/// info, and from a module row's value field and slider.
#[test]
fn tab_after_a_click_stays_in_the_column() {
    let mut ui = patch_info();
    let at = centre(&mut ui, &authors_part());
    click(&mut ui, at);
    assert_eq!(focused(&ui), Some(authors_part()), "the click focuses Authors");
    let before = selection(&ui);
    tab(&mut ui, false);
    assert_eq!(
        focused(&ui),
        Some(crate::patch_info::credits::add_id()),
        "Tab goes on to Add credit"
    );
    assert_eq!(selection(&ui), before, "Tab selects no tile");

    // Each direction from a fresh click, so Shift+Tab starts from the
    // clicked part, not from where Tab landed.
    for (part, back) in [("value", false), ("value", true)] {
        let mut ui = Ui::open("subtractive.ron");
        ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
        let _ = ui.redraw();
        let id = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), part);
        let at = centre(&mut ui, &id);
        click(&mut ui, at);
        assert_eq!(focused(&ui), Some(id.clone()), "the click focuses {id}");
        let before = selection(&ui);
        tab(&mut ui, back);
        let now = focused(&ui).unwrap_or_else(|| panic!("Tab from {id} (back: {back}) dropped the focus"));
        assert!(
            now.is_under(&ids::panel(4)),
            "Tab from {id} (back: {back}) left the column for {now}"
        );
        assert_eq!(selection(&ui), before, "Tab from {id} (back: {back}) selects no tile");
    }
}

/// Ctrl+Tab into the column's Authors field, then Tab, goes on to Add credit
/// and selects no tile, as from a click (UX review of #900, finding 1).
#[test]
fn tab_after_ctrl_tab_into_the_column_stays_in_it() {
    let mut ui = patch_info();
    for _ in 0..8 {
        if focused(&ui) == Some(authors_part()) {
            break;
        }
        let _ = ui.tap(Key::Tab, Modifiers::CONTROL);
    }
    assert_eq!(focused(&ui), Some(authors_part()), "Ctrl+Tab reaches Authors");
    let before = selection(&ui);
    tab(&mut ui, false);
    assert_eq!(
        focused(&ui),
        Some(crate::patch_info::credits::add_id()),
        "Tab goes on to Add credit"
    );
    assert_eq!(selection(&ui), before, "Tab selects no tile");
}

/// The column's content has equal margins left and right, with the
/// scrollbar's gutter kept whether it scrolls or not, so nothing moves
/// sideways when a short window makes it scroll (Brylie's decision,
/// 2026-11-27; ui-layer.md, section 5, rule 12).
#[test]
fn the_column_margins_match_and_hold_when_it_scrolls() {
    let margins = |ui: &mut Ui| {
        let _ = ui.redraw();
        let column = ui.runtime().bounds(&inspector_id()).expect("the column");
        let field = ui.runtime().bounds(&authors_part()).expect("Authors");
        (
            field.x - column.x,
            (column.x + column.width) - (field.x + field.width),
            field.width,
        )
    };
    let mut ui = patch_info();
    let before = margins(&mut ui);
    let (left, right, _) = before;
    assert_eq!(left, right, "left {left}, right {right}");
    ui.resize(1000.0, 260.0);
    let _ = ui.redraw();
    let column = ui.runtime().bounds(&inspector_id()).expect("the column");
    let shortcuts = ui
        .runtime()
        .bounds(&ids::part(&ids::patch(), "shortcuts"))
        .expect("Keyboard shortcuts");
    assert!(
        shortcuts.y + shortcuts.height > column.y + column.height,
        "the short window makes the column scroll: {shortcuts:?} in {column:?}"
    );
    assert_eq!(margins(&mut ui), before, "nothing moved sideways");

    // Preferences, the other container that pads its content inside its
    // scroll, matches too: its Output safety group starts at the content's
    // left edge, and its "Your name" field ends at the right one.
    let mut ui = patch_info();
    ui.tap(Key::Character(','), Modifiers::platform_shortcut());
    let _ = ui.redraw();
    let body = ui
        .runtime()
        .bounds(&crate::settings::panel::body_id())
        .expect("the body");
    let safety = ui
        .runtime()
        .bounds(&crate::settings::panel::part_id("safety"))
        .expect("Output safety");
    let field = ui
        .runtime()
        .bounds(&crate::settings::panel::author_part())
        .expect("Your name");
    let (left, right) = (safety.x - body.x, (body.x + body.width) - (field.x + field.width));
    assert_eq!(left, right, "Preferences: left {left}, right {right}");
}

/// A draft that focus leaving commits tells autosave to look again, as
/// Enter does: a tag, and a module's typed value, each committed by a
/// press elsewhere (autosave.md; CodeRabbit on #900).
#[test]
fn a_commit_by_leaving_a_field_wakes_autosave() {
    let mut ui = patch_info();
    ui.focus(&tags_part());
    let _ = ui.typewrite("dark");
    ui.app_mut().session.document.settle();
    let at = centre(&mut ui, &authors_part());
    click(&mut ui, at);
    assert_eq!(ui.app().session.document.info().tags, ["dark"], "the tag is added");
    assert!(
        !ui.app().session.document.is_settled(),
        "autosave looks again after a tag"
    );

    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let field = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    let at = centre(&mut ui, &field);
    click(&mut ui, at);
    let _ = ui.typewrite("500");
    ui.app_mut().session.document.settle();
    let other = ids::part(&ids::row(4, ids::Kind::Param, "resonance"), "value");
    let at = centre(&mut ui, &other);
    click(&mut ui, at);
    let (_, cutoff) = (4, 0);
    let stored = ui
        .app()
        .session
        .controller
        .graph()
        .node(kudelma_core::ModuleId(4))
        .unwrap()
        .params[cutoff];
    assert!((stored - 500.0).abs() < 1e-3, "the value is committed: {stored}");
    assert!(
        !ui.app().session.document.is_settled(),
        "autosave looks again after a value"
    );
}

/// The module's title starts with the module's own icon, the one on its
/// tile's header, 16 px, in the icons' colour, before the name (round G,
/// G27; ADR-0117).
#[test]
fn the_title_starts_with_the_modules_icon() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let filter = kudelma_style::module_icon(kudelma_modules::filter::SVF.id).expect("the filter icon");
    assert_eq!(
        ui.app().session.scene.module(4).and_then(|tile| tile.icon),
        Some(filter)
    );
    let icon = ui
        .painted(kudelma_ui::Layer::Panels)
        .into_iter()
        .find_map(|piece| match piece {
            kudelma_ui::paint::testing::Painted::Icon(run) if run.icon.stroke == filter.0 => Some(run),
            _ => None,
        })
        .expect("the module's icon");
    assert_eq!(icon.rect.width, crate::style::ICON_HEADER);
    assert_eq!(icon.colour, crate::style::ICON_COLOUR);
    let name = ui
        .painted_texts(kudelma_ui::Layer::Panels)
        .into_iter()
        .find(|(text, _)| text == "Multimode Filter")
        .expect("the name")
        .1;
    assert!(icon.rect.x + icon.rect.width <= name.x, "before the name");
    assert!(
        (icon.rect.center_y() - name.center_y()).abs() < 2.0,
        "on the name's line"
    );
    // Decorative: it adds no node, so a screen reader meets the name as
    // before: the inspector's column holds no image.
    fn images(node: crate::ui_test::A11yNode<'_>, found: &mut Vec<String>) {
        if node.role() == accesskit::Role::Image {
            found.push(node.name().unwrap_or_default().to_string());
        }
        for child in node.children() {
            images(child, found);
        }
    }
    let tree = ui.a11y_tree();
    let mut found = Vec::new();
    images(tree.node_by_id(&ids::panel(4)), &mut found);
    assert!(found.is_empty(), "{found:?}");
}

/// What an input of module `id` says, by name, in the three places that
/// say it (ADR-0066): the inspector's port line, the port's hover text,
/// and the screen reader's description of the port. Selects the module.
pub(super) fn port_said(ui: &mut Ui, id: u32, input: &str) -> (String, String, String) {
    ui.send(Message::Canvas(CanvasEvent::Select(vec![id])));
    ui.redraw();
    let (index, label) = {
        let graph = ui.app().session.controller.graph();
        let d = graph.node(kudelma_core::ModuleId(id)).unwrap().descriptor;
        let index = d.input_index(input).unwrap();
        (index, d.inputs[index].label)
    };
    let crate::inspector::Inspector::Module(rows) = ui.app().inspector_model() else {
        panic!("module {id}'s inspector");
    };
    let line = rows
        .ports
        .iter()
        .filter(|p| p.direction == "Input")
        .find(|p| p.label == label)
        .unwrap()
        .connects
        .clone();
    let hover = ui.app().session.scene.module(id).unwrap().inputs[index]
        .hover
        .connection
        .clone()
        .unwrap();
    let port = crate::a11y::tree::tile_id(id).with("input").with(input);
    let spoken = ui.a11y_tree().node_by_id(&port).description().unwrap().to_string();
    (line, hover, spoken)
}

/// What parameter `param` of the selected module `id` says it is not used
/// for, shown on its inspector row and spoken in the row's name.
pub(super) fn param_unused(ui: &mut Ui, id: u32, param: &str) -> (Option<String>, String) {
    let crate::inspector::Inspector::Module(rows) = ui.app().inspector_model() else {
        panic!("module {id}'s inspector");
    };
    let index = {
        let graph = ui.app().session.controller.graph();
        graph
            .node(kudelma_core::ModuleId(id))
            .unwrap()
            .descriptor
            .param_index(param)
            .unwrap()
    };
    let shown = rows.params.iter().find(|p| p.index == index).unwrap().unused.clone();
    let node = crate::inspector::ids::row(id, crate::inspector::ids::Kind::Param, param);
    let spoken = ui.a11y_tree().node_by_id(&node).name().unwrap().to_string();
    (shown, spoken)
}
