//! The rows of a module's parameters: the slider, the value box, and the cards of
//! its modulation.

use super::*;

/// A screen reader's SetValue on a row's value field commits the value as
/// one undo step: it goes to the app's item, not the runtime's field,
/// which would only make a draft of it.
#[test]
fn a_screen_readers_set_value_on_a_value_field_commits_one_step() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let row = ids::row(4, ids::Kind::Param, "cutoff");
    let field = ids::part(&row, "value");
    let steps = ui.app().session.edits.history.len();
    ui.a11y_set_value(&field, "1234");
    let node = ui
        .app()
        .session
        .controller
        .graph()
        .node(kudelma_core::ModuleId(4))
        .unwrap();
    let value = node.params[param!(filter::SVF, "cutoff").index()];
    assert!((value - 1234.0).abs() < 1.0, "committed: {value}");
    assert!(ui.app().session.value_draft.is_none(), "no draft left");
    assert_eq!(ui.app().session.edits.history.len(), steps + 1, "one undo step");
}

/// Two screen reader Increments on an inspector slider in quick turn, then
/// only time passing: the runtime wakes at the group's deadline, the group
/// ends, and the two steps are one undo step (section 7, rule 6).
#[test]
fn a_screen_readers_slider_steps_end_with_time_alone() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let slider = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    let steps = ui.app().session.edits.history.len();
    ui.a11y_action(&slider, accesskit::Action::Increment);
    ui.a11y_action(&slider, accesskit::Action::Increment);
    assert_eq!(ui.app().session.edits.history.len(), steps, "the group is still open");
    let heard = ui.wake_after(std::time::Duration::from_millis(600));
    let ends = heard.iter().filter(|m| matches!(m, Message::SliderReleased)).count();
    assert_eq!(ends, 1, "one End: {heard:?}");
    assert_eq!(ui.app().session.edits.history.len(), steps + 1, "one undo step");
}

/// A screen reader's Focus on an inspector field, while a canvas knob has
/// the keys, gives the field the keys: the knob lets go, so the canvas no
/// longer reports a focus or takes the keys (CodeRabbit on #900).
#[test]
fn a_readers_focus_on_a_field_takes_the_keys_from_a_knob() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let knob: UiId = "canvas/4/param/cutoff".parse().unwrap();
    ui.a11y_action(&knob, accesskit::Action::Focus);
    let _ = ui.redraw();
    assert!(ui.app().a11y.focus().is_some(), "the knob has the keys");
    let field = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    ui.a11y_action(&field, accesskit::Action::Focus);
    let _ = ui.redraw();
    assert_eq!(focused(&ui), Some(field), "the field has the focus");
    assert_eq!(ui.app().a11y.focus(), None, "the knob let go");
    assert!(!ui.app().canvas_has_focus(), "the canvas has no keys");
}

/// The pointer leaving a row that has left the inspector's model, as one
/// does when the selection changes mid-drag, still clears the lit drop
/// row, so no row stays lit for a drop it cannot take.
#[test]
fn leaving_a_row_that_went_clears_the_drop_row() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let gone = ids::row(99, ids::Kind::Param, "cutoff");
    assert!(
        matches!(
            ui.app().inspector_hovered(&gone, false),
            Some(Message::Inspector(crate::inspector::Message::DropRow(None)))
        ),
        "leaving clears it"
    );
    assert!(ui.app().inspector_hovered(&gone, true).is_none(), "it takes no drop");
}

