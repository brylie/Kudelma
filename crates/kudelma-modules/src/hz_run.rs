//! Pitches turned into Hz, a run of frames at a time.
//!
//! A pitch that moves on every frame, as with vibrato or an envelope on a
//! cutoff, needs a power on every frame. A processor works out several of
//! them side by side for much less than the same number one after the other.

use kudelma_core::signal::pitch;

/// How many frames a run holds.
pub(crate) const RUN: usize = pitch::LANES;

/// Turns runs of pitches into Hz. It keeps the last one, as a held note or a
/// cutoff at rest asks for the same on every frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HzRun {
    pitch: f32,
    hz: f32,
}

impl HzRun {
    /// Starts at `pitch`.
    pub(crate) fn new(pitch: f32) -> Self {
        Self {
            pitch,
            hz: pitch::to_hz(pitch),
        }
    }

    /// The Hz of the first `frames` of `pitches`, each the same bits as
    /// [`pitch::to_hz`] gives. The rest of the run means nothing.
    #[inline]
    pub(crate) fn of(&mut self, pitches: &[f32; RUN], frames: usize) -> [f32; RUN] {
        let mut hz = [self.hz; RUN];
        if pitches[..frames].iter().all(|&pitch| pitch == self.pitch) {
            return hz;
        }
        if frames == RUN {
            hz = pitch::to_hz_lanes(pitches);
        } else {
            for (hz, &pitch) in hz.iter_mut().zip(&pitches[..frames]) {
                *hz = pitch::to_hz(pitch);
            }
        }
        (self.pitch, self.hz) = (pitches[frames - 1], hz[frames - 1]);
        hz
    }
}

#[cfg(test)]
mod tests;
