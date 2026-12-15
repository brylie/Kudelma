//! Tests for the line-up readout's words.

use super::*;
use crate::seq::lanes::LANES;
use loom_core::param_index;

/// The panel's values at their defaults, with `set` applied, read with the
/// `cycle` display at `cycle` and `cabled` saying whether `phase` has a
/// cable.
fn words(set: &[(usize, f32)], cycle: f32, cabled: bool) -> (String, String) {
    let mut params: Vec<f32> = LANES.params.iter().map(|p| p.default).collect();
    for &(index, value) in set {
        params[index] = value;
    }
    let mut displays = vec![0.0; LANES.displays.len()];
    displays[Lanes::CYCLE_DISPLAY] = cycle;
    let read = PanelRead {
        displays: &displays,
        params: &params,
        tempo: 120.0,
        quarters_per_bar: 4.0,
        inputs_cabled: if cabled { 1 << Lanes::PHASE_IN } else { 0 },
        link: None,
        data: &[],
    };
    (line_up_text(&read), place_text(&read))
}

/// Rows of 16, 5, 7, and 12 steps at ×1 with 16 steps to a bar line up
/// after lcm(16, 5, 7, 12) = 1680 steps, 105 bars; a quarter of the way
/// through is bar 27 (p2-modules.md, The line-up readout).
#[test]
fn the_readout_says_when_the_rows_line_up_in_bars() {
    let set = [
        (param_index!(LANES, "steps1"), 16.0),
        (param_index!(LANES, "steps2"), 5.0),
        (param_index!(LANES, "steps3"), 7.0),
        (param_index!(LANES, "steps4"), 12.0),
        (param_index!(LANES, "division"), 16.0),
    ];
    let (line, place) = words(&set, 0.25, false);
    assert_eq!(line, "All rows line up again after 105 bars");
    assert_eq!(place, "Bar 27 of 105");
}

/// One bar is "1 bar", and the first place is bar 1.
#[test]
fn one_bar_is_said_in_the_singular() {
    let set = [
        (param_index!(LANES, "steps1"), 16.0),
        (param_index!(LANES, "steps2"), 16.0),
        (param_index!(LANES, "steps3"), 16.0),
        (param_index!(LANES, "steps4"), 16.0),
        (param_index!(LANES, "division"), 16.0),
    ];
    assert_eq!(
        words(&set, 0.0, false),
        (
            "All rows line up again after 1 bar".to_string(),
            "Bar 1 of 1".to_string()
        )
    );
}

/// Clock mode counts clocks, Select mode says the rows follow Select and
/// shows no place, and a cable in `phase` counts its cycles in any mode.
#[test]
fn each_source_counts_in_its_own_unit() {
    let read = param_index!(LANES, "read");
    let lengths = [
        (param_index!(LANES, "steps1"), 4.0),
        (param_index!(LANES, "steps2"), 4.0),
        (param_index!(LANES, "steps3"), 4.0),
        (param_index!(LANES, "steps4"), 4.0),
        (param_index!(LANES, "division"), 4.0),
    ];
    let with = |mode: f32| {
        let mut set = lengths.to_vec();
        set.push((read, mode));
        set
    };
    assert_eq!(words(&with(1.0), 0.5, false).0, "All rows line up again after 4 clocks");
    assert_eq!(words(&with(1.0), 0.5, false).1, "Clock 3 of 4");
    assert_eq!(
        words(&with(2.0), 0.5, false),
        ("Rows follow Select".to_string(), String::new())
    );
    assert_eq!(words(&with(2.0), 0.5, true).0, "All rows line up again after 1 cycle");
}

/// Past 999 bars the readout says so and shows no place.
#[test]
fn a_cycle_past_999_bars_is_said_as_more() {
    let set = [
        (param_index!(LANES, "steps1"), 61.0),
        (param_index!(LANES, "steps2"), 59.0),
        (param_index!(LANES, "steps3"), 53.0),
        (param_index!(LANES, "steps4"), 47.0),
        (param_index!(LANES, "division"), 1.0),
    ];
    assert_eq!(
        words(&set, 0.5, false),
        ("More than 999 bars".to_string(), String::new())
    );
}

/// Counts are whole, or with ½, ⅓, or ¼, else to one decimal.
#[test]
fn counts_are_written_with_simple_fractions() {
    assert_eq!(count_text(24.0), "24");
    assert_eq!(count_text(2.5), "2½");
    assert_eq!(count_text(1.0 / 3.0), "⅓");
    assert_eq!(count_text(3.25), "3¼");
    assert_eq!(count_text(1.4), "1.4");
}
