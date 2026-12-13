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
