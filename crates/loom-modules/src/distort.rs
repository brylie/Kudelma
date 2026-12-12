//! Distortion: modules that add harmonics and grit, built from the plain
//! curves in [`loom_dsp::shaper`] (the Shaper, MT-SHAPE-01, and Drive,
//! MT-FX-14), and the Bit Reducer (MT-SHAPE-02), from [`loom_dsp::reduce`]. Spec:
//! `docs/design/shapers.md`. Explainer: `docs/learn/distortion-and-aliasing.md`.

pub mod drive;
pub mod reducer;
pub mod shaper;

/// The modules of this family, in the order the registry lists them
/// ([`crate::FAMILIES`]). A new module of the family goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&loom_core::ModuleDescriptor] = &[
    &shaper::SHAPER,
    &reducer::REDUCER,
    &drive::DRIVE,
];
