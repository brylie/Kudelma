//! The inspector's rows fit their line: a long name gives way first, and a
//! crossing grid's rows show their crossings whole and apart
//! (visual-system.md, The inspector).

use super::*;
use crate::Message;
use crate::ui_test::Ui;
use kudelma_canvas::CanvasEvent;

/// Every node inside `node`, depth first, `node` first.
fn all_under<'a>(node: crate::ui_test::A11yNode<'a>) -> Vec<crate::ui_test::A11yNode<'a>> {
    let mut out = vec![node];
    for child in node.children() {
        out.extend(all_under(child));
    }
    out
}

/// On a row with a long name, the label gives way first: the value, the ×
/// and the pin at the end of its line all fit, clear of the scroll bar and
/// of each other, as on a sub-patch's rows such as "Routing: Mute in 2 to
/// out 1" (visual-system.md, The inspector, Pins).
#[test]
fn a_long_row_name_gives_way_so_its_value_and_pins_fit() {
    use accesskit::Role;
    let mut ui = Ui::with_app(crate::surface::app_tests::app_of(crate::surface::grid_tests::GRID));
    ui.resize(1440.0, 900.0);
    ui.send(Message::Canvas(CanvasEvent::Select(vec![1])));
    let _ = ui.redraw();
    let tree = ui.a11y_tree();
    // A row is a group named for its label; its value box has the name too.
    let row_of = |name: &str| {
        (all_under(tree.root()).into_iter())
            .find(|node| node.role() == Role::Group && node.name() == Some(name))
            .unwrap_or_else(|| panic!("the row {name}"))
    };
    let top = row_of("Routing: In 2 to out 1").bounds().expect("the row is laid out");
    // The scroll view that holds the rows: the bar takes its right edge.
    let view = (all_under(tree.root()).into_iter())
        .filter(|node| node.role() == Role::ScrollView)
        .filter_map(|node| node.bounds())
        .find(|b| b.x0 <= top.x0 && b.x1 >= top.x1 && b.y0 <= top.y0 && b.y1 >= top.y0)
        .expect("the inspector's scroll view");
    let bar = f64::from(crate::style::scroll_padding(0.0, 0.0).right);
    let edge = view.x1 - bar;
    let parts = [
        Role::Button,
        Role::SpinButton,
        Role::Slider,
        Role::TextInput,
        Role::Switch,
    ];
    let mut checked = 0;
    for name in [
        "Routing: In 2 to out 1",
        "Routing: Mute in 2 to out 1",
        "Routing: In 4 to out 4",
    ] {
        let row = row_of(name);
        let mut controls: Vec<_> = (all_under(row).into_iter())
            .filter(|node| parts.contains(&node.role()))
            .filter_map(|node| Some((node.name().unwrap_or_default().to_owned(), node.bounds()?)))
            .collect();
        assert!(controls.len() >= 2, "{name}: its value and its pins: {controls:?}");
        controls.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
        for (part, at) in &controls {
            assert!(at.x1 <= edge + 0.5, "{name}: {part} ends at {} past {edge}", at.x1);
        }
        for pair in controls.windows(2) {
            assert!(pair[0].1.x1 <= pair[1].1.x0 + 0.5, "{name}: {pair:?} overlap");
        }
        checked += 1;
    }
    assert_eq!(checked, 3);
}

