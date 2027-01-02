//! Reference renders of the ui set's modules.

use super::*;
use kudelma_core::{input, output, param};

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

/// Reference render for `core.control.macro`: the knob's value on the output, with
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

/// Reference render for `core.control.xy-pad`: the point at X 0.25, Y 0.75,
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

/// Reference render for `core.control.keyboard`: E held for the whole
/// render, an octave up, so Pitch reads E5 and Velocity the knob's 80%.
#[test]
fn keyboard() {
    let render = Harness::new(&ui::KEYBOARD)
        .param(param!(ui::KEYBOARD, "mode"), 1.0)
        .seconds(0.02)
        .param(param!(ui::KEYBOARD, "key5"), 1.0)
        .param(param!(ui::KEYBOARD, "octave"), 1.0)
        .check(reference!("keyboard"));
    let gate = render.output(output!(ui::KEYBOARD, "gate"));
    assert!(gate.iter().all(|&v| v == 1.0), "E is held throughout");
}

/// Reference render for `core.control.scene`: a new Scene has one scene, so
/// its output rests at the middle of the one step, and a trigger into Next
/// changes nothing. What several scenes do is in `tests/scene.rs`.
#[test]
fn scene() {
    let render = Harness::new(&ui::SCENE)
        .seconds(0.02)
        .input(
            input!(ui::SCENE, "next"),
            Signal::from_fn(|frame| f32::from(frame == 480)),
        )
        .check(reference!("scene"));
    let scene = render.output(output!(ui::SCENE, "scene"));
    assert!(scene.iter().all(|&value| value == 0.5), "the only scene stays");
}
