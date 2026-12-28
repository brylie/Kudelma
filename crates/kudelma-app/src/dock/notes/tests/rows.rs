//! The rows: those of the patch's tuning, and those of its scale alone
//! (note-editor.md, What it shows, Rows).

use super::{at, click, drag, layout, phrase, undo};
use crate::dock::notes::layout::{HIGHEST, LOWEST};
use crate::dock::notes::rows::Rows;
use crate::dock::rows_id;
use crate::dock::tests::{note, opened, opened_with};
use crate::ui_test::Ui;
use kudelma_core::scale::{BuiltIn, Scale, Tuning};
use kudelma_core::{ModuleId, Note, param};
use kudelma_modules::pitch::SCALE;
use kudelma_theory::snap;
use kudelma_ui::Layer;
use kudelma_ui_core::{Key, Modifiers};

/// A Scale and Tuning module with C major.
const C_MAJOR: &str = r#"PatchModule(id: 5, kind: "core.pitch.scale@1", position: Some((600.0, 420.0)), data: {
    "scales": Pattern(lanes: [Steps(on: [0, 2, 4, 5, 7, 9, 11])]),
}),"#;

/// The notes of C major.
const MAJOR: [usize; 7] = [0, 2, 4, 5, 7, 9, 11];

/// The editor of `notes` in C major, with Rows on Scale by a click on its box.
fn on_scale(notes: Vec<Note>) -> Ui {
    let mut ui = opened_with(C_MAJOR, notes);
    let choice = ui.box_of(&rows_id()).center();
    click(&mut ui, choice);
    assert!(ui.app().session.dock.notes.only_scale);
    ui
}

/// The pitches of the rows from C4 to C5, and whether each is darker.
fn octave(ui: &Ui) -> Vec<(f32, bool)> {
    let rows = ui.app().phrase().unwrap().rows;
    let each = (0..=rows.last()).map(|at| rows.row(at));
    each.filter(|row| (0.0..=12.0).contains(&row.semitone))
        .map(|row| (row.semitone, row.dark))
        .collect()
}

/// In every built-in tuning a pitch and its place turn into each other, on the
/// rows, between them, and past both ends, and the rows rise from the lowest
/// pitch to the highest.
#[test]
fn a_pitch_and_its_place_turn_into_each_other() {
    for built_in in BuiltIn::ALL {
        let tuning = built_in.tuning();
        for scale in [Scale::CHROMATIC, Scale::from_classes(2, &[0, 2, 3])] {
            let rows = Rows::new(&tuning, scale).only(scale, [1.3].into_iter());
            let pitches: Vec<f32> = (0..=rows.last()).map(|at| rows.row(at).semitone).collect();
            assert!(pitches.windows(2).all(|pair| pair[0] < pair[1]), "{built_in:?}");
            assert!(pitches[0] >= LOWEST && pitches[rows.last()] <= HIGHEST, "{built_in:?}");
            for (at, pitch) in pitches.iter().enumerate() {
                assert_eq!(rows.nearest(*pitch), at, "{built_in:?}");
                assert_eq!(rows.semitone(at as f32), *pitch, "{built_in:?}");
            }
            for tenth in -700..=700_i16 {
                let pitch = f32::from(tenth) * 0.1;
                let back = rows.semitone(rows.place(pitch));
                assert!((back - pitch).abs() < 0.01, "{built_in:?}: {pitch}, {back}");
            }
        }
    }
}

/// A tuning with far too many notes, or with one on the whole keyboard, still has
/// rows, and so does a scale with no notes.
#[test]
fn there_are_always_rows() {
    for period in [0.001, 1e12] {
        let tuning = Tuning::equal(64, period).unwrap();
        let last = Rows::new(&tuning, Scale::CHROMATIC).last();
        assert!(last <= 4096, "{period}: {last}");
    }
    let none = Scale::new(0, 0);
    let rows = Rows::new(&Tuning::EQUAL_12, none).only(none, std::iter::empty());
    assert_eq!(rows.last(), 127);
}

/// Without a scale the rows are the twelve notes, the black keys darker. With one
/// the notes outside it are darker, and its root has the white edge.
#[test]
fn every_row_shows_and_those_outside_the_scale_are_darker() {
    let edges = |ui: &mut Ui| {
        let quads = ui.painted_quads(Layer::Panels);
        let wide = crate::style::DOCK.root;
        let marks = quads.iter().filter(|quad| quad.fill == crate::style::TEXT);
        marks.filter(|quad| quad.rect.width == wide).count()
    };
    let mut plain = opened(vec![note(0.0, 0.0, 1.0)]);
    let mut scaled = opened_with(C_MAJOR, vec![note(0.0, 0.0, 1.0)]);
    assert_eq!(octave(&plain).len(), 13);
    assert_eq!(octave(&plain), octave(&scaled), "C major is the white keys");
    assert_eq!(edges(&mut plain), 0);
    assert!(edges(&mut scaled) > 0);
}