/// Under a crossing grid's heading each row shows only its crossing, whole
/// and never cut, and no two rows of the tile's inspector show the same
/// words, at the inspector's narrowest width too; the grid's rows are a
/// group named by the grid, and each row keeps its whole name for a screen
/// reader (visual-system.md, The inspector, A crossing grid's rows).
#[test]
fn a_grid_s_rows_show_their_crossings_whole_and_apart() {
    use accesskit::Role;
    for (width, height) in [(1440.0, 900.0), (1024.0, 700.0)] {
        let mut ui = Ui::with_app(crate::surface::app_tests::app_of(
            &crate::surface::grid_tests::designed_grid(),
        ));
        ui.resize(width, height);
        ui.send(Message::Canvas(CanvasEvent::Select(vec![1])));
        let _ = ui.redraw();
        let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model().clone() else {
            panic!("the tile's inspector");
        };
        assert!(
            sub.params.iter().any(|row| row.label == "Cutoff"),
            "Cutoff follows the grid"
        );
        ui.lay_out_panels();
        let mut text = kudelma_ui::paint::Typesetter::new();
        let mut seen_words = Vec::new();
        for exposed in &sub.params {
            let seen = match &exposed.grid {
                Some(grid) => exposed
                    .label
                    .strip_prefix(&format!("{grid}: "))
                    .expect("a part's name starts with its grid's"),
                None => exposed.label.as_str(),
            };
            let label = ids::part(&exposed.row.ui, ids::LABEL);
            let at = ui
                .runtime()
                .bounds(&label)
                .unwrap_or_else(|| panic!("{width}: no label for {}", exposed.label));
            let needs = text.measure(seen, style::BODY_TEXT, None).width;
            if exposed.grid.is_some() {
                assert!(
                    at.width + 0.5 >= needs,
                    "{width}: {seen:?} needs {needs} and has {}",
                    at.width
                );
            }
            seen_words.push(seen.to_owned());
        }
        let mut sorted = seen_words.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            seen_words.len(),
            "{width}: two rows show the same words: {seen_words:?}"
        );
        // The group and the whole names a screen reader hears.
        let tree = ui.a11y_tree();
        // The canvas's grid has the name too: look inside the inspector.
        let inspector = all_under(tree.root())
            .into_iter()
            .find(|node| node.role() != Role::Tab && node.name() == Some("Inspector"))
            .expect("the inspector");
        let group = all_under(inspector)
            .into_iter()
            .find(|node| node.role() == Role::Group && node.name() == Some("Routing"))
            .expect("the grid's rows are a group named Routing");
        let names: Vec<_> = all_under(group)
            .iter()
            .filter_map(|node| node.name().map(str::to_owned))
            .collect();
        assert!(names.iter().any(|name| name == "Routing: In 2 to out 1"), "{names:?}");
        assert!(
            names.iter().any(|name| name == "Routing: Mute in 2 to out 1"),
            "{names:?}"
        );
        assert!(
            !names.iter().any(|name| name == "Cutoff"),
            "Cutoff is not in the grid's group: {names:?}"
        );
    }
}

/// A name longer than the column, as a player can give a sub-patch.
const LONG: &str = "Slow evening chorus with a soft and rather distant tail";

/// A patch whose inspectors all have [`LONG`] names: a select (1) with two
/// members, a stack (2) that exposes and spreads a cutoff, an LFO (3) and
/// a module this version does not have (7) that modulate a filter (4), and
/// a slot (5) whose part is a sub-patch (6). A Send (8) has a long text.
fn long_names() -> String {
    r#"Patch(version: 1, metadata: Metadata(name: "Long names"), subpatches: {
        "one": SubPatch(metadata: Metadata(name: "NAME"), modules: [
            PatchModule(id: 1, kind: "core.osc.oscillator@1"),
            PatchModule(id: 2, kind: "core.struct.output@1", label: Some("out")),
        ], cables: [PatchCable(from: (1, "out"), to: (2, "in"))]),
        "two": SubPatch(metadata: Metadata(name: "NAME 2")),
        "select": SubPatch(metadata: Metadata(name: "NAME"), mode: Select, members: [1, 2], modules: [
            PatchModule(id: 1, kind: "core.struct.subpatch@1", subpatch: Some("one")),
            PatchModule(id: 2, kind: "core.struct.subpatch@1", subpatch: Some("two")),
        ]),
        "stack": SubPatch(metadata: Metadata(name: "NAME"), mode: Stack, copies: 2, modules: [
            PatchModule(id: 1, kind: "core.filter.multimode@2"),
        ], exposed: [Exposed(name: "NAME", module: 1, param: "cutoff")], spread: {"NAME": 0.5}),
        "part": SubPatch(metadata: Metadata(name: "NAME"), modules: [
            PatchModule(id: 1, kind: "core.struct.input@1", label: Some("in")),
            PatchModule(id: 2, kind: "core.filter.gentle@1"),
            PatchModule(id: 3, kind: "core.struct.output@1", label: Some("out")),
        ], cables: [
            PatchCable(from: (1, "out"), to: (2, "in")),
            PatchCable(from: (2, "low_pass"), to: (3, "in")),
        ], exposed: [Exposed(name: "cutoff", module: 2, param: "cutoff")], roles: ["core.role.filter@1"]),
    }, modules: [
        PatchModule(id: 1, kind: "core.struct.subpatch@1", subpatch: Some("select")),
        PatchModule(id: 2, kind: "core.struct.subpatch@1", subpatch: Some("stack")),
        PatchModule(id: 3, kind: "core.mod.lfo@1", label: Some("NAME")),
        PatchModule(id: 4, kind: "core.filter.multimode@2", label: Some("NAME")),
        PatchModule(id: 5, kind: "core.struct.slot@1", label: Some("NAME"),
            slot: Some(Slot(role: "core.role.filter@1", part: Some(6)))),
        PatchModule(id: 6, kind: "core.struct.subpatch@1", subpatch: Some("part")),
        PatchModule(id: 7, kind: "future.effect@1", label: Some("NAME"), params: {"amount": 0.5}),
        PatchModule(id: 8, kind: "core.route.send@1", data: {"name": Text("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW")}),
    ],
    modulation: [
        PatchModulation(source: (3, "out"), target: (4, "cutoff"), depth: 0.5),
        PatchModulation(source: (7, "out"), target: (4, "resonance"), depth: 0.5),
    ],
    midi: [PatchMidiMapping(target: (4, "cutoff"), channel: 0, controller: 74)])"#
        .replace("NAME", LONG)
}

