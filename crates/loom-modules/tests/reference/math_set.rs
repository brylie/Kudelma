//! Reference renders of the math set's modules.

use super::*;
use loom_core::{input, param};

/// Reference render for `loom.math.add`: a phase ramp plus a constant.
#[test]
fn add() {
    Harness::new(&math::ADD)
        .seconds(0.02)
        .input(input!(math::ADD, "a"), Signal::phase(100.0))
        .input(input!(math::ADD, "b"), Signal::constant(0.25))
        .check(reference!("add"));
}

/// Reference render for `loom.math.multiply`: a phase ramp times a constant.
#[test]
fn mul() {
    Harness::new(&math::MUL)
        .seconds(0.02)
        .input(input!(math::MUL, "a"), Signal::phase(100.0))
        .input(input!(math::MUL, "b"), Signal::constant(0.5))
        .check(reference!("mul"));
}

/// Reference render for `loom.math.subtract`: a phase ramp minus a constant.
#[test]
fn sub() {
    Harness::new(&math::SUB)
        .seconds(0.02)
        .input(input!(math::SUB, "a"), Signal::phase(100.0))
        .input(input!(math::SUB, "b"), Signal::constant(0.25))
        .check(reference!("sub"));
}

/// Reference render for `loom.math.divide`: B is 0 for the first 100 frames
/// (output 0), then 2 (halves A).
#[test]
fn div() {
    Harness::new(&math::DIV)
        .seconds(0.02)
        .input(input!(math::DIV, "a"), Signal::phase(100.0))
        .input(
            input!(math::DIV, "b"),
            Signal::from_fn(|frame| if frame < 100 { 0.0 } else { 2.0 }),
        )
        .check(reference!("div"));
}

#[test]
fn constant() {
    Harness::new(&math::CONSTANT)
        .seconds(0.01)
        .param(param!(math::CONSTANT, "value"), 3.0)
        .check(reference!("constant"));
}

/// Reference render for `loom.math.convert`: pitch to Hz on a rising ramp.
#[test]
fn convert() {
    Harness::new(&math::CONVERT)
        .seconds(0.01)
        .input(
            input!(math::CONVERT, "in"),
            Signal::from_fn(|frame| frame as f32 / 480.0 * 0.2 - 0.1),
        )
        .param(param!(math::CONVERT, "mode"), 2.0)
        // Hz values reach hundreds, so one float step differs between maths libraries.
        .tolerance(1e-3)
        .check(reference!("convert"));
}

/// Reference render for `loom.pitch.constant`.
#[test]
fn pitch_constant() {
    Harness::new(&math::PITCH_CONSTANT)
        .seconds(0.01)
        .param(param!(math::PITCH_CONSTANT, "semitones"), 7.0)
        .check(reference!("pitch_constant"));
}

/// Reference renders for `loom.math.function`: one function of each kind on
/// a ramp from -2 to 2, with B fixed where it is used. Results reach a few
/// units, so one float step may differ between maths libraries.
#[test]
fn function() {
    let ramp = || Signal::from_fn(|frame| frame as f32 / 480.0 * 4.0 - 2.0);
    let cases = [
        ("function_power", 0.0, 3.0),
        ("function_logarithm", 3.0, 1.0),
        ("function_round", 4.0, 0.25),
        ("function_sine", 12.0, 1.0),
    ];
    for (name, function, b) in cases {
        let harness = Harness::new(&math::FUNCTION)
            .seconds(0.01)
            .input(input!(math::FUNCTION, "a"), ramp())
            .input(input!(math::FUNCTION, "b"), Signal::constant(b))
            .param(param!(math::FUNCTION, "function"), function)
            .tolerance(1e-5);
        harness.check_reset();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/reference/{name}.wav"));
        harness.check(path);
    }
}

/// Reference render for `loom.math.expression`: a wavefolder formula with a
/// choice in it, on a phase ramp and a slow rise, so the fold, the
/// comparison, and both sides of the choice show. Sine works in double
/// precision, so one float step may differ between maths libraries.
#[test]
fn expression() {
    let formula = "sin(a * pi * (1 + b * 4)) * (a > 0 ? 1 : 0.5)";
    let harness = Harness::new(&math::EXPRESSION)
        .seconds(0.02)
        .input(
            input!(math::EXPRESSION, "a"),
            Signal::from_fn(|frame| frame as f32 / 240.0 % 2.0 - 1.0),
        )
        .input(
            input!(math::EXPRESSION, "b"),
            Signal::from_fn(|frame| frame as f32 / 960.0),
        )
        .data(
            loom_core::data!(math::EXPRESSION, "formula"),
            loom_core::SlotData::Text(std::sync::Arc::from(formula)),
        )
        .tolerance(1e-5);
    harness.check_reset();
    harness.check(reference!("expression"));
}
