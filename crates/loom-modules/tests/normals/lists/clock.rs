//! The clock family's entries in the lists of `normals.rs`.

/// The clock family's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(&str, &str, &str)] = &[
    // A mode picks the source only while `phase` is unplugged; a cable
    // always drives the module (ADR-0066). Their default is the bar
    // phase, which the check below does not test, so they are listed for
    // the record and for `every_mode_source_input_is_switched`.
    (
        "loom.clock.quantise",
        "phase",
        "Clock mode takes a grid point on each clock while unplugged",
    ),
];
