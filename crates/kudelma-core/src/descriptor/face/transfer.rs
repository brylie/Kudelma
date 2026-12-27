//! The transfer curve: the level that comes out for each level that goes in
//! (module-faces.md).

use super::{LevelForm, SignalForm};

/// What a transfer face needs from its module: a level's curve in dB, or a
/// signal's in its own units (module-faces.md, The level form, The signal
/// form).
#[derive(Debug, Clone, Copy)]
pub struct TransferDraw {
    /// What leaves for what comes in, by the module's parameters: its
    /// static curve. A level's is in dB, make-up included. NaN for none.
    pub curve: fn(&[f32], f32) -> f32,
    /// Where each handle stands, `[in, out]` in the axes' units, by the
    /// module's parameters and the handle's index in [`super::FaceSpec::handles`].
    pub places: fn(&[f32], usize) -> [f32; 2],
    /// Both axes' ends, low then high, in dB for a level and in the
    /// signal's units for a signal: what the picture means, so part of the
    /// face, not a token.
    pub range: [f32; 2],
    /// The face's title band, in grid units from its top; 0 for none.
    pub band: u8,
    /// What the axes measure, and what the face shows live.
    pub form: TransferForm,
}

/// What a transfer face's axes measure.
#[derive(Debug, Clone, Copy)]
pub enum TransferForm {
    /// Levels in dB, with a dot where the input lands, as the Dynamics'.
    Level(LevelForm),
    /// The signal itself, with the part of the curve the sound uses now
    /// drawn over it, as the Drive's and the Wave Shaper's.
    Signal(SignalForm),
}

impl TransferForm {
    /// The display values it draws live, which the face must read.
    pub const fn reads(&self) -> [&'static str; 2] {
        match self {
            Self::Level(form) => [form.level, form.reduction],
            Self::Signal(form) => [form.reach, form.reach],
        }
    }

    /// The level form, if it is one.
    pub const fn level(&self) -> Option<LevelForm> {
        match self {
            Self::Level(form) => Some(*form),
            Self::Signal(_) => None,
        }
    }

    /// The signal form's needs, if it is one.
    pub const fn signal(&self) -> Option<SignalForm> {
        match self {
            Self::Signal(form) => Some(*form),
            Self::Level(_) => None,
        }
    }
}
