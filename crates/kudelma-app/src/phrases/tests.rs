//! The phrases of a Phrase Sequencer through the headless `Ui`
//! (phrase-sequencer.md, The tile).

use super::*;
use crate::dock::{editor_id, letter_id};
use crate::ui_test::{Input, Ui};
use kudelma_canvas::CanvasEvent;
use kudelma_core::{Note, Notes, param};
use kudelma_modules::seq::PHRASE_SEQUENCER;
use kudelma_ui_core::{Key, Modifiers, PointerButton, PointerEvent};
use std::sync::Arc;

/// Two Phrase Sequencers, a Note Cycle, and the transport.
const PATCH: &str = r#"Patch(version: 1, modules: [
    PatchModule(id: 1, kind: "core.seq.phrases@1", position: Some((0.0, 0.0))),
    PatchModule(id: 2, kind: "core.seq.note-cycle@1", position: Some((700.0, 0.0))),
    PatchModule(id: 4, kind: "core.clock.transport@1", position: Some((0.0, 520.0))),
])"#;

/// The phrase `at`, whose one note is `at` semitones over middle C.
fn notes(at: usize) -> SlotData {
    let note = Note {
        pitch: at as f32 / 120.0,
        start: 0.0,
        length: 1.0,
        velocity: 0.7,
        chance: 1.0,
    };
    SlotData::Notes(Arc::new(Notes::new(vec![note]).0))
}

/// [`PATCH`] with `count` phrases in module 1, each with its own note and its own
/// length: A is 1 bar long, B 2 bars.
fn with_phrases(count: usize) -> Ui {
    let mut app = crate::tests::app_with_text(PATCH);
    for at in 0..count {
        let (_, node, draw) = app.phrases_of(1).expect("phrases");
        let slot = phrase::slot(&draw, node, at).unwrap();
        let length = phrase::length_index(&draw, node, at).unwrap();
        let data = vec![(ModuleId(1), slot, notes(at))];
        app.session.controller.set_data_all(data).unwrap();
        app.set_param(1, length, (at + 1) as f32);
    }
    app.set_param(1, param!(PHRASE_SEQUENCER, "phrases").index(), count as f32);
    let mut ui = Ui::with_app(app);
    ui.resize(1280.0, 900.0);
    ui.centre_on(1);
    let _ = ui.redraw();
    ui
}

/// Each phrase of `module`: the semitone of its first note, and its bars.
fn phrases(ui: &Ui, module: u32) -> Vec<(Option<i32>, u32)> {
    let (_, node, draw) = ui.app().phrases_of(module).unwrap();
    let first = |at| {
        let clip = phrase::clip(&draw, node, at)?;
        clip.notes().first().map(|note| (note.pitch * 120.0).round() as i32)
    };
    (0..phrase::count(&draw, node))
        .map(|at| (first(at), phrase::bars(&draw, node, at).unwrap()))
        .collect()
}

/// What the letters of module 1 show.
fn letters(ui: &Ui) -> LettersValue {
    let widgets = PHRASE_SEQUENCER.panel.widgets;
    let widget = widgets.iter().position(|w| w.kind == WidgetKind::Letters).unwrap();
    let value = ui.app().session.values.get(1, widget).unwrap();
    value.letters.clone().expect("the letters are filled")
}

/// Presses `part` of the letters of module 1.
fn press(ui: &mut Ui, part: LetterPart) {
    let widgets = PHRASE_SEQUENCER.panel.widgets;
    let widget = widgets.iter().position(|w| w.kind == WidgetKind::Letters).unwrap();
    ui.send(crate::Message::Canvas(CanvasEvent::LetterPressed {
        module: 1,
        widget,
        part,
    }));
    let _ = ui.redraw();
}

/// Sends `message` as the menu of a phrase does.
fn ask(ui: &mut Ui, message: Message) {
    ui.send(crate::Message::Dock(crate::dock::Message::Phrase(message)));
    let _ = ui.redraw();
}

