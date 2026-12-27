//! Tests for the state a phrase picture reads.

use super::*;

/// A state comes back from its words as it went in, the first and the last note
/// of the longest clip included, and words nobody wrote are a phrase at rest.
#[test]
fn a_state_goes_through_its_words() {
    let mut state = PhraseState {
        place: 0.625,
        ..PhraseState::default()
    };
    state.phrase = 7;
    state.next = Some(PhraseNext {
        phrase: 7,
        wait: PhraseWait::Beats(1),
    });
    state.sound(0);
    state.sound(33);
    state.sound(Notes::MAX_NOTES - 1);
    state.sound(Notes::MAX_NOTES);
    let mut words = [0; PhraseState::WORDS];
    state.write(&mut words);
    assert_eq!(PhraseState::read(&words), state);
    let sounding: Vec<usize> = (0..=Notes::MAX_NOTES).filter(|&index| state.sounds(index)).collect();
    assert_eq!(sounding, [0, 33, Notes::MAX_NOTES - 1]);
    assert_eq!(PhraseState::read(&[0; PhraseState::WORDS]), PhraseState::default());
    assert_eq!(PhraseState::read(&[f32::NAN.to_bits()]), PhraseState::default());
}

/// The marked phrase goes through the words with each way to wait, the longest
/// one included.
#[test]
fn a_mark_goes_through_the_words() {
    let waits = [
        PhraseWait::Unknown,
        PhraseWait::Bars(1),
        PhraseWait::Bars(64),
        PhraseWait::Beats(3),
    ];
    for next in waits.map(|wait| Some(PhraseNext { phrase: 0, wait })) {
        let state = PhraseState {
            next,
            ..PhraseState::default()
        };
        let mut words = [0; PhraseState::WORDS];
        state.write(&mut words);
        assert_eq!(PhraseState::read(&words), state);
    }
}

/// Each press has a value of its own, and comes back from it.
#[test]
fn a_press_goes_through_its_value() {
    let ends = [PhrasePress::Previous, PhrasePress::Next];
    let presses = (0..8).map(PhrasePress::Phrase).chain(ends);
    for (at, press) in presses.chain((0..8).map(PhrasePress::Removed)).enumerate() {
        assert_eq!(press.value(8), at as f32 + 1.0);
        assert_eq!(PhrasePress::from_value(press.value(8), 8), Some(press));
    }
    assert_eq!(PhrasePress::last(8), 18.0);
    assert_eq!(PhrasePress::from_value(0.0, 8), None);
}
