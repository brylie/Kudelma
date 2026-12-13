//! Tests for a chain face's words (module-faces.md, The chain form).

use super::*;

/// Notes are named by their nearest semitone, with cents only past 5.
#[test]
fn notes_are_named_by_their_nearest_semitone() {
    assert_eq!(note_name(0), "C4");
    assert_eq!(note_name(700), "G4");
    assert_eq!(note_name(704), "G4");
    assert_eq!(note_name(712), "G4 +12¢");
    assert_eq!(note_name(-100), "B3");
    assert_eq!(note_name(1250), "C#5 -50¢");
}

/// An empty chain says so, and a cleared one says how many it forgot.
#[test]
fn an_empty_chain_says_what_to_do() {
    let words = words(&ChainState::default(), 1);
    assert_eq!(words.readout, "Nothing learned yet");
    assert!(words.picture.empty.is_some());
    let cleared = ChainState {
        cleared: Some(7),
        ..ChainState::default()
    };
    assert_eq!(super::words(&cleared, 1).readout, "Cleared 7 notes");
}

/// Playing, the readout names the note now and its moves out by share.
#[test]
fn playing_names_the_next_notes_by_share() {
    let mut state = ChainState {
        notes: 4,
        now: Some(0),
        ..ChainState::default()
    };
    state.cents[..4].copy_from_slice(&[200, 400, 700, 0]);
    state.counts[0][1] = 2;
    state.counts[0][2] = 1;
    state.counts[0][3] = 1;
    let words = words(&state, 4);
    assert_eq!(words.readout, "D4 → E4 50%, G4 25%, C4 25% · voice 1 of 4");
    assert_eq!(words.picture.dots.len(), 4);
    assert!(words.picture.dots[1].now, "D4 is second lowest");
    assert_eq!(words.picture.corner.as_deref(), Some("not saved"));
}
