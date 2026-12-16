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