/// The bound names of the lengths that the tile of module 1 shows.
fn lengths_shown(ui: &Ui) -> Vec<&'static str> {
    let tile = ui.app().session.scene.module(1).unwrap();
    let widgets = PHRASE_SEQUENCER.panel.widgets.iter().zip(&tile.panel.widgets);
    widgets
        .filter(|(w, view)| PHRASE_SEQUENCER.phrase_of_length(w.bind()).is_some() && !view.hidden)
        .map(|(w, _)| w.bind())
        .collect()
}

/// Runs the engine for a quarter of a second, and draws what it says.
fn play(ui: &mut Ui) {
    ui.app_mut().run_engine(12_000);
    let now = ui.now();
    ui.app_mut().update_phrases(now);
    ui.app_mut().refresh_values();
    let _ = ui.redraw();
}

/// Runs the engine for `seconds`, and shows it as a live frame does: with no refresh
/// of the values, which only an edit makes.
fn live(ui: &mut Ui, seconds: f32) {
    ui.app_mut().process((seconds * 48_000.0) as usize);
    ui.app_mut().apply(crate::Message::LiveFrame);
}

/// Undoes one step.
fn undo(ui: &mut Ui) {
    ui.send(crate::Message::Undo);
    let _ = ui.redraw();
}

/// "+" adds a copy of the phrase that is edited, as one undo step, edits it, and
/// marks nothing. At eight there is no room for more.
#[test]
fn add_copies_the_edited_phrase() {
    let mut ui = with_phrases(2);
    ui.app_mut().edit_phrase(1, 1);
    press(&mut ui, LetterPart::Add);
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(1), 2), (Some(1), 2)]);
    assert_eq!(letters(&ui).edited, 2);
    assert_eq!(letters(&ui).next, None);
    assert_eq!(lengths_shown(&ui), ["length_c"]);
    undo(&mut ui);
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(1), 2)], "one step");
    assert_eq!(letters(&ui).edited, 1, "the last one that is left");
    for _ in 0..8 {
        press(&mut ui, LetterPart::Add);
    }
    assert_eq!(phrases(&ui, 1).len(), 8);
}

/// "+" goes away at eight phrases. The keys that were on it, and a screen reader's
/// focus, are then on the new letter, and stay on a letter when "+" comes back.
#[test]
fn the_keys_go_to_the_last_letter_when_add_goes() {
    let mut ui = with_phrases(7);
    let widgets = PHRASE_SEQUENCER.panel.widgets;
    let widget = widgets.iter().position(|w| w.kind == WidgetKind::Letters).unwrap();
    ui.send(crate::Message::Canvas(CanvasEvent::SelectByKey(1)));
    ui.app_mut().a11y.request_control(Some((1, widget)));
    let _ = ui.redraw();
    let _ = ui.tap(Key::End, Modifiers::NONE);
    let on = |ui: &mut Ui| {
        let update = ui.a11y_update();
        let node = update.nodes.into_iter().find(|(id, _)| *id == update.focus);
        node.and_then(|(_, node)| node.label().map(str::to_owned))
            .unwrap_or_default()
    };
    assert_eq!(on(&mut ui), "Add a phrase");
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(phrases(&ui, 1).len(), 8);
    assert!(on(&mut ui).starts_with("H, 1 bar,"), "{}", on(&mut ui));
    let names = ui.a11y_update().nodes;
    let add = |(_, node): &(_, accesskit::Node)| node.label() == Some("Add a phrase");
    assert!(!names.iter().any(add), "no button that does nothing");
    ask(&mut ui, Message::Remove(1, 0));
    assert_eq!(phrases(&ui, 1).len(), 7);
    assert!(on(&mut ui).starts_with("G, 1 bar"), "{}", on(&mut ui));
}