/// On a sub-patch's exposed row the value box stays on the label line, as
/// on a module's row, with the pin column after it at the row's right edge:
/// the tile's ×, then the outer surface's pin (#901; visual-system.md, The
/// inspector, Pins).
#[test]
fn an_exposed_rows_field_stays_on_its_label_line() {
    let patch = include_str!("../../../../../../patch-library/patches/nested-subtractive.ron");
    let mut ui = Ui::with_app(crate::tests::app_with_text(patch));
    ui.send(Message::Canvas(CanvasEvent::Select(vec![2])));
    let _ = ui.redraw();
    let row = ids::row(2, ids::Kind::Exposed, "cutoff");
    let whole = ui.runtime().bounds(&row).expect("the row");
    let bounds = |part: &'static str| ui.runtime().bounds(&ids::part(&row, part)).expect(part);
    let (value, expose) = (bounds("value"), bounds("expose"));
    assert!(
        (expose.x + expose.width - (whole.x + whole.width)).abs() < 0.5,
        "the pin column ends at the row's right edge: {expose:?}, {whole:?}"
    );
    assert!(
        value.x + value.width <= expose.x,
        "the value box ends before it: {value:?}, {expose:?}"
    );
    assert!(
        expose.y < value.y + value.height && value.y < expose.y + expose.height,
        "on one line: {value:?}, {expose:?}"
    );
}

/// A sub-patch that exposes a momentary button has no inspector row for
/// it, as a module has none for its hold: Fade's times have rows and its
/// Fade button does not (transient-params.md).
#[test]
fn an_exposed_momentary_button_has_no_row() {
    let patch = include_str!("../../../../../../patch-library/patches/fade.ron");
    let mut ui = Ui::with_app(crate::tests::app_with_text(patch));
    ui.send(Message::Canvas(CanvasEvent::Select(vec![3])));
    let _ = ui.redraw();
    let shown = |name: &str| ui.runtime().bounds(&ids::row(3, ids::Kind::Exposed, name)).is_some();
    assert!(shown("fade in"), "a time has its row");
    assert!(!shown("fade"), "the button has none");
}

/// A double-click on a parameter's slider resets the parameter to its
/// default, as the runtime's slider rule says (ui-layer.md, section 5,
/// rule 16), from anywhere on the track.
#[test]
fn a_double_click_on_a_slider_resets_its_parameter() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let (index, default) = {
        let graph = ui.app().session.controller.graph();
        let node = graph.node(kudelma_core::ModuleId(4)).expect("the filter");
        let index = kudelma_core::ModuleNames::parameter_index(node, "cutoff").expect("cutoff");
        (index, node.spec(index).expect("its spec").default)
    };
    ui.app_mut().edit(|app| {
        app.session
            .controller
            .set_param(kudelma_core::ModuleId(4), index, 5000.0)
            .expect("set");
        app.commit();
    });
    let _ = ui.redraw();
    let slider = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    let track = ui.runtime().bounds(&slider).expect("the slider is laid out");
    // Near the left end, far from both the value and the default.
    let at = kudelma_ui_core::Point::new(track.x + track.width * 0.1, track.center().y);
    ui.move_to(at);
    for _ in 0..2 {
        ui.press();
        ui.release();
    }
    let _ = ui.redraw();
    let stored = ui
        .app()
        .session
        .controller
        .graph()
        .node(kudelma_core::ModuleId(4))
        .unwrap()
        .params[index];
    // Exactly: a trip through the slider's place would bend 1000 Hz.
    assert_eq!(stored, default);
}