/// The faults in the inspector's column as it is laid out, not as it is
/// cut: each part with a UI ID that ends past the column's margin, and each
/// line of text that is painted past it. The column has one width, 280 px,
/// so that is its narrowest too.
fn past_the_edge(ui: &mut Ui) -> Vec<String> {
    let _ = ui.redraw();
    ui.lay_out_panels();
    let column = ui.runtime().bounds(&inspector_id()).expect("the column");
    let edge = column.x + column.width - CONTENT_PADDING;
    let tree = ui.a11y_tree();
    let mut out: Vec<String> = (tree.parts_under(&inspector_id()).iter())
        // The scroll view is the column itself.
        .filter(|id| id.keys().len() > inspector_id().keys().len() + 1)
        .filter_map(|id| {
            let at = ui.runtime().bounds(id)?;
            (at.x + at.width > edge + 0.5).then(|| format!("{id} ends at {} past {edge}", at.x + at.width))
        })
        .collect();
    out.sort();
    let texts = ui.painted_texts(kudelma_ui::Layer::Panels);
    out.extend(
        (texts.into_iter())
            // The status bar runs under the column.
            .filter(|(_, at)| at.x >= column.x && at.y < column.y + column.height)
            .filter(|(_, at)| at.x + at.width > edge + 0.5)
            .map(|(words, at)| format!("the words {words:?} end at {} past {edge}", at.x + at.width)),
    );
    out
}

/// The inspector of each kind of tile, with names longer than the column,
/// keeps every part of every row inside the column: a select's member rows,
/// with Remove at their end, a stack's spread, a module's name and Help, a
/// modulation card, what an LFO drives, a MIDI mapping with and without
/// MIDI learn, a slot's Part list, and an unknown module's links
/// (visual-system.md, The inspector: the label gives way first).
#[test]
fn a_long_name_pushes_no_part_past_the_columns_edge() {
    let mut ui = Ui::with_app(crate::tests::app_with_text(&long_names()));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let tiles = [
        (1, "select", "members"),
        (2, "stack", "spread"),
        (3, "LFO", "drives"),
        (4, "filter", "param/resonance/assignment"),
        (5, "slot", "part"),
        (7, "unknown", "link/assignment"),
        (8, "Send", "data/name/apply"),
    ];
    let mut faults = Vec::new();
    for learn in [false, true] {
        if learn {
            ui.send(Message::Learn(crate::learn::Message::Toggle));
        }
        for (module, what, shows) in tiles {
            ui.send(Message::Canvas(CanvasEvent::Select(vec![module])));
            let past = past_the_edge(&mut ui);
            faults.extend(past.into_iter().map(|part| format!("{what}, learn {learn}: {part}")));
            // The row the case is about is there, so no case passes empty.
            // MIDI learn hides the modulation cards.
            let row = ids::part(&ids::panel(module), shows);
            assert!(learn || ui.a11y_tree().has_part_under(&row), "{what}: {row} is shown");
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