/// The list of the dock changes from the Note Cycle to the Phrase Sequencer and
/// back, and the focus stays in the dock (note-editor.md, Acceptance criteria).
#[test]
fn the_list_changes_between_the_two_kinds() {
    let mut ui = with_phrases(2);
    ui.send(crate::Message::Canvas(CanvasEvent::SelectByKey(1)));
    let _ = ui.tap(Key::Enter, Modifiers::platform_shortcut());
    let _ = ui.redraw();
    assert_eq!(ui.app().session.dock.shown, Some(1));
    for (at, tile) in [(1, 2), (0, 1)] {
        ui.focus(&crate::dock::list_id());
        ui.send(crate::Message::Dock(crate::dock::Message::Choose(at)));
        let _ = ui.redraw();
        assert_eq!(ui.app().session.dock.shown, Some(tile));
        assert!(ui.app().dock_has_focus(), "the focus stays in the dock");
    }
}

/// Remove moves the phrases after it up with their lengths, as one undo step, and
/// edits the one that takes its letter, or the last. The only one stays.
#[test]
fn remove_moves_the_rest_up() {
    let mut ui = with_phrases(3);
    let all = phrases(&ui, 1);
    ask(&mut ui, Message::Remove(1, 0));
    assert_eq!(phrases(&ui, 1), all[1..]);
    assert_eq!(letters(&ui).edited, 0);
    undo(&mut ui);
    assert_eq!(phrases(&ui, 1), all, "one step");
    ask(&mut ui, Message::Remove(1, 2));
    assert_eq!(phrases(&ui, 1), all[..2]);
    assert_eq!(letters(&ui).edited, 1);
    ask(&mut ui, Message::Remove(1, 1));
    ask(&mut ui, Message::Remove(1, 0));
    assert_eq!(phrases(&ui, 1), all[..1]);
}

/// A phrase that comes back after a remove is empty, so no old notes hide in the
/// patch.
#[test]
fn a_removed_phrase_leaves_no_notes() {
    let mut ui = with_phrases(2);
    ask(&mut ui, Message::Remove(1, 1));
    let count = param!(PHRASE_SEQUENCER, "phrases").index();
    ui.app_mut().set_param(1, count, 2.0);
    assert_eq!(phrases(&ui, 1)[1].0, None);
}

/// A press on a letter edits it, and is no undo step. Previous and Next leave the
/// edited phrase alone.
#[test]
fn a_press_edits_and_is_no_undo_step() {
    let mut ui = with_phrases(3);
    let before = ui
        .app()
        .session
        .edits
        .history
        .undo_step()
        .map(|step| step.name().to_string());
    press(&mut ui, LetterPart::Phrase(1));
    assert_eq!(letters(&ui).edited, 1);
    assert_eq!(lengths_shown(&ui), ["length_b"]);
    press(&mut ui, LetterPart::Next);
    press(&mut ui, LetterPart::Previous);
    assert_eq!(letters(&ui).edited, 1);
    let by_hand = param!(PHRASE_SEQUENCER, "by_hand").index();
    let node = ui.app().session.controller.graph().node(ModuleId(1)).unwrap();
    assert_eq!(node.params[by_hand], 0.0, "the button is let go");
    let after = ui
        .app()
        .session
        .edits
        .history
        .undo_step()
        .map(|step| step.name().to_string());
    assert_eq!(before, after);
}

/// Copy phrase and Paste phrase take the notes and the length, to another phrase
/// and to a Note Cycle, as one undo step.
#[test]
fn copy_and_paste_a_phrase() {
    let mut ui = with_phrases(3);
    ask(&mut ui, Message::Copy(1, 1));
    ask(&mut ui, Message::Paste(1, 2));
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(1), 2), (Some(1), 2)]);
    undo(&mut ui);
    assert_eq!(phrases(&ui, 1)[2], (Some(2), 3), "one step");
    ask(&mut ui, Message::Copy(1, 2));
    ask(&mut ui, Message::Paste(2, 0));
    assert_eq!(phrases(&ui, 2)[0], (Some(2), 3));
}