/// A slider, or the control channel's position, at the place of the value a
/// parameter has leaves that value as it is, to the last bit (ui-layer.md,
/// section 7, rule 5). Both stand where the trip through the place bends it.
#[test]
fn a_position_at_the_values_own_place_keeps_the_value() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let (index, spec) = {
        let graph = ui.app().session.controller.graph();
        let node = graph.node(kudelma_core::ModuleId(4)).expect("the filter");
        let index = kudelma_core::ModuleNames::parameter_index(node, "cutoff").expect("cutoff");
        (index, node.spec(index).expect("its spec"))
    };
    let stored = |ui: &Ui| {
        ui.app()
            .session
            .controller
            .graph()
            .node(kudelma_core::ModuleId(4))
            .unwrap()
            .params[index]
    };
    let slider = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    let bent = (500..3_000)
        .map(|hz| hz as f32)
        .filter(|&hz| hz != spec.default && spec.denormalize(spec.normalize(hz)) != hz)
        .take(20)
        .collect::<Vec<_>>();
    assert_eq!(bent.len(), 20, "these come back from their place changed");
    for hz in bent {
        ui.app_mut().edit(|app| {
            app.session
                .controller
                .set_param(kudelma_core::ModuleId(4), index, hz)
                .expect("set");
            app.commit();
        });
        let _ = ui.redraw();
        let position = spec.normalize(hz);
        let slid = ui
            .app()
            .inspector_slid(&slider, position, kudelma_ui::SlidePhase::Move)
            .expect("the slider routes");
        ui.send(slid);
        assert_eq!(stored(&ui), hz, "the slider");
        ui.send(Message::Inspector(crate::inspector::Message::Param {
            module: 4,
            index,
            position,
        }));
        assert_eq!(stored(&ui), hz, "the control channel");
    }
}

/// A slider on an exposed row stores the value the row shows: its
/// position is over the surface's range, here 200 to 2000 Hz, not the
/// filter's whole range (sub-patches.md; CodeRabbit on #900).
#[test]
fn an_exposed_slider_stores_the_value_over_its_surface_range() {
    let patch = include_str!("../../../../../../patch-library/patches/nested-subtractive.ron")
        .replace("range: Some((20.0, 20000.0))", "range: Some((200.0, 2000.0))");
    let mut ui = Ui::with_app(crate::tests::app_with_text(&patch));
    ui.send(Message::Canvas(CanvasEvent::Select(vec![2])));
    let _ = ui.redraw();
    let (svf, cutoff) = {
        let graph = ui.app().session.controller.graph();
        let (svf, node) = graph
            .nodes()
            .find(|(_, n)| n.descriptor.id == filter::SVF.id)
            .expect("the nested filter");
        (
            svf,
            kudelma_core::ModuleNames::parameter_index(node, "cutoff").expect("cutoff"),
        )
    };
    let surface = {
        let app = ui.app();
        crate::surface::control_target(
            app.session.controller.graph(),
            &app.session.hierarchy,
            2,
            crate::surface::WidgetIndex(0),
            kudelma_canvas::ControlPart::Main,
        )
        .expect("the exposed cutoff")
        .spec
    };
    let whole = ui
        .app()
        .session
        .controller
        .graph()
        .node(svf)
        .unwrap()
        .spec(cutoff)
        .unwrap();
    assert!(surface.max < whole.max, "the surface range is narrower");
    let slider = ids::part(&ids::row(2, ids::Kind::Exposed, "cutoff"), "value");
    let message = ui
        .app()
        // Off the middle: on a log scale, 0.5 is the same frequency over
        // 20 to 20000 Hz as over 200 to 2000 Hz.
        .inspector_slid(&slider, 0.25, kudelma_ui::SlidePhase::Move)
        .expect("the exposed slider routes");
    ui.send(message);
    let stored = ui.app().session.controller.graph().node(svf).unwrap().params[cutoff];
    let shown = surface.denormalize(0.25);
    assert!((stored - shown).abs() < 1e-3, "stored {stored}, the row shows {shown}");
}

/// A whole-number parameter steps one value by key however wide its
/// range: a noise seed spans 1 to 65535,
/// so a step of 1% would skip about 655 seeds (CodeRabbit on #900).
#[test]
fn a_wide_whole_number_slider_steps_one_value_by_key() {
    let mut ui = Ui::open("plucked-string.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let seed = |ui: &Ui| {
        let node = ui
            .app()
            .session
            .controller
            .graph()
            .node(kudelma_core::ModuleId(4))
            .unwrap();
        let index = kudelma_core::ModuleNames::parameter_index(node, "seed").expect("a seed");
        node.params[index]
    };
    let slider = ids::part(&ids::row(4, ids::Kind::Param, "seed"), "value");
    ui.focus(&slider);
    assert_eq!(focused(&ui), Some(slider), "the seed's slider has the focus");
    let before = seed(&ui);
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    assert_eq!(seed(&ui), before + 1.0, "one arrow, one seed");
}

