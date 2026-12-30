//! The Reverb's decay face (module-faces.md, The decay face; reverb.md, The
//! picture): how the sound in the space fades, time to the right and pitch
//! upward. Its words are the spoken line, which the face's node carries.
//!
//! The picture itself is worked out in [`fade`].

mod fade;

use super::Reverb;
use super::text::spoken_line;
use kudelma_core::{DecayDraw, FaceDraw, FaceKind, FaceSpec, PanelRead};

/// The display value of where the light runs through the tail: 0 while none
/// runs, else the share of the decay it has run.
pub(super) const LIGHT: &str = "light";

/// The face's words: the spoken line, then the damping in words, since the
/// picture alone must not carry it, then "Left side shown.", since the right
/// side's reflections and bounces differ (module-faces.md, The decay face).
pub(super) fn face_line(read: &PanelRead<'_>) -> String {
    let damping = (read.params[Reverb::DAMPING].clamp(0.0, 1.0) * 100.0).round();
    format!(
        "{} Damping {damping}%: high sounds fade sooner. Left side shown.",
        spoken_line(read)
    )
}

/// The Reverb's face. The knobs under it set every value it draws, so it has
/// no handle.
pub(super) static REVERB_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Decay,
    handles: &[],
    shows: &[],
    reads: &[LIGHT],
    mode: Some("mode"),
    draws: FaceDraw::Decay(DecayDraw {
        picture: fade::picture,
        outline: fade::outline,
        light: fade::light,
        line: face_line,
        times: ["pre_delay", "decay"],
        leaves_out: &["mix", "output"],
        edge: LIGHT,
    }),
};

/// The light's place in the tail now, from 0 at the tail's start to 1 at
/// its end: where a soft light runs while sound comes in, at the decay's
/// pace (reverb.md, The light). Plain arithmetic per frame,
/// so it is the same at every block size.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Edge {
    /// How far the edge has run, or 0 while none runs.
    place: f64,
    /// True once a frame above the floor came in during this run.
    heard: bool,
}

/// The input level that counts as sound coming in: -60 dB.
const HEARD: f32 = 0.001;

impl Edge {
    /// One frame: `level` is the larger side's size, and `step` the share
    /// of the decay one frame takes. A run starts with sound, and at its
    /// end runs again only if sound came in during it, so it finishes the
    /// pass it is on after the input stops.
    pub(super) fn tick(&mut self, level: f32, step: f64) {
        let loud = level > HEARD;
        if self.place > 0.0 {
            self.heard |= loud;
            self.place += step;
            if self.place >= 1.0 {
                self.place = if self.heard { step } else { 0.0 };
                self.heard = false;
            }
        } else if loud {
            self.place = step;
            self.heard = false;
        }
    }

    /// Where it is now, as the `light` display value.
    pub(super) fn place(self) -> f32 {
        self.place as f32
    }

    /// Back to no run, as after a reset.
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests;