/// A paste that was asked for before learn mode or Pick mode began changes no
/// phrase when the clipboard answers after it, and says why.
#[test]
fn a_late_paste_changes_nothing_in_learn_mode() {
    for learning in [false, true] {
        let mut ui = with_phrases(3);
        ask(&mut ui, Message::Copy(1, 1));
        let text = ui.clipboard().expect("the phrase").to_string();
        let before = phrases(&ui, 1);
        if learning {
            ui.send(crate::Message::Learn(crate::learn::Message::Toggle));
        }
        let answer = Message::Pasted {
            at: (1, 2),
            generation: ui.app().generation,
            text: ClipboardText::Text(text),
        };
        ui.send(crate::Message::Dock(crate::dock::Message::Phrase(answer)));
        assert_eq!(phrases(&ui, 1) == before, learning, "learning: {learning}");
        assert_eq!(ui.app().alerts.status() == kudelma_canvas::SAFE_HINT, learning);
    }
}

/// A paste of anything else changes nothing and says so.
#[test]
fn a_paste_of_no_phrase_says_so() {
    let mut ui = with_phrases(1);
    let before = phrases(&ui, 1);
    for text in [
        "hello",
        "Phrase(bars: 2, notes: 4)",
        "Phrase(bars: 2, notes: Curve(points: []))",
    ] {
        ui.set_clipboard(Some(text.to_string()));
        ask(&mut ui, Message::Paste(1, 0));
        assert_eq!(phrases(&ui, 1), before, "{text}");
        assert_eq!(ui.app().alerts.status(), NO_PHRASE);
    }
}

/// Edit phrase opens the editor on that phrase. Its letters are in the title bar,
/// where a press only edits. With one phrase there are none.
#[test]
fn the_editor_shows_the_letters() {
    let mut ui = with_phrases(3);
    ask(&mut ui, Message::Edit(1, 2));
    assert_eq!(ui.app().session.dock.shown, Some(1));
    assert_eq!(letters(&ui).edited, 2);
    let _ = ui.click_at(&letter_id(1));
    let _ = ui.redraw();
    assert_eq!(letters(&ui).edited, 1);
    assert_eq!(letters(&ui).next, None, "it marks nothing");
    assert!(ui.app().dock_title_stops().contains(&letter_id(2)));
    ask(&mut ui, Message::Remove(1, 0));
    ask(&mut ui, Message::Remove(1, 0));
    assert!(!ui.app().dock_title_stops().contains(&letter_id(0)));
    ui.focus(&editor_id());
}

/// The menu of a letter has the four items, and the only phrase cannot be removed.
/// The picture's menu has copy and paste, on a Note Cycle too.
#[test]
fn the_menus_name_the_phrase() {
    let labels = |ui: &Ui, tile, letter: Option<usize>| -> Vec<(String, bool)> {
        let descriptor = ui.app().phrases_of(tile).unwrap().1.descriptor;
        let wanted = |kind: WidgetKind| match letter {
            Some(_) => kind == WidgetKind::Letters,
            None => matches!(kind, WidgetKind::Face { .. }),
        };
        let widget = descriptor.panel.widgets.iter().position(|w| wanted(w.kind)).unwrap();
        let items = ui.app().phrase_menu_items(tile, widget, letter.map(|at| (0, at)));
        items
            .into_iter()
            .map(|item| (item.label, item.message.is_some()))
            .collect()
    };
    let item = |label: &str, works| (label.to_string(), works);
    let ui = with_phrases(2);
    assert_eq!(
        labels(&ui, 1, Some(1)),
        [
            item("Edit phrase B", true),
            item("Copy phrase B", true),
            item("Paste phrase B", true),
            item("Remove phrase B", true),
        ]
    );
    assert_eq!(
        labels(&ui, 2, None),
        [item("Copy phrase", true), item("Paste phrase", true)]
    );
    assert_eq!(labels(&with_phrases(1), 1, Some(0))[3], item("Remove phrase", false));
}

