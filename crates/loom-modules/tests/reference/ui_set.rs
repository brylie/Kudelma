//! Reference renders of the ui set's modules.

use super::*;
use loom_core::{output, param};

#[test]
fn button() {
    // The gate is the `on` parameter, held for the whole render.
    let render = Harness::new(&ui::BUTTON)
        .seconds(0.02)
        .param(param!(ui::BUTTON, "on"), 1.0)
        .check(reference!("button"));
    assert!(
        render
            .output(output!(ui::BUTTON, "gate"))
            .iter()
            .all(|&sample| sample == 1.0)
    );
}

/// Reference render for `loom.control.macro`: the knob's value on the output, with
/// no glide from its first frame.
#[test]
fn macro_value() {
    let render = Harness::new(&ui::MACRO)
        .seconds(0.02)
        .param(param!(ui::MACRO, "value"), 0.6)
        .check(reference!("macro"));
    assert!(
        render
            .output(output!(ui::MACRO, "out"))
            .iter()
            .all(|&value| value == 0.6)
    );
}

/// Reference render for `loom.control.xy-pad`: the point at X 0.25, Y 0.75,
/// so all six outputs differ; with no glide from its first frame.
#[test]
fn xy_pad() {
    let render = Harness::new(&ui::XY_PAD)
        .seconds(0.02)
        .param(param!(ui::XY_PAD, "x"), 0.25)
        .param(param!(ui::XY_PAD, "y"), 0.75)
        .check(reference!("xy_pad"));
    let top_left = render.output(output!(ui::XY_PAD, "top_left"));
    assert!(top_left.iter().all(|&v| (v - 0.75).abs() < 1e-6), "sqrt(0.75 x 0.75)");
}