/// Under an open overlay the inspector's rows are covered and act on
/// nothing (ui-layer.md, section 5, rule 24): a screen reader's SetValue
/// on a stale node of a row's field changes no value, under help and
/// under Preferences. A MIDI range field takes the same path, the guard
/// in `App::a11y_panel_action` (CodeRabbit on #900).
#[test]
fn a_covered_rows_field_takes_no_screen_readers_value() {
    /// An overlay's name, and how to open it over a selected module.
    type Open = (&'static str, fn(&mut Ui));
    let opens: [Open; 2] = [
        ("help", |ui| ui.send(Message::ShowHelp)),
        ("Preferences", |ui| {
            let _ = ui.tap(Key::Character(','), Modifiers::platform_shortcut());
        }),
    ];
    let cutoff = |ui: &Ui| {
        ui.app()
            .session
            .controller
            .graph()
            .node(kudelma_core::ModuleId(4))
            .unwrap()
            .params[0]
    };
    for (name, open) in opens {
        let mut ui = Ui::open("subtractive.ron");
        ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
        ui.app_mut().a11y_event(crate::a11y::Event::Activated);
        let _ = ui.redraw();
        let field = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
        let before = cutoff(&ui);
        open(&mut ui);
        let _ = ui.redraw();
        assert!(!ui.app().no_overlay(), "{name} covers the column");
        ui.a11y_set_value(&field, "500");
        let _ = ui.redraw();
        assert_eq!(cutoff(&ui), before, "under {name}, the covered field changed nothing");
    }
}

/// The end of a slider's gesture writes nothing: after two steps, a value
/// set some other way before the group of steps closes, as a MIDI control
/// sets it, is the value left once it closes (CodeRabbit on #900).
#[test]
fn a_sliders_end_keeps_a_value_set_after_its_last_step() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let slider = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    ui.a11y_action(&slider, accesskit::Action::Increment);
    ui.a11y_action(&slider, accesskit::Action::Increment);
    let module = kudelma_core::ModuleId(4);
    ui.app_mut()
        .session
        .controller
        .set_param(module, 0, 1234.0)
        .expect("set as MIDI would");
    let heard = ui.wake_after(std::time::Duration::from_millis(600));
    let cutoff = ui.app().session.controller.graph().node(module).unwrap().params[0];
    assert_eq!(cutoff, 1234.0, "the end wrote no older position");
    assert!(
        heard.iter().any(|m| matches!(m, Message::SliderReleased)),
        "the group closed"
    );
}

/// A screen reader edits a row's value field as it edits any of the
/// runtime's fields: once Enter opens the value box for typing,
/// ReplaceSelectedText on the selected text makes the draft. Only SetValue is the app's, which commits it as one
/// step (section 7, rule 10; CodeRabbit on #900).
#[test]
fn a_readers_replace_selection_on_a_value_field_makes_the_draft() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let _ = ui.redraw();
    let field = ids::part(&ids::row(4, ids::Kind::Param, "cutoff"), "value");
    ui.a11y_action(&field, accesskit::Action::Focus);
    assert_eq!(focused(&ui), Some(field.clone()), "the box has the focus");
    // Enter opens the field in the box's place, all of it selected.
    ui.tap(kudelma_ui_core::Key::Enter, kudelma_ui_core::Modifiers::NONE);
    let _ = ui.redraw();
    ui.a11y_replace_selection(&field, "777");
    let draft = ui.app().session.value_draft.as_ref().map(|d| d.draft.text.clone());
    assert_eq!(draft.as_deref(), Some("777"), "the selected value is replaced");
}

