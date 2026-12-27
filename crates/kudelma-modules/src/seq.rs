//! Sequencers: modules that play steps stored in their own data
//! (`docs/design/p2-modules.md`, Multi-lane sequencer) or a phrase of stored
//! notes (`docs/design/note-cycle.md`).

pub(crate) mod lanes;
pub use lanes::LANES;

pub(crate) mod note_cycle;
pub use note_cycle::NOTE_CYCLE;

#[cfg_attr(not(test), expect(dead_code, reason = "the module that plays by it comes next"))]
pub(crate) mod phrases;

/// The modules of this set, in the order the registry lists them
/// ([`crate::MODULE_SETS`]). A new module of the set goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&kudelma_core::ModuleDescriptor] = &[
    &LANES,
    &NOTE_CYCLE,
];
