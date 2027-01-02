//! Rest for a voice that has rung out (polyphony.md, rule 34).
//!
//! An instrument has a copy for every voice, and most voices have no note most of
//! the time. A copy that rests does no work: it plays exact silence, and everything
//! in it stays where it is until the next note.

/// The level under which a released voice is silent: -140 dB below full scale, about
/// the smallest step of a 24-bit recording.
pub(super) const SILENT: f32 = 1e-7;

/// How long a voice is that quiet before it rests, in seconds. A wave passes through
/// zero, so one quiet sample says nothing. It is also longer than what a player does
/// between two notes: a wind player who is let go as they start to breathe in needs
/// 0.36 s to fill their lungs.
const WAITS: f32 = 0.5;

/// Whether one voice rests, counted by its own samples, so a block of any size gives
/// the same answer.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rest {
    /// How many samples in a row were silent, up to `waits`.
    quiet: u32,
    waits: u32,
}

impl Rest {
    /// A voice that is awake.
    pub(super) fn new(sample_rate: f32) -> Self {
        Self::after(WAITS, sample_rate)
    }

    /// The same for an instrument that needs `seconds` of silence before it rests.
    pub(super) fn after(seconds: f32, sample_rate: f32) -> Self {
        Self {
            quiet: 0,
            waits: (seconds * sample_rate) as u32,
        }
    }

    /// Whether the voice rests now.
    #[inline]
    pub(super) fn is_on(&self) -> bool {
        self.quiet == self.waits
    }

    /// Wakes the voice: for a note, or a control that the instrument must follow.
    #[inline]
    pub(super) fn wake(&mut self) {
        self.quiet = 0;
    }

    /// Takes the sample that the voice played, and whether its key is down. A key
    /// that is down keeps it awake, also through a silent stroke.
    #[inline]
    pub(super) fn hear(&mut self, sound: f32, held: bool) {
        self.quiet = if held || sound.abs() > SILENT {
            0
        } else {
            (self.quiet + 1).min(self.waits)
        };
    }
}

#[cfg(test)]
mod tests;
