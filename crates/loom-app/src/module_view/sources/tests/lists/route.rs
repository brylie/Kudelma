//! The route set's entries in the lists of `sources/tests.rs`.

/// The route set's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[
    ("loom.route.distributor", "out5", "it picks between four outputs"),
    ("loom.route.distributor", "out6", "it picks between four outputs"),
    ("loom.route.distributor", "out7", "it picks between four outputs"),
    ("loom.route.distributor", "out8", "it picks between four outputs"),
];
