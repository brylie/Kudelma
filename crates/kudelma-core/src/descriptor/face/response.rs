//! What a response curve reads from its module: its levels or phase, its
//! peaks, its axis, and a handle that stands on it (module-faces.md, The
//! curve's points, The phase axis, A handle on a distance).

use super::{FaceDraw, FaceSpec, Handle};

/// What a response curve is drawn for, beside the module's own parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResponseContext<'a> {
    /// The engine's sample rate, in Hz.
    pub sample_rate: f32,
    /// The patch's tuning and its scale in force, for a face that
    /// `follows_scale`; twelve equal steps, all of them in, for the rest.
    pub scale: crate::ScaleView<'a>,
}

impl From<f32> for ResponseContext<'static> {
    /// At a sample rate, in a patch with no scale of its own.
    fn from(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            scale: crate::ScaleView {
                tuning: &crate::scale::Tuning::EQUAL_12,
                scale: &crate::scale::Scale::CHROMATIC,
            },
        }
    }
}

/// The magnitude of one response of a module, in dB: the module's parameter
/// values, the response's index in [`crate::FaceDraw::ResponseCurve::responses`], a
/// frequency in Hz, and the sample rate. It runs on the control thread when
/// a parameter changes, never on the audio thread. NaN means the response is
/// not there in the module's mode, as Crossover's mid band with two bands,
/// so the face does not draw it.
pub type Magnitude = fn(&[f32], usize, f32, f32) -> f32;

