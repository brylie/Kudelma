//! Patch info in the column: the tags, the authors, the credits, and their keys.

use super::*;

/// Typing a tag and pressing Enter adds it, and its remove button takes
/// it away again: one tag for one press, from the pointer or a screen
/// reader (patch-metadata.md, Patch info).
#[test]
fn a_tag_is_added_and_removed_once() {
    let mut ui = patch_info();
    ui.focus(&tags_part());
    let _ = ui.typewrite("drone, dark");
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(ui.app().session.document.info().tags, ["drone", "dark"]);
    assert_eq!(ui.app().session.patch_info.tag_draft, "");

    let remove = |tag: &str| ids::part(&ids::part(&ids::patch(), "tag").with(tag), "remove");
    let at = centre(&mut ui, &remove("drone"));
    click(&mut ui, at);
    assert_eq!(ui.app().session.document.info().tags, ["dark"], "one press, one tag");

    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    ui.a11y_action(&remove("dark"), accesskit::Action::Click);
    assert!(
        ui.app().session.document.info().tags.is_empty(),
        "a screen reader's Click removes it"
    );
}

/// The Authors box (ui-layer.md, section 8, rule 7): Enter inserts a line
/// break, the box keeps what was typed while it has focus, the stored
/// authors are tidied, and once focus leaves the box shows them. Patch
/// info's box makes no undo step.
#[test]
fn the_authors_box_keeps_its_draft_until_focus_leaves() {
    let mut ui = patch_info();
    let steps = ui.app().session.edits.history.len();
    ui.focus(&authors_part());
    let _ = ui.typewrite("Ada");
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.typewrite("Sam");
    assert_eq!(ui.app().session.patch_info.authors, "Ada\n\nSam", "as typed");
    assert_eq!(ui.app().session.document.info().authors, ["Ada", "Sam"], "tidied");
    assert_eq!(ui.focused_field(), Some(authors_part()), "Enter kept the focus");

    // Focus leaving, with a press on the Tags field, shows the stored list.
    let at = centre(&mut ui, &tags_part());
    click(&mut ui, at);
    assert_eq!(ui.focused_field(), Some(tags_part()));
    assert_eq!(ui.app().session.patch_info.authors, "Ada\nSam");
    assert_eq!(ui.app().session.edits.history.len(), steps, "no undo step");
}

/// Undo in the Authors box undoes the typing in the box and never reaches
/// the patch's history (undo.md, What is not undoable, Root Patch info).
#[test]
fn undo_in_the_authors_box_undoes_its_typing_not_the_patch() {
    let mut ui = patch_info();
    let step = ui.app().session.edits.history.undo_step().map(|s| s.name().to_owned());
    let steps = ui.app().session.edits.history.len();
    ui.focus(&authors_part());
    let _ = ui.typewrite("Ada");
    let _ = ui.tap(Key::Character('z'), Modifiers::platform_shortcut());
    assert_ne!(ui.app().session.patch_info.authors, "Ada", "the box undid its typing");
    assert_eq!(ui.focused_field(), Some(authors_part()), "the box keeps the focus");
    assert_eq!(ui.app().session.edits.history.len(), steps, "no patch undo step");
    assert_eq!(
        ui.app().session.edits.history.undo_step().map(|s| s.name().to_owned()),
        step,
        "the patch's history is untouched"
    );
}

/// Alt+Enter (Option+Return) in the Authors box types a line break, as
/// Enter does, and opens no menu: a field has no menu here, so the menu
/// key that Alt+Enter is on the canvas stays out of it (ui-layer.md,
/// section 6, rule 13).
#[test]
fn alt_enter_in_the_authors_box_types_a_line_break() {
    let mut ui = patch_info();
    ui.focus(&authors_part());
    let _ = ui.typewrite("Ada");
    let _ = ui.tap(Key::Enter, Modifiers::ALT);
    let _ = ui.typewrite("Sam");
    assert_eq!(ui.app().session.patch_info.authors, "Ada\nSam");
    assert_eq!(ui.focused_field(), Some(authors_part()), "the box keeps the focus");
    assert!(ui.app().overlays.tile_menu().is_none(), "no menu opened");
}