/// Resting the pointer on a row's label shows the label's hover text: its
/// description, and its name where that differs (panels.md, Acceptance
/// criteria: labels and hover text).
#[test]
fn a_row_label_shows_its_hover_text() {
    let mut ui = Ui::open("subtractive.ron");
    let module = first_module(&ui);
    ui.send(Message::Canvas(CanvasEvent::Select(vec![module])));
    let _ = ui.redraw();
    let model = ui.app().inspector_model();
    let Inspector::Module(rows) = &model else {
        panic!("a module's rows")
    };
    let first = rows.params.first().expect("a row");
    let (row, description) = (first.ui.clone(), first.description.clone());
    let label = ids::part(&row, ids::LABEL);
    let at = centre(&mut ui, &label);
    let _ = ui.move_to(at);
    ui.lay_out_panels();
    let (shown, rect) = ui.runtime().hover_text().expect("hover text");
    assert_eq!(shown, &label);
    // What it says: the description, word for word.
    let said: String = (ui.shown_texts(kudelma_ui::Layer::Overlays).into_iter())
        .filter(|(_, at)| rect.contains(at.center()))
        .map(|(text, _)| text)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(said.contains(description.as_ref()), "{said:?} says {description:?}");
}

/// A sub-patch's inspector gives an exposed control its own hover text when
/// it has one: the String model's Ring row says higher notes die sooner,
/// and the Damping row keeps the comb's description.
#[test]
fn an_exposed_rows_hover_text_is_its_own() {
    let mut ui = Ui::open("string-model.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![5])));
    let _ = ui.redraw();
    let crate::inspector::Inspector::SubPatch(sub) = ui.app().inspector_model() else {
        panic!("a sub-patch's inspector");
    };
    let row = |label: &str| {
        sub.params
            .iter()
            .find(|p| p.label == label)
            .unwrap()
            .row
            .description
            .to_string()
    };
    assert!(row("Ring").contains("higher notes die sooner"), "{}", row("Ring"));
    assert!(!row("Damping").contains("higher notes"));
}

/// A number row's value is one control, the value box, with no slider
/// under its label: a continuous parameter's box is a slider to a screen
/// reader. It opens for typing in its own place, so the focus stays on
/// the same part. A digit opens it holding that digit with the caret
/// after it, and Enter opens it holding the value, all of it selected
/// (panel-widgets.md, Inspector).
#[test]
fn the_value_box_is_one_control_and_opens_for_typing() {
    use accesskit::Role;
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let row = ids::row(4, ids::Kind::Param, "cutoff");
    let value = ids::part(&row, "value");
    let tree = ui.a11y_tree();
    assert_eq!(tree.node_by_id(&value).role(), Role::Slider, "the box");
    let sliders = tree
        .parts_under(&row)
        .iter()
        .filter(|part| !tree.node_by_id(part).is_hidden() && tree.node_by_id(part).role() == Role::Slider)
        .count();
    assert_eq!(sliders, 1, "the box is the row's one slider");
    let draft = |ui: &Ui| ui.app().session.value_draft.as_ref().map(|d| d.draft.text.clone());

    // A digit opens it holding the digit, and the next one adds to it.
    ui.focus(&value);
    ui.typewrite("4");
    let _ = ui.redraw();
    assert_eq!(
        ui.runtime().focused_field(),
        Some(&value),
        "the field takes the box's place"
    );
    ui.typewrite("4");
    assert_eq!(draft(&ui).as_deref(), Some("44"), "the caret is after the first digit");
    ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(draft(&ui).is_none(), "Escape drops the draft");
    assert!(ui.runtime().focused_field().is_none(), "the box is back");

    // Enter opens it holding the value; typing replaces all of it.
    ui.focus(&value);
    ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(ui.runtime().focused_field(), Some(&value));
    let held = draft(&ui).expect("the value to type over");
    assert!(
        held.contains("Hz") || held.chars().any(|c| c.is_ascii_digit()),
        "{held}"
    );
    ui.typewrite("7");
    assert_eq!(draft(&ui).as_deref(), Some("7"), "everything was selected");
}

/// A modulation card's on is a switch with no word beside it, named
/// "Modulation on", that Space turns off and on; its × says which source
/// it takes out and is a target of 24 px or more each way (designer,
/// 2026-12-19; visual-system.md, The inspector).
#[test]
fn a_cards_on_is_a_switch_and_its_remove_names_the_source() {
    let mut ui = Ui::open("modulation.ron");
    let filter = 4;
    let (id, _) = ui
        .app()
        .session
        .controller
        .graph()
        .assignments()
        .find(|(_, a)| a.target.0 == filter)
        .expect("an assignment on the filter");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![filter])));
    let _ = ui.redraw();
    let row = ids::row(filter, ids::Kind::Param, "cutoff");
    let card = ids::assignment(&row, id.0);
    let (on, remove) = (ids::part(&card, "on"), ids::part(&card, "remove"));
    let tree = ui.a11y_tree();
    assert_eq!(tree.node_by_id(&on).role(), accesskit::Role::Switch);
    assert_eq!(tree.node_by_id(&on).name(), Some("Modulation on"));
    assert_eq!(tree.node_by_id(&remove).name(), Some("Remove modulation from LFO: Out"));
    let target = ui.runtime().bounds(&remove).expect("the ×'s box");
    assert!(target.width >= 24.0 && target.height >= 24.0, "{target:?}");

    let enabled = |ui: &Ui| ui.app().session.controller.graph().assignment(id).unwrap().enabled;
    assert!(enabled(&ui));
    ui.a11y_action(&on, accesskit::Action::Focus);
    assert_eq!(focused(&ui), Some(on.clone()), "the switch has the focus");
    let heard = ui.tap(Key::Space, Modifiers::NONE);
    assert!(!enabled(&ui), "Space turns it off: {heard:?}");
    let _ = ui.redraw();
    ui.tap(Key::Space, Modifiers::NONE);
    assert!(enabled(&ui), "and on again");
}

