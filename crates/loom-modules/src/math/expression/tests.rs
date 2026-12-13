use super::*;
use loom_core::{SlotData, data, input, output};
use loom_test::{Harness, Signal};
use std::sync::Arc;

/// The formula slot.
const FORMULA: loom_core::DataKey = data!(EXPRESSION, "formula");

/// A harness of the module with `formula` in its slot, or at its default
/// for `None`, and a ramp on A and a constant on B.
fn harness(formula: Option<&str>) -> Harness {
    let harness = Harness::new(&EXPRESSION)
        .frames(480)
        .input(
            input!(EXPRESSION, "a"),
            Signal::from_fn(|frame| frame as f32 / 480.0 - 0.5),
        )
        .input(input!(EXPRESSION, "b"), Signal::constant(0.25));
    match formula {
        Some(text) => harness.data(FORMULA, SlotData::Text(Arc::from(text))),
        None => harness,
    }
}

/// The output of `formula` on the harness's inputs.
fn out(formula: Option<&str>) -> Vec<f32> {
    harness(formula).render().output(output!(EXPRESSION, "out")).to_vec()
}

/// A slot at its default plays `a`, and passes input A unchanged (rule 11).
#[test]
fn the_default_passes_a() {
    let a: Vec<f32> = (0..480).map(|frame| frame as f32 / 480.0 - 0.5).collect();
    assert_eq!(out(None), a);
    assert_eq!(out(Some("a")), a);
}

/// A formula works out on each frame's inputs.
#[test]
fn a_formula_reads_its_inputs() {
    let got = out(Some("a * b + 0.1"));
    for (frame, value) in got.iter().enumerate() {
        let a = frame as f32 / 480.0 - 0.5;
        let want = (f64::from(a) * 0.25 + 0.1) as f32;
        assert!((value - want).abs() < 1e-7, "frame {frame}: {value} against {want}");
    }
    let gate = out(Some("a > 0 and not b"));
    assert!(gate.iter().all(|&value| value == 0.0), "b is 0.25, above 0.2, so true");
}

/// A formula with an error plays 0, a different program from the default
/// (rule 11).
#[test]
fn a_broken_formula_plays_zero() {
    assert!(out(Some("a * q")).iter().all(|&value| value == 0.0));
    assert!(
        out(Some("")).iter().all(|&value| value == 0.0),
        "empty text is an error"
    );
}

/// The output is the same at every block size (hard rule 2).
#[test]
fn the_same_at_every_block_size() {
    harness(Some("sin(a * pi * (1 + b * 4)) + (a > 0 ? b : -b)")).check_block_sizes();
}

/// A read of the panel with `formula` in the slot and `out` on the display.
fn read_with<'a>(data: &'a [SlotData], displays: &'a [f32]) -> PanelRead<'a> {
    PanelRead {
        data,
        displays,
        params: &[],
        tempo: 120.0,
        quarters_per_bar: 4.0,
        inputs_cabled: 0,
        link: None,
    }
}

/// The readout and the spoken line say the formula and the output, or the
/// formula's error with its place (rules 12 and 16).
#[test]
fn the_readout_says_the_formula_and_the_output() {
    let formula = [SlotData::Text(Arc::from("a * b + 0.1"))];
    let read = read_with(&formula, &[0.3]);
    assert_eq!(readout_text(&read), "a * b + 0.1 = 0.30");
    assert_eq!(spoken_line(&read), "Expression: a * b + 0.1. Out 0.30");
    let default = read_with(&[], &[]);
    assert_eq!(readout_text(&default), "a = 0.00");
    let broken = [SlotData::Text(Arc::from("a * q"))];
    let read = read_with(&broken, &[0.0]);
    assert_eq!(readout_text(&read), "Character 5: \"q\" is not an input or a function.");
    assert_eq!(
        spoken_line(&read),
        "Expression: Character 5: \"q\" is not an input or a function."
    );
}
