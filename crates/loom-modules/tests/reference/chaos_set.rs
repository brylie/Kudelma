//! Reference renders of the chaos set's modules.

use super::*;
use loom_core::param;

/// Reference render for `loom.pattern.attractor` on Lorenz: a fast own
/// phase across both lobes. Exact arithmetic only, so every platform gives
/// the same bits (living-systems.md, shared rule 1).
#[test]
fn attractor_lorenz() {
    Harness::new(&chaos::ATTRACTOR)
        .seconds(0.25)
        .param(param!(chaos::ATTRACTOR, "rate"), 20.0)
        .tolerance(0.0)
        .check(reference!("attractor_lorenz"));
}

/// Reference render for `loom.pattern.attractor` on Hénon: one step per
/// cycle of a fast own phase.
#[test]
fn attractor_henon() {
    Harness::new(&chaos::ATTRACTOR)
        .seconds(0.25)
        .param(param!(chaos::ATTRACTOR, "system"), 1.0)
        .param(param!(chaos::ATTRACTOR, "rate"), 20.0)
        .tolerance(0.0)
        .check(reference!("attractor_henon"));
}