/// A card's depth is one value box (visual-system.md, The inspector,
/// Modulation): a slider in percent to a screen reader, typed like a
/// parameter's box, with Enter committing one undo step, a true minus
/// sign reading as a hyphen, and Escape dropping the draft. Its bar sits
/// under it, and the parameter's box shows the sum bar.
#[test]
fn a_cards_depth_is_a_value_box_with_its_bar_under_it() {
    let mut ui = Ui::open("modulation.ron");
    let filter = 4;
    let (id, _) = ui
        .app()
        .session
        .controller
        .graph()
        .assignments()
        .find(|(_, a)| a.target.0 == filter)
        .expect("an assignment on the filter");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![filter])));
    let _ = ui.redraw();
    let row = ids::row(filter, ids::Kind::Param, "cutoff");
    let card = ids::assignment(&row, id.0);
    let depth = ids::part(&card, "depth");
    let tree = ui.a11y_tree();
    assert_eq!(tree.node_by_id(&depth).role(), accesskit::Role::Slider);
    assert_eq!(tree.node_by_id(&depth).name(), Some("Depth"));
    let bar = |ui: &Ui, under: &UiId| ui.runtime().bounds(&ids::part(under, "reach"));
    let shown = ui.runtime().bounds(&depth).expect("the depth box");
    let drawn = bar(&ui, &card).expect("the depth's bar");
    assert!(
        drawn.y >= shown.y + shown.height + crate::style::FOCUS_RING_CLEAR - 0.5,
        "the bar sits under the box, clear of the ring: {shown:?} {drawn:?}"
    );
    assert!(bar(&ui, &row).is_some(), "the parameter's box shows the sum bar");
    let value = ui.runtime().bounds(&ids::part(&row, "value")).expect("the value box");
    assert!(
        (value.x + value.width - (shown.x + shown.width)).abs() < 0.5,
        "one value column: the depth box ends where the value box ends: {value:?} {shown:?}"
    );

    let depth_now = |ui: &Ui| ui.app().session.controller.graph().assignment(id).unwrap().depth;
    let steps = ui.app().session.edits.history.len();
    ui.a11y_action(&depth, accesskit::Action::Focus);
    ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(ui.runtime().focused_field(), Some(&depth), "Enter opens it for typing");
    ui.typewrite("\u{2212}40");
    ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert!((depth_now(&ui) + 0.4).abs() < 1e-6, "{}", depth_now(&ui));
    assert_eq!(ui.app().session.edits.history.len(), steps + 1, "one undo step");
    assert!(ui.app().session.value_draft.is_none());
    let fill = ids::part(&ids::part(&card, "reach"), "fill");
    let drawn = ui.runtime().bounds(&fill).expect("the bar's fill");
    assert!(
        (drawn.width - shown.width * 0.2).abs() <= 1.0,
        "40% of the half: {shown:?} {drawn:?}"
    );
    assert!(
        drawn.x + drawn.width <= shown.x + shown.width / 2.0 + 0.5,
        "a negative depth grows left of the middle: {shown:?} {drawn:?}"
    );

    ui.typewrite("9");
    let _ = ui.redraw();
    assert_eq!(ui.runtime().focused_field(), Some(&depth), "a digit opens it");
    ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(ui.app().session.value_draft.is_none(), "Escape drops the draft");
    assert!((depth_now(&ui) + 0.4).abs() < 1e-6, "and changes nothing");
}

