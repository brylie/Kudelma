//! Tests for the counted Markov chain against its theory: chances are the
//! counts over the row total, and an even `u` gives each move its share.

use super::*;

/// A chain with the moves `0 -> 1` three times and `0 -> 3` once.
fn three_to_one() -> Chain {
    let mut chain = Chain::default();
    for _ in 0..3 {
        chain.add(0, 1);
    }
    chain.add(0, 3);
    chain
}

/// Sweeping `u` evenly over 0 to 1 picks each move in proportion to its
/// count: the maximum-likelihood chance (Anderson and Goodman, 1957).
#[test]
fn an_even_sweep_gives_each_move_its_share() {
    let chain = three_to_one();
    let steps = 1000;
    let mut picks = [0u32; MAX_STATES];
    for i in 0..steps {
        let u = (i as f32 + 0.5) / steps as f32;
        picks[chain.pick(0, u).unwrap()] += 1;
    }
    assert_eq!(picks[1], 750);
    assert_eq!(picks[3], 250);
    assert_eq!(picks.iter().sum::<u32>(), steps);
}

/// A row with one move always takes it, at every `u`.
#[test]
fn a_single_move_is_always_taken() {
    let mut chain = Chain::default();
    chain.add(2, 5);
    for u in [0.0, 0.25, 0.999, 1.0] {
        assert_eq!(chain.pick(2, u), Some(5));
    }
}

/// A row with no moves gives no pick.
#[test]
fn an_empty_row_has_no_pick() {
    assert_eq!(Chain::default().pick(0, 0.5), None);
    assert_eq!(three_to_one().pick(1, 0.5), None);
}

/// The ends of `u` take the first and the last move, and NaN or a value
/// outside 0 to 1 is held to an end, never past the row.
#[test]
fn the_ends_and_bad_values_stay_in_the_row() {
    let chain = three_to_one();
    assert_eq!(chain.pick(0, 0.0), Some(1));
    assert_eq!(chain.pick(0, 1.0), Some(3));
    assert_eq!(chain.pick(0, 7.0), Some(3));
    assert_eq!(chain.pick(0, -1.0), Some(1));
    assert_eq!(chain.pick(0, f32::NAN), Some(1));
}

/// Counts stop at the top instead of wrapping to zero.
#[test]
fn counts_saturate() {
    let mut chain = Chain::default();
    for _ in 0..70_000 {
        chain.add(0, 0);
    }
    assert_eq!(chain.count(0, 0), u16::MAX);
}

/// States past the table are ignored, the totals add up, and clear forgets.
#[test]
fn totals_out_of_range_and_clear() {
    let mut chain = three_to_one();
    chain.add(MAX_STATES, 0);
    chain.add(0, MAX_STATES);
    assert_eq!(chain.count(MAX_STATES, 0), 0);
    assert_eq!(chain.pick(MAX_STATES, 0.5), None);
    assert_eq!(chain.row_total(0), 4);
    assert_eq!(chain.moves(), 4);
    chain.clear();
    assert_eq!(chain, Chain::default());
}