/// A screen reader's SetValue on the Authors box takes the path focus
/// leaving takes: the stored authors are tidied and shown at once, with
/// no undo step.
#[test]
fn a_screen_readers_set_value_on_the_authors_is_stored_and_shown() {
    let mut ui = patch_info();
    let steps = ui.app().session.edits.history.len();
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    ui.a11y_set_value(&authors_part(), " Ada\n\nSam\nada");
    assert_eq!(ui.app().session.document.info().authors, ["Ada", "Sam"]);
    assert_eq!(ui.app().session.patch_info.authors, "Ada\nSam");
    assert_eq!(ui.app().session.edits.history.len(), steps, "no undo step");
}

/// Patch info with the tags `tags`, nothing selected.
fn with_tags(tags: &[&str]) -> Ui {
    let mut ui = patch_info();
    ui.app_mut()
        .session
        .document
        .edit_info(|info| info.tags = tags.iter().map(ToString::to_string).collect());
    let _ = ui.redraw();
    ui
}

/// Every control of patch info is in the Tab order, top to bottom as it is
/// laid out (WCAG 2.2, SC 2.4.3; Brylie's decision, 2026-11-25): Authors,
/// each credit's Name, Work, Link, and Remove, Add credit, the tags as one
/// stop, the Tags field, Choose, Keyboard shortcuts, then
/// the bar. Back from Authors, the tab list, then the canvas's last tile.
#[test]
fn tab_walks_patch_info_top_to_bottom() {
    use crate::patch_info::{credits, tag_remove_id};
    let mut ui = with_tags(&["drone", "dark", "slow"]);
    ui.send(Message::PatchInfo(Info::AddCredit));
    let _ = ui.redraw();
    let _ = ui.typewrite("Ada");
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    // Tall enough to lay out every part without scrolling.
    ui.resize(1200.0, 1600.0);
    let _ = ui.redraw();
    let patch = ids::patch();
    let order = [
        authors_part(),
        credits::field_id(0, credits::Field::Name),
        credits::field_id(0, credits::Field::Work),
        credits::field_id(0, credits::Field::Link),
        credits::remove_id(0),
        credits::add_id(),
        tag_remove_id("drone"),
        tags_part(),
        ids::part(&patch, "choose_licence"),
        ids::part(&patch, "shortcuts"),
    ];
    ui.lay_out_panels();
    let tops: Vec<f32> = order
        .iter()
        .map(|id| ui.runtime().bounds(id).expect("laid out").y)
        .collect();
    assert!(
        tops.windows(2).all(|pair| pair[0] < pair[1]),
        "laid out top to bottom: {tops:?}"
    );

    ui.focus(&authors_part());
    for id in &order[1..] {
        tab(&mut ui, false);
        assert_eq!(focused(&ui).as_ref(), Some(id));
    }
    // On to the bar, or the top run when the bar has no stop, and back.
    let (bar, top) = (ui.app().bar_stops(), ui.app().top_stops());
    tab(&mut ui, false);
    assert_eq!(focused(&ui).as_ref(), bar.first().or(top.first()), "on past the column");
    tab(&mut ui, true);
    assert_eq!(focused(&ui).as_ref(), order.last(), "and back");
    for id in order[..order.len() - 1].iter().rev() {
        tab(&mut ui, true);
        assert_eq!(focused(&ui).as_ref(), Some(id));
    }
    // Before the first, the tab list, one stop before its panel (the
    // WAI-ARIA Tabs pattern; plan 3.2, row 4e), then the canvas's last
    // tile, as reading order goes (Brylie's decision, 2026-11-29).
    tab(&mut ui, true);
    assert_eq!(
        focused(&ui),
        Some(crate::tabs::tab_id(crate::matrix::Tab::Inspector)),
        "back to the tab list"
    );
    tab(&mut ui, true);
    assert_eq!(focused(&ui), Some(crate::canvas::canvas_id()), "back into the canvas");
    let last = ui.app().session.scene.reading_order().last().map(|tile| tile.id);
    assert_eq!(
        ui.app().session.selection.iter().copied().next(),
        last,
        "on its last tile"
    );
}

