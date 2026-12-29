//! Wandering Particle's Glide is now Momentum
//! (`docs/design/living-systems.md`). Glide is the name of a module that
//! slides a pitch, and two things never share a word (ADR-0104).

use super::Step;

/// The setting under its new name. It means the same, so the patch plays as
/// before and the player is told nothing.
pub(super) const MOMENTUM: Step = Step {
    kind: "core.phys.wandering-particle@1",
    title: "Wandering Particle",
    change: |module| module.rename("glide", "momentum"),
};

#[cfg(test)]
mod tests;
