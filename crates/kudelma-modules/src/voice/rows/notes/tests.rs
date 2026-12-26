//! Tests for the rows an allocator fills: each voice's note, its starts,
//! and how often a bend may change its name.

use super::super::VOICE_WORDS;
use super::*;
use kudelma_core::VoiceCells;
use kudelma_dsp::voice::{Allocator, Mode, Note};

/// The rate and the block the tests follow at: 250 ms is 24 blocks and a
/// part.
const RATE: f32 = 48_000.0;
const BLOCK: usize = 500;

/// A note of key `key`, in semitones from middle C.
fn note(key: i32) -> Note {
    Note {
        id: NoteId(key as u64),
        pitch: key as f32 * pitch::PER_SEMITONE,
        velocity: 1.0,
        pressure: 0.0,
        timbre: 0.0,
    }
}

/// The voices as the control thread reads them.
fn cells(rows: &NoteRows) -> VoiceCells {
    let mut words = [0; VOICE_WORDS];
    rows.write(&mut words);
    super::super::read(&words)
}

/// Each voice's name, or "" for one with none.
fn names(rows: &NoteRows) -> Vec<String> {
    let cells = cells(rows);
    let name = |cell: &kudelma_core::VoiceCell| cell.pitch.map(kudelma_core::note_text).unwrap_or_default();
    cells.voices().iter().map(name).collect()
}

/// An allocator and its rows after one frame with `keys` pressed in order.
fn pressed(voices: usize, mode: Mode, unison: usize, keys: &[i32]) -> (Allocator, NoteRows) {
    let mut allocator = Allocator::new(voices);
    allocator.configure(voices, mode, unison);
    allocator.begin_frame(None);
    for &key in keys {
        allocator.note_on(note(key));
    }
    let mut rows = NoteRows::default();
    rows.follow(allocator.voices(), BLOCK, RATE);
    (allocator, rows)
}

/// At every number of voices a player sets, with and without unison, each
/// row has the name of its voice's note, and a voice with no note has none.
#[test]
fn each_row_names_its_voices_note() {
    for (voices, unison) in [(1, 1), (4, 1), (8, 2), (8, 4), (16, 3)] {
        let (allocator, rows) = pressed(voices, Mode::Oldest, unison, &[0, 1]);
        let expected: Vec<String> = (allocator.voices().iter())
            .map(|voice| voice.note.map(|note| kudelma_core::note_text(note.pitch)))
            .map(Option::unwrap_or_default)
            .collect();
        assert_eq!(names(&rows), expected, "{voices} voices, unison {unison}");
        let held = allocator.voices().iter().filter(|voice| voice.held).count();
        assert_eq!(cells(&rows).held(), held);
    }
    let (_, rows) = pressed(8, Mode::Oldest, 4, &[0]);
    assert_eq!(names(&rows)[..5], ["C4", "C4", "C4", "C4", ""]);
}

/// In Legato a new key counts as a start, and the return to a held key
/// shows its name at once with no start.
#[test]
fn a_legato_key_starts_and_a_return_does_not() {
    let (mut allocator, mut rows) = pressed(1, Mode::Legato, 1, &[0]);
    let starts = |rows: &NoteRows| cells(rows).cells[0].starts;
    let first = starts(&rows);
    allocator.begin_frame(None);
    allocator.note_on(note(7));
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_eq!((names(&rows), starts(&rows)), (vec!["G4".to_string()], first + 1));
    allocator.begin_frame(None);
    allocator.note_off(NoteId(7));
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_eq!((names(&rows), starts(&rows)), (vec!["C4".to_string()], first + 1));
    assert!(cells(&rows).cells[0].held);
}

/// A voice let go keeps its last name, and a note that starts and ends in
/// one block counts as a start.
#[test]
fn a_released_voice_keeps_its_name() {
    let (mut allocator, _) = pressed(2, Mode::Oldest, 1, &[4]);
    allocator.note_off(NoteId(4));
    let mut rows = NoteRows::default();
    rows.follow(allocator.voices(), BLOCK, RATE);
    let cell = cells(&rows).cells[0];
    assert_eq!((cell.held, cell.starts), (false, 1));
    assert_eq!(names(&rows), ["E4", ""]);
}

/// A bend inside a semitone changes nothing in the read-out. Vibrato over
/// the edge between two semitones changes the name at most every 250 ms, a
/// new note shows its name at once, and the last bend is always shown.
#[test]
fn a_bend_moves_a_name_at_most_every_250_ms() {
    let (mut allocator, mut rows) = pressed(1, Mode::Legato, 1, &[0]);
    let bent = |semitones: f32| Note {
        pitch: semitones * pitch::PER_SEMITONE,
        ..note(0)
    };
    let before = rows.version();
    allocator.update_note(bent(0.4));
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_eq!(rows.version(), before, "inside a semitone");
    // A vibrato of 6 Hz round the edge, for 2 s.
    let blocks = 2 * RATE as usize / BLOCK;
    let mut changed = Vec::new();
    let mut last = names(&rows);
    for block in 0..blocks {
        let seconds = (block * BLOCK) as f32 / RATE;
        allocator.update_note(bent(0.5 + 0.3 * (seconds * 6.0 * std::f32::consts::TAU).sin()));
        rows.follow(allocator.voices(), BLOCK, RATE);
        if names(&rows) != last {
            last = names(&rows);
            changed.push(block * BLOCK);
        }
    }
    assert!(changed.len() >= 4, "it still follows: {changed:?}");
    for pair in changed.windows(2) {
        assert!((pair[1] - pair[0]) as f32 >= NAME_HOLD * RATE, "{changed:?}");
    }
    allocator.begin_frame(None);
    allocator.note_on(note(12));
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_eq!(names(&rows), ["C5"], "a new note does not wait");
    allocator.update_note(Note {
        pitch: 14.0 * pitch::PER_SEMITONE,
        ..note(12)
    });
    for _ in 0..=(NAME_HOLD * RATE) as usize / BLOCK {
        rows.follow(allocator.voices(), BLOCK, RATE);
    }
    assert_eq!(names(&rows), ["D5"], "the last bend shows");
}

/// After a panic every voice is one not used yet, and the version moves on
/// so the screen reads it. A narrower module forgets the voices that go.
#[test]
fn clearing_forgets_every_voice() {
    let (mut allocator, mut rows) = pressed(4, Mode::Oldest, 1, &[0, 4, 7]);
    allocator.configure(2, Mode::Oldest, 1);
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_eq!(names(&rows), ["C4", "E4"]);
    let before = rows.version();
    allocator.reset();
    rows.clear();
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_ne!(rows.version(), before);
    assert_eq!(names(&rows), ["", ""]);
    assert_eq!(cells(&rows).held(), 0);
    allocator.begin_frame(None);
    allocator.note_on(note(0));
    rows.follow(allocator.voices(), BLOCK, RATE);
    assert_eq!(cells(&rows).cells[0].starts, 1, "the first note after it rings");
}
