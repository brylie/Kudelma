//! The clock set's entries in the lists of `normals.rs`.

/// The clock set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(&str, &str, &str)] = &[(
    "loom.clock.quantise",
    "phase",
    "Clock mode takes a grid point on each clock while unplugged",
)];
