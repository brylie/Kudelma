//! A still picture of a patch (docs/design/patch-library.md, The picture):
//! its modules as tiles, its cables and modulation as lines, and the same
//! structure in words.
//!
//! [`Level`] reads what the patch's top level shows and where each tile is.
//! [`Drawing`] turns that into placed boxes, lines, and text at one scale,
//! which a file writer or an app draws as it is. [`describe`] says the
//! structure in words.
//!
//! Nothing here opens a file or reads a clock, so the same patch always
//! gives the same picture. Text widths are estimated, never measured with a
//! font, so it is the same on every machine too.

mod drawing;
mod level;
mod words;

pub use drawing::{BEHIND, Drawing, DrawnLine, DrawnTile, Fit};
pub use level::{Level, LevelTile, Link, LinkKind};
pub use words::describe;

#[cfg(test)]
mod tests;
