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