/// A letter says its length, that it plays, and that it is edited. With one phrase
/// nothing says "being edited".
#[test]
fn a_letter_says_its_phrase() {
    let mut ui = with_phrases(2);
    ui.app_mut().edit_phrase(1, 1);
    assert_eq!(letters(&ui).says, ["A, 1 bar, playing", "B, 2 bars, being edited"]);
    assert_eq!(letters(&with_phrases(1)).says, ["A, 1 bar, playing"]);
}

/// Every phrase's Length stands at the same place, in a row that closed up too.
#[test]
fn the_lengths_share_one_place() {
    let mut ui = with_phrases(8);
    let stop = param!(PHRASE_SEQUENCER, "stop_after").index();
    for after in [0.0, 1.0] {
        ui.app_mut().set_param(1, stop, after);
        let _ = ui.redraw();
        let tile = ui.app().session.scene.module(1).unwrap();
        let widgets = PHRASE_SEQUENCER.panel.widgets.iter().zip(&tile.panel.widgets);
        let places: Vec<_> = widgets
            .filter(|(w, _)| PHRASE_SEQUENCER.phrase_of_length(w.bind()).is_some())
            .map(|(_, view)| (view.x, view.y))
            .collect();
        assert_eq!(places.len(), 8);
        assert!(places.iter().all(|place| *place == places[0]), "{places:?}");
    }
}

/// A screen reader meets a toolbar with a button for each part, and the Length of
/// the edited phrase by its full name, as the hover text has it. A click on a
/// letter does what a press does.
#[test]
fn a_screen_reader_meets_the_letters() {
    let mut ui = with_phrases(2);
    play(&mut ui);
    press(&mut ui, LetterPart::Phrase(1));
    play(&mut ui);
    let nodes = ui.a11y_update().nodes;
    let names: Vec<String> = nodes
        .iter()
        .filter_map(|(_, node)| node.label().map(str::to_owned))
        .collect();
    for name in [
        "Phrases",
        "Previous phrase",
        "Next phrase",
        "Add a phrase",
        "Length of phrase B",
    ] {
        assert!(names.iter().any(|found| found == name), "{name}: {names:?}");
    }
    assert!(
        names.iter().any(|name| name.starts_with("B, 2 bars, next")),
        "{names:?}"
    );
    assert!(!names.iter().any(|name| name == "Length of phrase A"));
}

/// A press marks its phrase, and the words say when it comes. They are said once,
/// for a hand only: the change itself is silent.
#[test]
fn a_press_marks_and_is_said_once() {
    let mut ui = with_phrases(2);
    play(&mut ui);
    press(&mut ui, LetterPart::Phrase(1));
    play(&mut ui);
    let shown = letters(&ui);
    assert_eq!((shown.plays, shown.next), (0, Some(1)));
    assert_eq!(shown.words, "B in 1 bar");
    assert_eq!(ui.app().alerts.status(), "B in 1 bar");
    ui.app_mut().alerts.announce("Something else");
    play(&mut ui);
    assert_eq!(ui.app().alerts.status(), "Something else");
    press(&mut ui, LetterPart::Phrase(0));
    play(&mut ui);
    assert_eq!(
        letters(&ui).next,
        None,
        "a press on the one that plays takes the mark away"
    );
}

/// A press that changes the phrase at once, or that marks nothing, leaves nothing to
/// say, so a mark that a cable makes later is silent.
#[test]
fn a_mark_by_a_cable_is_silent() {
    let mut ui = with_phrases(3);
    let change_at = param!(PHRASE_SEQUENCER, "change_at").index();
    ui.app_mut().set_param(1, change_at, 3.0);
    play(&mut ui);
    for letter in [0, 1] {
        press(&mut ui, LetterPart::Phrase(letter));
        play(&mut ui);
        assert_eq!((letters(&ui).plays, letters(&ui).next), (letter, None));
    }
    let asked = |ui: &Ui| ui.app().session.read_out_steps.phrase.values().any(|step| step.asked);
    assert!(!asked(&ui));
}