/// With Rows on Scale only the scale's rows show, and that of a note outside it,
/// darker. So every note has a row. No note changes.
#[test]
fn every_note_has_a_row_on_the_scale() {
    let notes = vec![note(4.0, 0.0, 1.0), note(6.0, 1.0, 1.0), note(8.4, 2.0, 1.0)];
    let mut ui = on_scale(notes);
    let rows = ui.app().phrase().unwrap().rows;
    assert_eq!(
        octave(&ui),
        [
            (0.0, false),
            (2.0, false),
            (4.0, false),
            (5.0, false),
            (6.0, true),
            (7.0, false),
            (8.0, true),
            (9.0, false),
            (11.0, false),
            (12.0, false)
        ]
    );
    for (pitch, ..) in phrase(&ui) {
        assert!((rows.row(rows.nearest(pitch)).semitone - pitch).abs() <= 0.5);
    }
    assert_eq!(phrase(&ui), [(4.0, 0.0, 1.0), (6.0, 1.0, 1.0), (8.4, 2.0, 1.0)]);
    let choice = ui.box_of(&rows_id()).center();
    click(&mut ui, choice);
    assert_eq!(octave(&ui).len(), 13);
}

/// In G minor the rows are the notes that the shared scale code leaves where
/// they are, as the Pitch Quantiser does, and those that count the octaves are
/// the Gs.
#[test]
fn the_rows_are_those_of_a_scale_with_another_root() {
    let g_minor = C_MAJOR
        .replace("data:", "params: {\"root1\": 7}, data:")
        .replace("[0, 2, 4, 5, 7, 9, 11]", "[0, 2, 3, 5, 7, 9, 10]");
    let mut ui = opened_with(&g_minor, Vec::new());
    let choice = ui.box_of(&rows_id()).center();
    click(&mut ui, choice);
    let rows = ui.app().phrase().unwrap().rows;
    let shown = |only_roots: bool| -> Vec<f32> {
        let each = (0..=rows.last()).map(|at| rows.row(at));
        let each = each.filter(|row| row.root || !only_roots);
        each.map(|row| row.semitone).collect()
    };

    let tables = ui.app().session.controller.graph().scale_tables();
    let (tuning, scale) = (tables.tuning, *tables.view(0).scale);
    assert_eq!(scale.root(), 7);
    let keys = || (LOWEST as i32..=HIGHEST as i32).map(|key| key as f32);
    let stays = |key: &f32| {
        let cents = f64::from(*key) * 100.0;
        snap::nearest(&tuning, scale, cents).is_some_and(|note| note.cents(&tuning) == cents)
    };
    assert_eq!(shown(false), keys().filter(stays).collect::<Vec<_>>());
    let gs = keys().filter(|key| key.rem_euclid(12.0) == 7.0);
    assert_eq!(shown(true), gs.collect::<Vec<_>>());
}

/// Every note drawn on the scale's rows is in the scale.
#[test]
fn a_drawn_note_fits_the_scale() {
    let mut ui = on_scale(Vec::new());
    let layout = layout(&mut ui);
    for row in 0..8_u8 {
        let place = kudelma_ui_core::Point::new(
            layout.x(f32::from(row) + 0.5),
            layout.y(0.0) - (f32::from(row) - 3.0) * layout.row_height,
        );
        click(&mut ui, place);
    }
    let drawn = phrase(&ui);
    assert_eq!(drawn.len(), 8);
    for (pitch, ..) in drawn {
        let class = pitch.rem_euclid(12.0);
        let in_scale = MAJOR.iter().any(|note| (class - *note as f32).abs() < 0.001);
        assert!(in_scale, "{pitch}");
    }
}

/// A drag and the keys move the selected notes by rows, so a chord stays in the
/// scale. A darker row stays until the move ends, and then goes with its note.
#[test]
fn notes_move_by_rows() {
    let chord = || vec![note(0.0, 0.0, 1.0), note(4.0, 0.0, 1.0), note(7.0, 0.0, 1.0)];
    let all = |ui: &mut Ui| {
        let _ = ui.tap(Key::Character('a'), Modifiers::platform_shortcut());
        let _ = ui.hold(Modifiers::NONE);
        let _ = ui.redraw();
    };
    let pitches = |ui: &Ui| phrase(ui).iter().map(|note| note.0).collect::<Vec<_>>();
    let mut ui = on_scale(chord());
    all(&mut ui);
    let from = at(&mut ui, 0.3, 0.0);
    let up = layout(&mut ui).row_height;
    drag(&mut ui, from, kudelma_ui_core::Point::new(from.x, from.y - up));
    assert_eq!(pitches(&ui), [2.0, 5.0, 9.0], "D minor");
    undo(&mut ui);
    all(&mut ui);
    for key in [Key::Enter, Key::Up, Key::Up, Key::Down] {
        let _ = ui.tap(key, Modifiers::NONE);
    }
    assert_eq!(pitches(&ui), [2.0, 5.0, 9.0], "by the keys too");

    let mut ui = on_scale(vec![note(6.0, 0.0, 1.0)]);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    assert!(octave(&ui).contains(&(6.0, true)), "while the keys hold the note");
    let _ = ui.tap(Key::Down, Modifiers::NONE);
    assert_eq!(pitches(&ui), [6.0], "so it can go back");
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    assert!(!octave(&ui).contains(&(6.0, true)));
}

