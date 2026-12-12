//! Reference renders of the dynamics family's modules.

use super::*;

/// Every mode of Dynamics, with its own settings.
#[test]
fn dynamics() {
    for (mode, path) in [
        (0.0, reference!("dynamics_compress")),
        (1.0, reference!("dynamics_limit")),
        (2.0, reference!("dynamics_expand")),
        (3.0, reference!("dynamics_gate")),
        (4.0, reference!("dynamics_duck")),
    ] {
        Harness::new(&dynamics::DYNAMICS)
            .seconds(0.1)
            .input("in", Signal::from_fn(falling_tone))
            .param("mode", mode)
            .param("threshold", -12.0)
            .param("attack", 0.001)
            .param("release", 0.01)
            .check(path);
    }
}

/// Dynamics with a sidechain, RMS detection, level match, and a parallel mix.
#[test]
fn dynamics_sidechain_and_match() {
    Harness::new(&dynamics::DYNAMICS)
        .seconds(0.1)
        .input("in", Signal::from_fn(|frame| (frame as f32 * 0.05).sin()))
        .input("sidechain", Signal::gate(0.02, 0.06))
        .param("detect", 1.0)
        .param("match", 1.0)
        .param("mix", 0.75)
        .param("output", 1.412538)
        .check(reference!("dynamics_sidechain"));
}