/// The editor of B stays on B while the phrases take turns, and while another tile
/// is selected.
#[test]
fn the_editor_stays_on_its_phrase() {
    let mut ui = with_phrases(3);
    live(&mut ui, 0.25);
    ask(&mut ui, Message::Edit(1, 1));
    ui.send(crate::Message::Canvas(CanvasEvent::SelectByKey(2)));
    let mut played = Vec::new();
    for _ in 0..3 {
        played.push(letters(&ui).plays);
        press(&mut ui, LetterPart::Next);
        // The longest is 3 bars of 2 s.
        live(&mut ui, 6.0);
        assert_eq!((ui.app().session.dock.shown, letters(&ui).edited), (Some(1), 1));
    }
    played.dedup();
    assert_eq!(played.len(), 3, "the phrase changed: {played:?}");
}

/// Between edits the app draws live frames only. The mark, the words, the green
/// letter, and the picture follow the module on those too.
#[test]
fn the_letters_follow_on_live_frames() {
    let mut ui = with_phrases(2);
    let length = param!(PHRASE_SEQUENCER, "length_a").index();
    ui.app_mut().set_param(1, length, 4.0);
    // A bar is 2 s, at 120 BPM in 4/4.
    live(&mut ui, 0.5);
    press(&mut ui, LetterPart::Next);
    let mut seen: Vec<(usize, Option<usize>, String)> = Vec::new();
    for _ in 0..18 {
        live(&mut ui, 0.5);
        let shown = letters(&ui);
        let now = (shown.plays, shown.next, shown.words);
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    let mark = |words: &str| (0, Some(1), words.to_string());
    let done = (1, None, String::new());
    let all = [
        mark("B in 4 bars"),
        mark("B in 3 bars"),
        mark("B in 2 bars"),
        mark("B in 1 bar"),
        done,
    ];
    assert_eq!(seen, all);
    assert!(letters(&ui).says[1].starts_with("B, 2 bars, playing"));
}

/// In the editor's title bar the letter of the phrase that plays is green, and its
/// name says so. It asks for its own live frames, as the tile can be out of view.
#[test]
fn the_editor_shows_which_phrase_plays() {
    let mut ui = with_phrases(2);
    ask(&mut ui, Message::Edit(1, 1));
    live(&mut ui, 0.25);
    ui.app_mut().session.seen.canvas.controls = Some(Default::default());
    assert!(!ui.app().a_phrase_moves(), "the tile is out of view");
    assert!(ui.app().the_letters_can_turn());
    assert_eq!(
        ui.app().letters_in_the_dock(),
        ["Phrase A, plays", "Phrase B, being edited"]
    );
    let green = |ui: &mut Ui| -> [bool; 2] {
        let _ = ui.redraw();
        let lit = kudelma_style::DARK.roles.light_on;
        let quads = ui.painted_quads(kudelma_ui::Layer::Panels);
        [0, 1].map(|at| {
            let button = ui.box_of(&letter_id(at));
            quads.iter().any(|quad| quad.rect == button && quad.fill == lit)
        })
    };
    let before = green(&mut ui);
    press(&mut ui, LetterPart::Next);
    live(&mut ui, 4.5);
    assert_eq!((before, green(&mut ui)), ([true, false], [false, true]));
    assert_eq!(
        ui.app().letters_in_the_dock(),
        ["Phrase A", "Phrase B, plays, being edited"]
    );
    ui.send(crate::Message::Dock(crate::dock::Message::Close));
    assert!(!ui.app().the_letters_can_turn(), "a closed editor asks for none");
}

/// A right-click on a letter opens the menu of its phrase, and one on the picture
/// of a Note Cycle has copy and paste. An item does its work and closes the menu.
#[test]
fn a_right_click_opens_the_menu_of_a_phrase() {
    let mut ui = with_phrases(2);
    let labels = |ui: &Ui| -> Vec<String> {
        let items = ui.app().parent_menu_model().expect("a menu is open").items;
        items
            .into_iter()
            .map(|item| item.label)
            .filter(|label| label.contains("hrase"))
            .collect()
    };
    let right_click = |ui: &mut Ui, tile: u32, wanted: fn(WidgetKind) -> bool, part: Option<LetterPart>| {
        ui.centre_on(tile);
        let _ = ui.redraw();
        let descriptor = ui.app().phrases_of(tile).unwrap().1.descriptor;
        let widget = descriptor.panel.widgets.iter().position(|w| wanted(w.kind)).unwrap();
        let rect = ui
            .app()
            .session
            .scene
            .module(tile)
            .unwrap()
            .widget_bounds(widget)
            .unwrap();
        let view = kudelma_canvas::LettersView { count: 2, most: 8 };
        let place = part.map_or(rect, |part| view.place(rect, part, crate::canvas::canvas_style()));
        let at = ui.canvas().to_window(place.center());
        ui.move_to(at);
        let button = PointerButton::Right;
        ui.step(&[
            Input::pointer(PointerEvent::Pressed(button)),
            Input::pointer(PointerEvent::Released(button)),
        ]);
        let _ = ui.redraw();
    };
    right_click(&mut ui, 2, |kind| matches!(kind, WidgetKind::Face { .. }), None);
    assert_eq!(labels(&ui), ["Copy phrase", "Paste phrase"]);
    ui.app_mut().overlays.close_tile_menu();
    let letter = Some(LetterPart::Phrase(1));
    right_click(&mut ui, 1, |kind| kind == WidgetKind::Letters, letter);
    let all = ["Edit phrase B", "Copy phrase B", "Paste phrase B", "Remove phrase B"];
    assert_eq!(labels(&ui), all);
    let _ = ui.click_text("Remove phrase B");
    let _ = ui.redraw();
    assert_eq!(phrases(&ui, 1).len(), 1);
    assert!(ui.app().overlays.tile_menu().is_none());
}

/// Next on a tile with one phrase marks nothing, so nothing waits to be said.
#[test]
fn next_with_one_phrase_says_nothing() {
    let mut ui = with_phrases(1);
    live(&mut ui, 0.25);
    press(&mut ui, LetterPart::Next);
    live(&mut ui, 0.25);
    assert!(!ui.app().session.read_out_steps.phrase.values().any(|step| step.asked));
}

/// The mark that opens the notes stands over the picture, where no port is, as the
/// letters are under it. A click on it opens the edited phrase.
#[test]
fn the_mark_over_the_picture_opens_the_edited_phrase() {
    let mut ui = with_phrases(2);
    ask(&mut ui, Message::Edit(1, 1));
    ui.send(crate::Message::Dock(crate::dock::Message::Close));
    ui.centre_on(1);
    let _ = ui.redraw();
    let style = crate::canvas::canvas_style();
    let tile = ui.app().session.scene.module(1).unwrap();
    let face = tile.panel.widgets.iter().position(|w| w.face().is_some()).unwrap();
    let rect = tile.widget_bounds(face).unwrap();
    let mark = tile.panel.widgets[face]
        .face()
        .unwrap()
        .notes_mark_target(rect, style)
        .unwrap();
    assert!(mark.center_y() < rect.y);
    let at = ui.canvas().to_window(mark.center());
    ui.move_to(at);
    ui.press();
    ui.release();
    let _ = ui.redraw();
    assert_eq!((ui.app().session.dock.shown, letters(&ui).edited), (Some(1), 1));
}

/// Presses `key` with no other key held.
fn tap(ui: &mut Ui, key: Key) {
    let _ = ui.tap(key, Modifiers::NONE);
    let _ = ui.redraw();
}

/// The velocity of the first note of phrase `at` of module 1, in percent.
fn velocity(ui: &Ui, at: usize) -> i32 {
    let (_, node, draw) = ui.app().phrases_of(1).unwrap();
    let clip = phrase::clip(&draw, node, at).unwrap();
    (clip.notes()[0].velocity * 100.0).round() as i32
}

/// A value that is being typed is set on the phrase it was typed on, when another
/// one is edited.
#[test]
fn a_typed_value_stays_with_its_phrase() {
    let mut ui = with_phrases(2);
    ask(&mut ui, Message::Edit(1, 0));
    ui.focus(&editor_id());
    tap(&mut ui, Key::Right);
    ui.focus(&crate::dock::notes::fields::Field::Velocity.id());
    tap(&mut ui, Key::Enter);
    let _ = ui.typewrite("20");
    assert_eq!([velocity(&ui, 0), velocity(&ui, 1)], [70, 70], "typing still");
    ui.app_mut().edit_phrase(1, 1);
    assert_eq!([velocity(&ui, 0), velocity(&ui, 1)], [20, 70]);
}

/// An undo that takes the edited phrase away leaves no note selected in the one
/// that is edited then, though it has the same notes. So Delete removes none.
#[test]
fn an_undo_to_another_phrase_selects_nothing() {
    let mut ui = with_phrases(2);
    ask(&mut ui, Message::Edit(1, 1));
    press(&mut ui, LetterPart::Add);
    ui.focus(&editor_id());
    tap(&mut ui, Key::Right);
    tap(&mut ui, Key::Delete);
    assert_eq!(phrases(&ui, 1)[2].0, None, "the note was selected");
    undo(&mut ui);
    tap(&mut ui, Key::Right);
    undo(&mut ui);
    assert_eq!((phrases(&ui, 1).len(), letters(&ui).edited), (2, 1));
    tap(&mut ui, Key::Delete);
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(1), 2)]);
}