/// A note between two rows comes back to its pitch: no row comes or goes while
/// the keys hold it, or in the middle of a drag.
#[test]
fn a_note_between_two_rows_comes_back() {
    let mut ui = on_scale(vec![note(8.4, 0.0, 1.0), note(0.0, 2.0, 1.0)]);
    let before = octave(&ui);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui)[0].0, 9.8);
    assert_eq!(octave(&ui), before);
    let _ = ui.tap(Key::Down, Modifiers::NONE);
    assert_eq!(phrase(&ui)[0].0, 8.4);
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    assert!(octave(&ui).contains(&(10.0, true)), "its row, once it is let go");

    // A pitch that is typed in the middle of a move has its row at once.
    let mut ui = on_scale(vec![note(0.0, 0.0, 1.0)]);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    super::fields::type_in(&mut ui, crate::dock::notes::fields::Field::Note, "F#4");
    assert_eq!(phrase(&ui)[0].0, 6.0);
    assert!(octave(&ui).contains(&(6.0, true)));
}

/// The rows are those of the patch's tuning, and a note goes from one to the
/// next. A change of the tuning and of the scale changes no stored note.
#[test]
fn the_rows_follow_the_tuning_and_no_note_moves() {
    let mut ui = opened_with(C_MAJOR, vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0)]);
    let before = phrase(&ui);
    let set = |ui: &mut Ui, index: usize, value: f32| {
        let controller = &mut ui.app_mut().session.controller;
        controller.set_param(ModuleId(5), index, value).unwrap();
        let _ = ui.redraw();
    };
    set(&mut ui, param!(SCALE, "root1").index(), 3.0);
    assert_eq!(phrase(&ui), before);
    // 19 equal steps.
    set(&mut ui, param!(SCALE, "tuning").index(), 4.0);
    assert_eq!(phrase(&ui), before);
    assert_eq!(octave(&ui).len(), 20);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.tap(Key::Up, Modifiers::NONE);
    let step = phrase(&ui)[0].0;
    assert!((step - 12.0 / 19.0).abs() < 0.001, "{step}");
}

/// With Rows on Scale the phrase is in view, where all of it fits, and its rows
/// are higher.
#[test]
fn fewer_rows_are_higher_and_show_the_phrase() {
    let notes = vec![note(-7.0, 0.0, 1.0), note(17.0, 1.0, 1.0)];
    let mut ui = opened_with(C_MAJOR, notes.clone());
    let low = layout(&mut ui).row_height;
    ui.app_mut().session.dock.notes.middle = 30.0;
    let choice = ui.box_of(&rows_id()).center();
    click(&mut ui, choice);
    let layout = layout(&mut ui);
    assert!(layout.row_height > low);
    assert!(notes.iter().all(|note| layout.out_of_view(layout.note(note)).is_none()));
}

/// The row of a note outside the scale goes when the note is removed, also after
/// the keys changed its velocity or moved it.
#[test]
fn a_darker_row_goes_with_its_note() {
    for keys in [&[Key::Tab, Key::Up][..], &[Key::Enter, Key::Up, Key::Down][..]] {
        let mut ui = on_scale(vec![note(6.0, 0.0, 1.0)]);
        for key in keys {
            let _ = ui.tap(*key, Modifiers::NONE);
            let _ = ui.redraw();
        }
        if keys[0] == Key::Tab {
            let _ = ui.tap(Key::Tab, Modifiers::SHIFT);
            let _ = ui.hold(Modifiers::NONE);
        }
        let _ = ui.tap(Key::Delete, Modifiers::NONE);
        assert_eq!(phrase(&ui), []);
        assert!(!octave(&ui).contains(&(6.0, true)), "{keys:?}");
    }
}

/// With Rows on Scale each row has a line, and the root's is the stronger one.
#[test]
fn the_rows_of_the_scale_have_lines() {
    let lines = |ui: &mut Ui, colour| {
        let wide = layout(ui).notes.width;
        let quads = ui.painted_quads(Layer::Panels);
        let across = quads
            .iter()
            .filter(|quad| quad.rect.width == wide && quad.rect.height <= 1.0);
        across.filter(|quad| quad.fill == colour).count()
    };
    let grid = kudelma_style::DARK.faces.grid;
    let mut ui = on_scale(vec![note(0.0, 0.0, 1.0)]);
    let scale = lines(&mut ui, grid);
    let roots = lines(&mut ui, crate::style::EDGE);
    let choice = ui.box_of(&rows_id()).center();
    click(&mut ui, choice);
    let all = lines(&mut ui, grid);
    assert!(scale >= 6 && roots >= 1 && all < scale, "{scale}, {roots}, {all}");
}
