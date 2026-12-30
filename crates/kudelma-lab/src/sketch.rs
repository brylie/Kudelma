//! Sketches: instruments under trial that no algorithm crate holds yet.
//!
//! Each is our own code from a published method, named in its
//! [`Entry::source`](crate::Entry::source). When an instrument gets its
//! specification and its place in an algorithm crate, its sketch is deleted
//! here and the lab runs the real one (`docs/design/instrument-lab.md`,
//! rule 2).
//!

use kudelma_dsp::wind::{air, breath, cone, embouchure, lips, per_sample};
pub mod saxophone;
pub mod trumpet;
pub mod tuba;

/// A percentage as a share of 1.
#[inline]
fn share(percent: f32) -> f32 {
    percent / 100.0
}

#[cfg(test)]
mod tests;
