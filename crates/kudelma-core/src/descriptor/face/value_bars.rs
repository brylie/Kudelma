//! What the value bars draw: the values a module stores, decoded from its
//! read-out (module-faces.md, The value bars; telemetry.md, Module
//! read-outs).

use super::FaceSpec;
use crate::descriptor::ModuleDescriptor;

/// The most values that a face of value bars shows.
pub const MAX_STORED: usize = 64;

/// The stored values, as the control thread reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoredValues {
    /// How many there are.
    count: usize,
    /// The values, oldest first. Those from `count` on are 0.
    values: [f32; MAX_STORED],
}

impl Default for StoredValues {
    fn default() -> Self {
        Self {
            count: 0,
            values: [0.0; MAX_STORED],
        }
    }
}

impl StoredValues {
    /// How many words a read-out of stored values has: the count, then the
    /// values.
    pub const WORDS: usize = 1 + MAX_STORED;

    /// Writes `values`, oldest first, into a read-out's `words`. It runs on
    /// the audio thread, so it allocates nothing. A value that is not finite
    /// is written as 0, since no bar can show it.
    pub fn write(values: impl Iterator<Item = f32>, words: &mut [u32]) {
        let Some((head, rest)) = words.split_first_mut() else {
            return;
        };
        let mut count = 0;
        for (word, value) in rest.iter_mut().zip(values) {
            *word = if value.is_finite() { value } else { 0.0 }.to_bits();
            count += 1;
        }
        *head = count;
    }

    /// Reads the values back. Fewer words, or a count past them, give the
    /// values there are.
    pub fn read(words: &[u32]) -> Self {
        let Some((&head, rest)) = words.split_first() else {
            return Self::default();
        };
        let rest = &rest[..rest.len().min(MAX_STORED)];
        let count = (head as usize).min(rest.len());
        let mut stored = Self {
            count,
            ..Self::default()
        };
        for (value, &word) in stored.values.iter_mut().zip(&rest[..count]) {
            *value = f32::from_bits(word);
        }
        stored
    }

    /// `values`, oldest first, as far as a read-out holds them.
    pub fn of(values: &[f32]) -> Self {
        let mut stored = Self {
            count: values.len().min(MAX_STORED),
            ..Self::default()
        };
        stored.values[..stored.count].copy_from_slice(&values[..stored.count]);
        stored
    }

    /// The values, oldest first.
    pub fn values(&self) -> &[f32] {
        &self.values[..self.count]
    }
}

/// What a face of value bars takes from its module, whose read-out is a
/// [`StoredValues`].
#[derive(Clone, Copy, Debug)]
pub struct ValueBarsDraw {
    /// The whole-number parameter that says how many values the store takes:
    /// the handle's.
    pub size: &'static str,
    /// The output whose signal colour the bars have.
    pub output: &'static str,
    /// Whether the newest value leaves next, and not the oldest, at the
    /// module's parameter values.
    pub newest_leaves: fn(&[f32]) -> bool,
}

impl PartialEq for ValueBarsDraw {
    /// By the names: a function has no useful equality.
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.output == other.output
    }
}

impl ValueBarsDraw {
    /// Checks that `d` has what the face names, and the one handle on the
    /// size.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        let size = d.param_index(self.size).map(|index| &d.params[index]);
        if !size.is_some_and(|spec| spec.options.integer && spec.min >= 1.0 && spec.max <= MAX_STORED as f32) {
            return Err(format!(
                "value bars take `{}` as their size: no whole-number parameter from 1 to {MAX_STORED}",
                self.size
            ));
        }
        if d.output_index(self.output).is_none() {
            return Err(format!(
                "value bars have the colour of `{}`: no such output",
                self.output
            ));
        }
        let one = matches!(face.handles, [h] if h.along == self.size && h.across.is_none() && !h.level);
        if !one {
            return Err(format!("value bars have one handle, on `{}`", self.size));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
