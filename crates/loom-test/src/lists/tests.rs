use super::{count, join};

const A: &[u8] = &[1, 2];
const EMPTY: &[u8] = &[];
const B: &[u8] = &[3];
const PARTS: &[&[u8]] = &[EMPTY, A, EMPTY, B];

/// `count` adds up every part, empty ones included.
#[test]
fn count_adds_every_part() {
    assert_eq!(count(PARTS), 3);
    assert_eq!(count::<u8>(&[]), 0);
}

/// `join` keeps the parts' order and each part's own order, and skips empty
/// parts, also at the start.
#[test]
fn join_keeps_the_order() {
    const JOINED: [u8; count(PARTS)] = join(PARTS);
    assert_eq!(JOINED, [1, 2, 3]);
}

/// A wrong length is caught, not filled with copies.
#[test]
#[should_panic(expected = "N is not the count")]
fn join_refuses_a_wrong_length() {
    let _: [u8; 2] = join(PARTS);
}
