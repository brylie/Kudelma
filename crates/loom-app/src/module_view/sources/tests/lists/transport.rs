//! The transport set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::transport;
/// The transport set's part of [`super::STEADY`].
pub(super) const STEADY: &[(OutputKey, &str)] = &[(
    output!(transport::TRANSPORT, "playing"),
    "the Transport runs throughout",
)];
