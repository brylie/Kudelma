//! Tests for the read-out of stored values.

use super::*;

/// What is written reads back: nothing, a few values, and a full store.
#[test]
fn stored_values_read_back_as_written() {
    for count in [0, 5, MAX_STORED] {
        let values: Vec<f32> = (0..count).map(|n| n as f32 * 0.25 - 1.0).collect();
        let mut words = [u32::MAX; StoredValues::WORDS];
        StoredValues::write(values.iter().copied(), &mut words);
        assert_eq!(StoredValues::read(&words).values(), values);
    }
}

/// A value that no bar can show reads as 0, and words that are not a
/// read-out give what there is.
#[test]
fn odd_values_and_words_stay_in_range() {
    let mut words = [0; StoredValues::WORDS];
    StoredValues::write([f32::NAN, f32::INFINITY, 0.5].into_iter(), &mut words);
    assert_eq!(StoredValues::read(&words).values(), [0.0, 0.0, 0.5]);
    assert!(StoredValues::read(&[]).values().is_empty());
    assert_eq!(StoredValues::read(&[9, 1.0_f32.to_bits()]).values(), [1.0]);
}