/// Where a response curve has a peak narrower than its even points, in Hz:
/// the module's parameter values and what the curve is drawn for. The face puts a point
/// on each, so the peak is drawn to its full height, as Formant's are
/// (module-faces.md, The curve's points). It runs on the control thread,
/// with the magnitude.
pub type ResponsePeaks = fn(&[f32], &ResponseContext<'_>) -> Vec<f32>;

/// Where a response curve turns, in Hz, low to high: every peak and every
/// floor, by turns, of a curve that may have more of them than it has points,
/// as the Comb Filter's teeth. The module's parameter values and the sample
/// rate. The face draws each tooth that has room, and the line of the peaks
/// over a fill where they crowd (module-faces.md, A curve with many teeth).
/// It runs on the control thread, with the magnitude.
pub type ResponseTurns = fn(&[f32], f32) -> Vec<f32>;

/// The levels of a response at many places at once: the module's parameter
/// values, the response's index, the places in Hz, and what the curve is
/// drawn for. It
/// gives what the magnitude gives at each place, and runs on the control
/// thread (module-faces.md, The live curve).
pub type ResponseLevels = fn(&[f32], usize, &[f32], &ResponseContext<'_>) -> Vec<f32>;

/// Where a handle of a response curve stands when its parameter is no
/// frequency, as the Filter Bank's Spacing: at a frequency the parameter
/// sets together with others (module-faces.md, A handle on a distance).
#[derive(Debug, Clone, Copy)]
pub struct HandleStand {
    /// The handle's parameter, a handle's `along`.
    pub param: &'static str,
    /// Its place now.
    pub at: StandAt,
}

/// The mark a handle stands on, by its number, and its frequency in Hz, from
/// the module's parameter values and what the curve is drawn for: `None`
/// hides the handle. With a number, the mark a drag holds: it gives that one
/// again wherever it went, so the handle never moves to another mark under
/// the pointer. It runs on the control thread, with the magnitude.
pub type StandAt = fn(&[f32], &ResponseContext<'_>, Option<usize>) -> Option<(usize, f32)>;

/// What the axis up a response curve reads. One face has one kind, and its
/// name says which (module-faces.md, The phase axis).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResponseAxis {
    /// A level in dB, between these ends, bottom and top.
    Level([f32; 2]),
    /// A phase in cycles, from one cycle late at the bottom to 0 at the top,
    /// for a module that changes only the phase.
    Phase,
}

impl ResponseAxis {
    /// The axis's bottom and top, in its own unit.
    pub const fn range(self) -> [f32; 2] {
        match self {
            Self::Level(range) => range,
            Self::Phase => [-1.0, 0.0],
        }
    }
}

/// How a response curve moves by itself: the module publishes how far it is,
/// from 0 to 1, as a display value of the face's `reads`, and that stands in
/// for one parameter of its magnitude (module-faces.md, A curve that moves by
/// itself). A reading of 0 means that the module has not run, so a module
/// publishes at least [`ResponseMotion::LEAST`].
#[derive(Debug, Clone, Copy)]
pub struct ResponseMotion {
    /// The parameter a reading stands in for.
    pub param: &'static str,
    /// That parameter's value at a reading, by the module's parameters: from
    /// the code its `process` runs.
    pub at: fn(&[f32], f32) -> f32,
    /// The readings whose curves are drawn faint behind, as the sweep's two
    /// ends.
    pub faint: &'static [f32],
    /// What moves it.
    pub form: MotionForm,
}

impl ResponseMotion {
    /// The least reading a module that has run publishes.
    pub const LEAST: f32 = 1e-3;
}

/// What moves a response curve that moves by itself.
#[derive(Debug, Clone, Copy)]
pub enum MotionForm {
    /// The module's own sweep, one reading for each side: the curve itself
    /// moves, over a strip of the phase that makes its notches, as the
    /// Phaser's.
    Sweep {
        /// The readings a still picture is drawn at, left and right: the
        /// sweep's start.
        rest: fn(&[f32]) -> [f32; 2],
        /// How much of its whole turn the phase has done at a frequency in
        /// Hz, from 0 to 1, with the parameters and the sample rate.
        turn: fn(&[f32], f32, f32) -> f32,
        /// The frequencies in Hz where the turned copy is opposite to the
        /// sound that came in, with the parameters and the sample rate.
        opposite: fn(&[f32], f32) -> Vec<f32>,
        /// What the strip says at its right end, by the parameters.
        words: fn(&[f32]) -> String,
    },
    /// How far open the module is, one reading: its curve is a live one, over
    /// the curve that is set, and the way its [`HandleStand`] takes is drawn,
    /// as the Low-Pass Gate's.
    Opening,
}

/// What a response keeps, as the small shape beside its output's name says it
/// (module-faces.md, Multimode Filter's responses).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseShape {
    /// What is below a frequency.
    LowPass,
    /// A narrow band, with a round top.
    BandPass,
    /// What is above a frequency.
    HighPass,
    /// All but a narrow band.
    Notch,
    /// What is between two frequencies, with a flat top.
    Between,
}

/// Where a filter starts to ring by itself: to sing (module-faces.md, Where a
/// filter starts to sing).
#[derive(Debug, Clone, Copy)]
pub struct ResponseRing {
    /// The height it starts at, on the axis of the face's one handle, from 0
    /// to 1, by the parameters; `None` where it never rings.
    pub from: fn(&[f32]) -> Option<f32>,
    /// The display value that is 1 while it rings, one of the face's
    /// `reads`.
    pub now: &'static str,
    /// A parameter the readouts say as well, though it is no handle's: the
    /// Ladder's Drive, which bends the sound and not the response.
    pub also: &'static str,
}

impl FaceSpec {
    /// The handle of a response curve whose parameter is no frequency, and
    /// where it stands.
    pub fn stand(&self) -> Option<HandleStand> {
        match self.draws {
            FaceDraw::ResponseCurve { stand, .. } => stand,
            _ => None,
        }
    }

    /// How a response curve moves by itself, and `None` on every other face.
    pub fn motion(&self) -> Option<ResponseMotion> {
        match self.draws {
            FaceDraw::ResponseCurve { motion, .. } => motion,
            _ => None,
        }
    }

    /// The handle parameter an opening curve's reading stands in for, whose
    /// band shows how far it was open (module-faces.md, A curve that moves by
    /// itself).
    pub fn opens(&self) -> Option<&'static str> {
        self.motion()
            .filter(|motion| matches!(motion.form, MotionForm::Opening))
            .map(|motion| motion.param)
    }

    /// Whether the face's reads are the values its bands run to, and not how
    /// far it has moved by itself.
    pub fn reads_bands(&self) -> bool {
        !self.reads.is_empty() && self.motion().is_none()
    }

    /// The handles whose place is their own `along` parameter: all of them
    /// but the one of [`FaceSpec::stand`]. Only these have a band, a live
    /// mark, or a line through them.
    pub fn placed_handles(&self) -> impl Iterator<Item = &'static Handle> + use<> {
        let handles: &'static [Handle] = self.handles;
        let stand = self.stand();
        handles
            .iter()
            .filter(move |handle| stand.is_none_or(|stand| stand.param != handle.along))
    }

    /// The parameters whose place along the axis a band can mark: those of
    /// the placed handles, and the one a curve that moves by itself moves by.
    pub fn banded(&self) -> impl Iterator<Item = &'static str> + use<> {
        let moves = self.motion().map(|motion| motion.param);
        self.placed_handles().map(|handle| handle.along).chain(moves)
    }

    /// Where a response curve starts to ring by itself, and `None` on every
    /// other face.
    pub fn ring(&self) -> Option<ResponseRing> {
        match self.draws {
            FaceDraw::ResponseCurve { ring, .. } => ring,
            _ => None,
        }
    }
}
