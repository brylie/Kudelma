//! A still picture of a patch (docs/design/patch-library.md, The picture):
//! its modules as tiles, its cables and modulation as lines, and the same
//! structure in words.
//!
//! [`Level`] reads what the patch's top level shows and where each tile is.
//! [`Drawing`] turns that into placed boxes, lines, and text at one scale,
//! which an app can draw itself. [`svg`] writes a drawing as a file, and
//! [`describe`] says the structure in words.
//!
//! Nothing here opens a file or reads a clock, so the same patch always
//! gives the same picture.

mod drawing;
mod level;
mod svg;
mod words;

pub use drawing::{Drawing, DrawnLine, DrawnTile, Fit};
pub use level::{Level, LevelTile, Link, LinkKind};
pub use svg::svg;
pub use words::describe;

#[cfg(test)]
mod tests;
