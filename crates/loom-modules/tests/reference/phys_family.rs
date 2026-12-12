//! Reference renders of the phys family's modules.

use super::*;

/// Reference render for `loom.phys.bounce`: one drop, six bounces that come
/// faster, then rest. Exact arithmetic only, so every platform gives the same
/// bits (living-systems.md, shared rule 1).
#[test]
fn bounce() {
    Harness::new(&phys::BOUNCE)
        .seconds(0.12)
        .input("drop", Signal::from_fn(|frame| trigger(frame == 0)))
        .param("fall", 0.02)
        .param("keep", 0.5)
        .tolerance(0.0)
        .check(reference!("bounce"));
}

/// Reference render for `loom.phys.brownian`: a fast particle that meets the
/// walls, with seed 3.
#[test]
fn brownian() {
    Harness::new(&phys::BROWNIAN)
        .seconds(0.25)
        .param("speed", 10.0)
        .param("glide", 0.05)
        .param("seed", 3.0)
        .check(reference!("brownian"));
}
