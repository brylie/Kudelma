//! Reference renders of the math family's modules.

use super::*;

/// Reference render for `loom.math.add`: a phase ramp plus a constant.
#[test]
fn add() {
    Harness::new(&math::ADD)
        .seconds(0.02)
        .input("a", Signal::phase(100.0))
        .input("b", Signal::constant(0.25))
        .check(reference!("add"));
}

/// Reference render for `loom.math.multiply`: a phase ramp times a constant.
#[test]
fn mul() {
    Harness::new(&math::MUL)
        .seconds(0.02)
        .input("a", Signal::phase(100.0))
        .input("b", Signal::constant(0.5))
        .check(reference!("mul"));
}

/// Reference render for `loom.math.subtract`: a phase ramp minus a constant.
#[test]
fn sub() {
    Harness::new(&math::SUB)
        .seconds(0.02)
        .input("a", Signal::phase(100.0))
        .input("b", Signal::constant(0.25))
        .check(reference!("sub"));
}

/// Reference render for `loom.math.divide`: B is 0 for the first 100 frames
/// (output 0), then 2 (halves A).
#[test]
fn div() {
    Harness::new(&math::DIV)
        .seconds(0.02)
        .input("a", Signal::phase(100.0))
        .input("b", Signal::from_fn(|frame| if frame < 100 { 0.0 } else { 2.0 }))
        .check(reference!("div"));
}

#[test]
fn constant() {
    Harness::new(&math::CONSTANT)
        .seconds(0.01)
        .param("value", 3.0)
        .check(reference!("constant"));
}

/// Reference render for `loom.math.convert`: pitch to Hz on a rising ramp.
#[test]
fn convert() {
    Harness::new(&math::CONVERT)
        .seconds(0.01)
        .input("in", Signal::from_fn(|frame| frame as f32 / 480.0 * 0.2 - 0.1))
        .param("mode", 2.0)
        // Hz values reach hundreds, so one float step differs between maths libraries.
        .tolerance(1e-3)
        .check(reference!("convert"));
}

/// Reference render for `loom.pitch.constant`.
#[test]
fn pitch_constant() {
    Harness::new(&math::PITCH_CONSTANT)
        .seconds(0.01)
        .param("semitones", 7.0)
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
            .input("a", ramp())
            .input("b", Signal::constant(b))
            .param("function", function)
            .tolerance(1e-5);
        harness.check_reset();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/reference/{name}.wav"));
        harness.check(path);
    }
}
