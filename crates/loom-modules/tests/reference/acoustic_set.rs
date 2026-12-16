//! Reference renders of the acoustic set's modules.

use super::*;
use loom_core::{input, param};

/// Reference render for `loom.acoustic.bars-and-bells`: a vibraphone struck
/// twice, the second time higher and softer, with Let ring off.
#[test]
fn bars_and_bells() {
    Harness::new(&acoustic::BARS_AND_BELLS)
        .seconds(0.25)
        .input(
            input!(acoustic::BARS_AND_BELLS, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 4000))),
        )
        .input(
            input!(acoustic::BARS_AND_BELLS, "pitch"),
            Signal::from_fn(|frame| if frame < 6000 { 0.0 } else { 0.07 }),
        )
        .input(
            input!(acoustic::BARS_AND_BELLS, "velocity"),
            Signal::from_fn(|frame| if frame < 6000 { 1.0 } else { 0.5 }),
        )
        .param(param!(acoustic::BARS_AND_BELLS, "instrument"), 2.0)
        .param(param!(acoustic::BARS_AND_BELLS, "let_ring"), 0.0)
        .check(reference!("bars_and_bells"));
}

/// Reference render for `loom.acoustic.plucked-string`: a koto plucked, bent up
/// while it rings as a hand presses the string, and plucked again softer, with
/// Let ring off.
#[test]
fn plucked_string() {
    Harness::new(&acoustic::PLUCKED_STRING)
        .seconds(0.25)
        .input(
            input!(acoustic::PLUCKED_STRING, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 4800))),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "pitch"),
            Signal::from_fn(|frame| ((frame as f32 - 1500.0) / 1500.0).clamp(0.0, 1.0) / 60.0),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "velocity"),
            Signal::from_fn(|frame| if frame < 6000 { 1.0 } else { 0.5 }),
        )
        .param(param!(acoustic::PLUCKED_STRING, "instrument"), 4.0)
        .param(param!(acoustic::PLUCKED_STRING, "let_ring"), 0.0)
        .check(reference!("plucked_string"));
}

/// Reference render for `loom.acoustic.drum`: a snare drum struck hard on its
/// usual note, tuned up while it rings, and struck again softer.
#[test]
fn drum() {
    Harness::new(&acoustic::DRUM)
        .seconds(0.25)
        .input(
            input!(acoustic::DRUM, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 2400))),
        )
        .input(
            input!(acoustic::DRUM, "pitch"),
            Signal::from_fn(|frame| ((frame as f32 - 1500.0) / 1500.0).clamp(0.0, 1.0) / 60.0 - 0.05),
        )
        .input(
            input!(acoustic::DRUM, "velocity"),
            Signal::from_fn(|frame| if frame < 6000 { 1.0 } else { 0.5 }),
        )
        .param(param!(acoustic::DRUM, "instrument"), 3.0)
        .check(reference!("drum"));
}