/// The tags are one stop, a toolbar named "Tags" (the WAI-ARIA toolbar
/// pattern, as in Your patches): Left and Right move and stop at the ends,
/// Home and End go to them, and Tab comes back to the tag last focused.
/// Each remove button keeps its own name.
#[test]
fn the_tags_are_one_toolbar_stop() {
    use crate::patch_info::{tag_remove_id, tags_toolbar_id};
    let mut ui = with_tags(&["drone", "dark", "slow"]);
    let press = |ui: &mut Ui, named: Key| {
        let _ = ui.tap(named, Modifiers::NONE);
    };
    ui.focus(&authors_part());
    tab(&mut ui, false);
    assert_eq!(focused(&ui), Some(crate::patch_info::credits::add_id()));
    tab(&mut ui, false);
    assert_eq!(focused(&ui), Some(tag_remove_id("drone")));
    press(&mut ui, Key::Left);
    assert_eq!(focused(&ui), Some(tag_remove_id("drone")), "Left stops at the first");
    press(&mut ui, Key::Right);
    assert_eq!(focused(&ui), Some(tag_remove_id("dark")));
    press(&mut ui, Key::End);
    assert_eq!(focused(&ui), Some(tag_remove_id("slow")));
    press(&mut ui, Key::Right);
    assert_eq!(focused(&ui), Some(tag_remove_id("slow")), "Right stops at the last");
    press(&mut ui, Key::Home);
    press(&mut ui, Key::Right);
    tab(&mut ui, false);
    assert_eq!(focused(&ui), Some(tags_part()), "Tab leaves the tags");
    tab(&mut ui, true);
    assert_eq!(
        focused(&ui),
        Some(tag_remove_id("dark")),
        "back to the tag last focused"
    );

    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let tree = ui.a11y_tree();
    let toolbar = tree.node_by_id(&tags_toolbar_id());
    assert_eq!(toolbar.role(), accesskit::Role::Toolbar);
    assert_eq!(toolbar.name(), Some("Tags"));
    let remove = tree.node_by_id(&tag_remove_id("dark"));
    assert_eq!(remove.name(), Some("Remove tag dark"));
}

/// Removing the focused tag moves the focus to the next tag, or the
/// previous at the end, or the Tags field once none are left, and the
/// tags' Tab stop never lands on a tag that went.
#[test]
fn removing_the_focused_tag_keeps_the_keyboards_place() {
    use crate::patch_info::tag_remove_id;
    let mut ui = with_tags(&["drone", "dark", "slow"]);
    let enter = |ui: &mut Ui| {
        let _ = ui.tap(Key::Enter, Modifiers::NONE);
    };
    ui.focus(&authors_part());
    tab(&mut ui, false);
    assert_eq!(focused(&ui), Some(crate::patch_info::credits::add_id()));
    tab(&mut ui, false);
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    enter(&mut ui);
    assert_eq!(ui.app().session.document.info().tags, ["drone", "slow"]);
    assert_eq!(focused(&ui), Some(tag_remove_id("slow")), "the next tag");
    enter(&mut ui);
    assert_eq!(focused(&ui), Some(tag_remove_id("drone")), "the previous, at the end");
    assert_eq!(ui.app().session.patch_info.last_tag.as_deref(), Some("drone"));
    enter(&mut ui);
    assert!(ui.app().session.document.info().tags.is_empty());
    assert_eq!(focused(&ui), Some(tags_part()), "the Tags field, once none are left");
    assert!(
        ui.app()
            .inspector_stops()
            .iter()
            .all(|stop| !stop.is_under(&crate::patch_info::tags_toolbar_id())),
        "no stop for a tag that went"
    );
}

