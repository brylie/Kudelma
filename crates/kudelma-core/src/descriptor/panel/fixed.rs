//! Fixed rows: a row whose controls keep their places when a mode hides one
//! of them, so the list that sets the mode does not move under the pointer
//! that sets it (panels.md, A fixed row).

use super::Panel;

impl Panel {
    /// The same panel, with the widgets whose top row is one of `rows`
    /// keeping their places and the side of their names when a mode hides
    /// one of them. The hidden one leaves its place empty.
    pub const fn fixed_rows(mut self, rows: &'static [u8]) -> Self {
        self.fixed_rows = rows;
        self
    }
}

#[cfg(test)]
mod tests;
