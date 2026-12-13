//! Reference renders of the phys set's modules.

use super::*;
use loom_core::{input, param};

/// Reference render for `loom.phys.bounce`: one drop, six bounces that come
/// faster, then rest. Exact arithmetic only, so every platform gives the same
/// bits (living-systems.md, shared rule 1).
#[test]
fn bounce() {
    Harness::new(&phys::BOUNCE)
        .seconds(0.12)
        .input(
            input!(phys::BOUNCE, "drop"),
            Signal::from_fn(|frame| trigger(frame == 0)),
        )
        .param(param!(phys::BOUNCE, "fall"), 0.02)
        .param(param!(phys::BOUNCE, "keep"), 0.5)
        .tolerance(0.0)
        .check(reference!("bounce"));
}

/// Reference render for `loom.phys.brownian`: a fast particle that meets the
/// walls, with seed 3.
#[test]
fn brownian() {
    Harness::new(&phys::BROWNIAN)
        .seconds(0.25)
        .param(param!(phys::BROWNIAN, "speed"), 10.0)
        .param(param!(phys::BROWNIAN, "glide"), 0.05)
        .param(param!(phys::BROWNIAN, "seed"), 3.0)
        .check(reference!("brownian"));
}