/// A row's pin ends its label line, beside the value box, is named for
/// what it shows where ("Show Cutoff on the panel") whether it is pressed
/// or not, is a target of 24 px or more, and Space presses it in, which
/// puts the parameter on the front panel, and lets it out again
/// (visual-system.md, The inspector, Pins; designer, 2026-12-19).
#[test]
fn a_rows_pin_shows_it_on_the_panel_and_says_when_it_is_pressed() {
    let mut ui = Ui::open("modulation.ron");
    let filter = 4;
    ui.send(Message::Canvas(CanvasEvent::Select(vec![filter])));
    let _ = ui.redraw();
    let row = ids::row(filter, ids::Kind::Param, "cutoff");
    let pin = ids::expose(&row, false);
    let pressed = |ui: &mut Ui| ui.a11y_tree().node_by_id(&pin).toggled();
    assert_eq!(ui.a11y_tree().node_by_id(&pin).name(), Some("Show Cutoff on the panel"));
    assert_eq!(pressed(&mut ui), Some(accesskit::Toggled::False));
    let target = ui.runtime().bounds(&pin).expect("the pin's box");
    assert!(target.width >= 24.0 && target.height >= 24.0, "{target:?}");
    let value = ui.runtime().bounds(&ids::part(&row, "value")).expect("the value box");
    assert!(
        (target.center().y - value.center().y).abs() < 1.0,
        "on the label line: {target:?} {value:?}"
    );
    assert!(target.x >= value.x + value.width, "after the value box");

    let shown = |ui: &Ui| {
        ui.app()
            .session
            .hierarchy
            .exposed_items(kudelma_patch::FRONT_PANEL)
            .count()
    };
    let before = shown(&ui);
    ui.a11y_action(&pin, accesskit::Action::Focus);
    let _ = ui.tap(Key::Space, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(shown(&ui), before + 1, "Space shows it on the panel");
    assert_eq!(pressed(&mut ui), Some(accesskit::Toggled::True));
    assert_eq!(ui.a11y_tree().node_by_id(&pin).name(), Some("Show Cutoff on the panel"));
    let _ = ui.tap(Key::Space, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(shown(&ui), before, "and takes it off");
    assert_eq!(pressed(&mut ui), Some(accesskit::Toggled::False));
}
