//! Acoustic modules: instruments that are calculated as they are played
//! (docs/design/physical-instruments.md). The algorithms are in `loom_dsp`;
//! these modules add ports, parameters, smoothing, and guards.

mod bars;

pub use bars::BARS_AND_BELLS;
use loom_core::ModuleDescriptor;

/// Every module of this set.
pub(crate) const MODULES: &[&ModuleDescriptor] = &[&BARS_AND_BELLS];
