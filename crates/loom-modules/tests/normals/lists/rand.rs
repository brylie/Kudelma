//! The rand set's entries in the lists of `normals.rs`.

use loom_core::{InputKey, input};
use loom_modules::rand;
/// The rand set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (input!(rand::CHANCE, "trigger2"), "follows the lane above"),
    (input!(rand::CHANCE, "trigger3"), "follows the lane above"),
    (input!(rand::CHANCE, "trigger4"), "follows the lane above"),
];
