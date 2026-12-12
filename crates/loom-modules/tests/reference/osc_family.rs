//! Reference renders of the osc family's modules.

use super::*;

#[test]
fn sine() {
    Harness::new(&osc::SINE)
        .seconds(0.05)
        .input("phase", Signal::phase(440.0))
        .check(reference!("sine"));
}

#[test]
fn saw() {
    Harness::new(&osc::SAW)
        .seconds(0.05)
        .input("phase", Signal::phase(220.0))
        .check(reference!("saw"));
}

/// Reference render for `loom.osc.pulse`.
#[test]
fn pulse() {
    Harness::new(&osc::PULSE)
        .seconds(0.05)
        .input("phase", Signal::phase(220.0))
        .param("width", 0.25)
        .check(reference!("pulse"));
}

/// Reference render for `loom.osc.triangle`.
#[test]
fn triangle() {
    Harness::new(&osc::TRIANGLE)
        .seconds(0.05)
        .input("phase", Signal::phase(220.0))
        .check(reference!("triangle"));
}

/// Reference renders for the four oscillators with no phase cable: each
/// runs its own phase from a gliding pitch and its tune and octave knobs
/// (`docs/design/oscillators.md`, rule 1).
#[test]
fn oscillators_at_pitch() {
    for (descriptor, name) in [
        (&osc::SINE, reference!("sine_at_pitch")),
        (&osc::SAW, reference!("saw_at_pitch")),
        (&osc::PULSE, reference!("pulse_at_pitch")),
        (&osc::TRIANGLE, reference!("triangle_at_pitch")),
    ] {
        Harness::new(descriptor)
            .seconds(0.05)
            // A fifth below middle C, gliding up two octaves.
            .input(
                "pitch",
                Signal::from_fn(|frame| -7.0 / 120.0 + frame as f32 / 2_400.0 * 0.2),
            )
            .param("tune", 5.0)
            .param("octave", -1.0)
            .check(name);
    }
}

/// Reference renders for the four oscillators with phase modulation: an
/// octave below middle C on the own phase, with `phase_mod` a sine of 0.5 cycle
/// at the same pitch. Its peak speed is more than the pitch, so the read
/// runs backward for part of each cycle (`docs/design/oscillators.md`,
/// Phase modulation).
#[test]
fn oscillators_with_pm() {
    let hz = 261.625_57 / 2.0;
    for (descriptor, name) in [
        (&osc::SINE, reference!("sine_with_pm")),
        (&osc::SAW, reference!("saw_with_pm")),
        (&osc::PULSE, reference!("pulse_with_pm")),
        (&osc::TRIANGLE, reference!("triangle_with_pm")),
    ] {
        Harness::new(descriptor)
            .seconds(0.05)
            .input("pitch", Signal::constant(-0.1))
            .input(
                "phase_mod",
                Signal::from_fn(move |frame| 0.5 * (std::f32::consts::TAU * hz * frame as f32 / 48_000.0).sin()),
            )
            .check(name);
    }
}

#[test]
fn noise() {
    Harness::new(&osc::NOISE)
        .seconds(0.05)
        .param("seed", 7.0)
        .check(reference!("noise"));
}

/// Reference render for `loom.osc.noise` in pink.
#[test]
fn noise_pink() {
    Harness::new(&osc::NOISE)
        .seconds(0.05)
        .param("seed", 7.0)
        .param("colour", 1.0)
        .check(reference!("noise_pink"));
}

/// Reference render for `loom.osc.noise` in brown.
#[test]
fn noise_brown() {
    Harness::new(&osc::NOISE)
        .seconds(0.05)
        .param("seed", 7.0)
        .param("colour", 2.0)
        .check(reference!("noise_brown"));
}
