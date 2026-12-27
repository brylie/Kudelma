//! Tests for a phrase picture's notes, words, and steps.

use super::*;
use crate::faces::tests::one;
use kudelma_core::Note;
use kudelma_modules::seq::NOTE_CYCLE;
use std::time::Duration;

/// 4/4 at 120 BPM.
const FOUR: Tempo = Tempo {
    bpm: 120.0,
    quarters_per_bar: 4.0,
};

/// A Note Cycle that holds `notes`, or its first phrase, with `length` bars.
fn node(notes: Option<Vec<Note>>, length: f32, round: f32) -> Node {
    let (mut controller, id) = one(&NOTE_CYCLE);
    if let Some(notes) = notes {
        let slot = NOTE_CYCLE.data.iter().position(|slot| slot.name == "clip").unwrap();
        let data = SlotData::Notes(Arc::new(Notes::new(notes).0));
        controller.set_data(id, slot, data).unwrap();
    }
    let mut node = controller.graph().node(id).unwrap().clone();
    node.params[NOTE_CYCLE.param_index("length").unwrap()] = length;
    node.params[NOTE_CYCLE.param_index("loop").unwrap()] = round;
    node
}

/// The still face of `node` at `tempo`.
fn still(node: &Node, tempo: Tempo) -> FaceValue {
    value(&NOTE_CYCLE, NOTE_CYCLE.face().unwrap().1, node, tempo)
}

/// The picture of `node` at `tempo`.
fn drawn(node: &Node, tempo: Tempo) -> PhrasePicture {
    match still(node, tempo).picture {
        FacePicture::Phrase(picture) => picture,
        other => panic!("not a phrase picture: {other:?}"),
    }
}

/// A note of `length` beats at `start`, `pitch` semitones from C4.
fn note(start: f32, length: f32, pitch: f32) -> Note {
    Note {
        start,
        length,
        pitch: pitch / SEMITONES,
        velocity: 0.8,
        chance: Note::DEFAULT_CHANCE,
    }
}

/// Each note knows where the next one at its pitch starts, whatever the order the
/// notes are stored in. -0 is the pitch 0.
#[test]
fn a_note_knows_the_next_at_its_pitch() {
    let notes = vec![
        note(6.0, 1.0, 0.0),
        note(0.0, 1.0, 0.0),
        note(1.0, 1.0, 7.0),
        note(2.0, 1.0, -0.0),
    ];
    let picture = drawn(&node(Some(notes), 2.0, 1.0), FOUR);
    let next: Vec<_> = picture.notes.iter().map(|note| note.next).collect();
    assert_eq!(next, [None, Some(0.25), None, Some(0.75)]);
}

/// The line says the length, the notes, and what Loop does. With no note that can
/// sound, the line and the picture say why.
#[test]
fn the_line_says_the_phrase_and_the_loop() {
    assert_eq!(
        still(&node(None, 2.0, 1.0), FOUR).line,
        "Note Cycle. 2 bars, 9 notes. Loops."
    );
    let one = node(Some(vec![note(0.0, 1.0, 0.0)]), 1.0, 0.0);
    assert_eq!(still(&one, FOUR).line, "Note Cycle. 1 bar, 1 note. Plays once.");
    let none = node(Some(Vec::new()), 2.0, 1.0);
    assert_eq!(still(&none, FOUR).line, "Note Cycle. 2 bars, no notes. Loops.");
    assert_eq!(drawn(&none, FOUR).empty, "No notes");
    let past = node(Some(vec![note(8.0, 1.0, 0.0)]), 2.0, 1.0);
    assert_eq!(
        still(&past, FOUR).line,
        "Note Cycle. 2 bars, no notes. All notes are past the end. Loops."
    );
    assert_eq!(drawn(&past, FOUR).empty, "All notes are past the end");
    assert_eq!(drawn(&one, FOUR).empty, "");
}

/// The notes fit the height: the lowest at 0, the highest at 1, each with its
/// name. One pitch stands in the middle with one name.
#[test]
fn the_height_fits_the_notes() {
    let two = drawn(
        &node(Some(vec![note(0.0, 1.0, -12.0), note(1.0, 1.0, 9.0)]), 1.0, 1.0),
        FOUR,
    );
    assert_eq!(two.names, ["A4", "C3"]);
    assert_eq!([two.notes[0].y, two.notes[1].y], [0.0, 1.0]);
    assert!((two.semitones - 21.0).abs() < 1e-3);
    let one = drawn(&node(Some(vec![note(0.0, 1.0, 0.0)]), 1.0, 1.0), FOUR);
    assert_eq!((one.names, one.notes[0].y), (["C4".to_string(), String::new()], 0.5));
}

/// A note past the end is not drawn and not counted, one that crosses the end
/// is cut there, and a shorter bar moves the end.
#[test]
fn the_picture_ends_with_the_phrase() {
    let notes = vec![note(0.0, 1.0, 0.0), note(3.0, 2.0, 2.0), note(4.0, 1.0, 4.0)];
    let clip = node(Some(notes), 1.0, 1.0);
    let four = drawn(&clip, FOUR);
    assert_eq!(four.notes.len(), 2);
    assert_eq!((four.notes[1].from, four.notes[1].to), (0.75, 1.0));
    let three = Tempo {
        quarters_per_bar: 3.0,
        ..FOUR
    };
    assert_eq!(drawn(&clip, three).notes.len(), 1);
}

/// The live marks name the notes that sound by their place in the picture, and
/// the live words say the bar and how many sound.
#[test]
fn the_live_part_says_where_it_is_and_what_sounds() {
    let still = still(&node(None, 2.0, 1.0), FOUR);
    let mut state = PhraseState::default();
    assert_eq!(live_words(&still.picture, &state), "In bar 1, silent.");
    state.place = 4.0;
    state.sound(4);
    assert_eq!(live_words(&still.picture, &state), "In bar 2, 1 note sounds.");
    state.sound(5);
    assert_eq!(live_words(&still.picture, &state), "In bar 2, 2 notes sound.");
    let live = live(&still, &state);
    assert_eq!((live.place, live.sounding), (0.5, vec![4, 5]));
    // A modulated Length can go past the length that was set.
    state.place = 9.0;
    assert!(live_words(&still.picture, &state).starts_with("In bar 3"));
    assert_eq!(super::live(&still, &state).place, 1.0);
}

/// With reduced motion the picture steps every 250 ms and asks for one more
/// frame while it is behind; without, it shows every read. The line and the lit
/// notes step together, as one read.
#[test]
fn reduced_motion_steps_the_picture() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let state = |place| {
        let mut state = PhraseState::default();
        state.place = place;
        state.sound((place * 10.0).round() as usize);
        state
    };
    let mut step = PhraseStep::default();
    assert_eq!(step.take(state(0.1), true, at(0)).place, 0.1);
    assert_eq!(step.take(state(0.2), true, at(100)), state(0.1));
    assert!(step.behind);
    assert_eq!(step.take(state(0.3), true, at(250)), state(0.3));
    assert!(!step.behind);
    assert_eq!(step.take(state(0.4), false, at(260)).place, 0.4);
}