/// Escape on one of patch info's buttons gives the keys back to the
/// canvas, as from the toolbar.
#[test]
fn escape_on_a_button_returns_to_the_canvas() {
    let mut ui = patch_info();
    ui.focus(&authors_part());
    tab(&mut ui, false);
    assert_eq!(focused(&ui), Some(crate::patch_info::credits::add_id()));
    tab(&mut ui, false);
    assert_eq!(focused(&ui), Some(tags_part()));
    tab(&mut ui, false);
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    assert_eq!(focused(&ui), None, "the column let the focus go");
}

/// Every node patch info gives has a role, every part but text has a name,
/// every part that acts offers its action and lies in the column, and
/// each part keeps its UI ID.
#[test]
fn patch_infos_nodes_are_named_and_placed() {
    let mut ui = with_tags(&["drone"]);
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let tree = ui.a11y_tree();
    let patch = ids::patch();
    let column = tree.node_by_id(&patch);
    assert_eq!(column.name(), Some("Patch"));
    assert_eq!(
        column.role(),
        accesskit::Role::ScrollView,
        "a scroll view (section 7, rule 28)"
    );
    let left = column.bounds().expect("the column has bounds").x0;
    let parts = tree.parts_under(&patch);
    for id in &parts {
        let node = tree.node_by_id(id);
        // A field's text runs are its text, for a screen reader's caret.
        if node.role() == accesskit::Role::TextRun {
            continue;
        }
        if node.role() == accesskit::Role::Label {
            assert!(node.value().is_some_and(|text| !text.is_empty()), "{id} says its words");
            continue;
        }
        assert!(node.name().is_some_and(|name| !name.is_empty()), "{id} has a name");
        if node.role() == accesskit::Role::Button {
            assert!(node.offers(accesskit::Action::Click), "{id} can be pressed");
            let bounds = node.bounds().expect("a button has bounds");
            assert!(bounds.x0 >= left - 0.5, "{id} lies in the column");
        }
    }
    let part = |key: &'static str| ids::part(&patch, key);
    for id in [
        part("name"),
        authors_part(),
        crate::patch_info::tag_remove_id("drone"),
        tags_part(),
        part("licence"),
        part("choose_licence"),
        part("hint"),
        part("shortcuts"),
    ] {
        assert!(parts.contains(&id), "{id} is reported");
    }
    assert_eq!(
        tree.node_by_id(&authors_part()).role(),
        accesskit::Role::MultilineTextInput
    );
}

/// Leaving the Tags field adds what is typed, by a press elsewhere or by
/// Tab, as Enter does; Escape drops it (Brylie's decision, 2026-11-25).
#[test]
fn leaving_the_tags_field_adds_the_typed_tag_and_escape_drops_it() {
    let mut ui = patch_info();
    ui.focus(&tags_part());
    let _ = ui.typewrite("drone");
    let _ = ui.tap(Key::Tab, Modifiers::NONE);
    assert_eq!(ui.app().session.document.info().tags, ["drone"], "Tab adds it");

    ui.focus(&tags_part());
    let _ = ui.typewrite("dark");
    let at = centre(&mut ui, &authors_part());
    click(&mut ui, at);
    assert_eq!(
        ui.app().session.document.info().tags,
        ["drone", "dark"],
        "a press elsewhere adds it"
    );

    ui.focus(&tags_part());
    let _ = ui.typewrite("slow");
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    assert_eq!(
        ui.app().session.document.info().tags,
        ["drone", "dark"],
        "Escape drops it"
    );
    assert_eq!(ui.app().session.patch_info.tag_draft, "");
}
