//! The logic set's entries in the lists of `sources/tests.rs`.

/// The logic set's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[
    ("loom.gate.step-select", "gate5", "the cycle has four steps"),
    ("loom.gate.step-select", "gate6", "the cycle has four steps"),
    ("loom.gate.step-select", "gate7", "the cycle has four steps"),
    ("loom.gate.step-select", "gate8", "the cycle has four steps"),
    ("loom.logic.state-machine", "gate5", "the machine has four states"),
    ("loom.logic.state-machine", "gate6", "the machine has four states"),
    ("loom.logic.state-machine", "gate7", "the machine has four states"),
    ("loom.logic.state-machine", "gate8", "the machine has four states"),
];
