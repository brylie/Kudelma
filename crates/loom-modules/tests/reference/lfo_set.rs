//! Reference renders of the lfo set's modules.

use super::*;

/// Reference render for `loom.mod.lfo`: a free triangle at 40 Hz.
#[test]
fn lfo_free() {
    Harness::new(&lfo::LFO)
        .seconds(0.05)
        .param("rate", 40.0)
        .param("shape", 1.0)
        .reference_outputs(&["out", "out90", "phase"])
        .check(reference!("lfo_free"));
}

/// Reference render for `loom.mod.lfo`: a free sine at 40 Hz turned upside
/// down at half size and lifted, Amount −0.5 and Offset 0.5, so the wave
/// outputs run from 0 to 1 and the phase output is unchanged.
#[test]
fn lfo_amount_offset() {
    Harness::new(&lfo::LFO)
        .seconds(0.05)
        .param("rate", 40.0)
        .param("amount", -0.5)
        .param("offset", 0.5)
        .reference_outputs(&["out", "out180", "phase"])
        .check(reference!("lfo_amount_offset"));
}

/// Reference render for `loom.mod.lfo`: a free ramp up at 30 Hz with a
/// reset gate that rises twice, and the four outputs at their offsets.
#[test]
fn lfo_reset() {
    Harness::new(&lfo::LFO)
        .seconds(0.1)
        .param("rate", 30.0)
        .param("shape", 2.0)
        // High from 21 ms to 40 ms and from 60 ms to 80 ms: two rises.
        .input(
            "reset",
            Signal::from_fn(|i| {
                if (1_008..1_920).contains(&i) || (2_880..3_840).contains(&i) {
                    1.0
                } else {
                    0.0
                }
            }),
        )
        .check(reference!("lfo_reset"));
}

/// Reference render for `loom.mod.lfo`: a synced square, two waves per cycle.
#[test]
fn lfo_synced() {
    Harness::new(&lfo::LFO)
        .seconds(0.05)
        .input("phase", Signal::phase(50.0))
        .param("sync", 1.0)
        .param("cycles", 2.0)
        .param("shape", 4.0)
        .reference_outputs(&["out", "out90", "phase"])
        .check(reference!("lfo_synced"));
}
