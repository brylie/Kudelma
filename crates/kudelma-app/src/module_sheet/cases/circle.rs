//! The cases of the circle face (module-faces.md, The circle face).

use super::Case;

/// Quarter-Cycle Pair's cases: in silence, and a loud and a quiet sound.
pub(super) const PAIR: &[Case] = &[
    Case::of("In silence", &[]),
    Case::of("A loud tone", &[]).driven(),
    Case::of("A loud tone, 82%", &[]).driven().zoomed(0.82),
];
