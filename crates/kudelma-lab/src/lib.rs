//! The instrument lab: play, see, and measure a sound algorithm on its own,
//! with no app, graph, or engine (`docs/design/instrument-lab.md`).
//!
//! A [`Player`] runs the instruments of the [`catalogue`]. The command
//! (`kudelma-lab`) and the page (through [`page`], built for WebAssembly) both
//! play through it, so they make the same sound. The measurements are
//! `kudelma-analysis`'s.
//!
//! The players in [`catalogue`] use the same algorithms as the modules.
//! An entry marked as a sketch is still being tried in the lab.

pub mod bowed;
pub mod cymbals;
pub mod instrument;
pub mod modal;
pub mod page;
pub mod piano;
pub mod picture;
pub mod player;
pub mod plucks;
pub mod report;
pub mod scene;
pub mod shaken;
pub mod skins;
pub mod solids;
pub mod sound;
mod wind;

#[cfg(test)]
mod tests;

pub use instrument::{Control, Entry, Instrument, Play, catalogue, find};
pub use player::{LIMIT, Player};
pub use scene::Scene;