/// Remove phrase moves the next one up to the same letter, and its undo moves it
/// back. Neither leaves a note selected in it, so Delete removes none.
#[test]
fn a_removed_phrase_leaves_nothing_selected_in_the_next() {
    let mut ui = with_phrases(3);
    ask(&mut ui, Message::Edit(1, 1));
    ui.focus(&editor_id());
    tap(&mut ui, Key::Right);
    ask(&mut ui, Message::Remove(1, 1));
    ui.focus(&editor_id());
    tap(&mut ui, Key::Delete);
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(2), 3)]);
    tap(&mut ui, Key::Right);
    undo(&mut ui);
    ui.focus(&editor_id());
    tap(&mut ui, Key::Delete);
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(1), 2), (Some(2), 3)]);
}

/// A cut that the clipboard answers after another phrase came into the editor takes
/// nothing out of it, also when its notes are the same.
#[test]
fn a_late_cut_takes_nothing_from_another_phrase() {
    let mut ui = with_phrases(2);
    ask(&mut ui, Message::Copy(1, 0));
    ask(&mut ui, Message::Paste(1, 1));
    ask(&mut ui, Message::Edit(1, 0));
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(0), 1)], "they are alike");
    let app = ui.app_mut();
    let note = |message| crate::Message::Dock(crate::dock::Message::Notes(message));
    for message in [
        crate::dock::notes::Message::Select {
            notes: [0].into(),
            at: Some(0),
            hear: false,
        },
        crate::dock::notes::Message::Copy(true),
    ] {
        let _ = app.send(note(message));
    }
    let _ = app.send(crate::Message::Dock(crate::dock::Message::Phrase(Message::Edit(1, 1))));
    app.answer_write(kudelma_ui::ClipboardWritten::Accepted);
    assert_eq!(phrases(&ui, 1), [(Some(0), 1), (Some(0), 1)]);
    assert_eq!(ui.app().alerts.status(), crate::clipboard_write::CUT_OVERTAKEN);
}
