//! What a copies strip reads: each copy of a wave that a module plays, at its
//! pitch now (module-faces.md, The copies strip). A module writes it as its
//! read-out (telemetry.md, Module read-outs).

/// The most copies a strip shows.
pub const MOST_COPIES_SHOWN: usize = 8;

/// One copy as it plays now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopyNow {
    /// Its distance from the pitch, in cents.
    pub cents: f32,
    /// How far it is in: 1 when it is full, and 0 when it is not heard.
    pub level: f32,
}

/// The copies a module plays now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopiesNow {
    /// The copies, in the order they come in. Those not heard are at a level
    /// of 0.
    pub copies: [CopyNow; MOST_COPIES_SHOWN],
}

impl CopiesNow {
    /// How many words a read-out of it has.
    pub const WORDS: usize = 2 * MOST_COPIES_SHOWN;

    /// Writes it into a module's read-out.
    pub fn write(&self, words: &mut [u32]) {
        for (words, copy) in words.as_chunks_mut::<2>().0.iter_mut().zip(&self.copies) {
            words[0] = copy.cents.to_bits();
            words[1] = copy.level.to_bits();
        }
    }

    /// Reads it from a module's read-out. No copy is heard in an empty one,
    /// of a module that has not run yet.
    pub fn read(words: &[u32]) -> Self {
        let mut now = Self::default();
        for (copy, words) in now.copies.iter_mut().zip(words.as_chunks::<2>().0) {
            *copy = CopyNow {
                cents: f32::from_bits(words[0]),
                level: f32::from_bits(words[1]),
            };
        }
        now
    }

    /// A number that another set of copies most likely does not have, for
    /// [`Module::readout_version`](crate::Module::readout_version). 0 for none.
    pub fn version(&self) -> u32 {
        // FNV-1a over the words.
        self.copies
            .iter()
            .filter(|copy| copy.level > 0.0)
            .flat_map(|copy| [copy.cents.to_bits(), copy.level.to_bits()])
            .fold(0, |hash: u32, word| {
                (hash ^ word).wrapping_mul(0x0100_0193).wrapping_add(1)
            })
    }
}

#[cfg(test)]
mod tests;
