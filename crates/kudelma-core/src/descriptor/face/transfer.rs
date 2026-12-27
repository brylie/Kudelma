//! What a transfer face needs from its module: a level's curve in dB, or a
//! signal's in its own units (module-faces.md, The level form, The signal
//! form).

/// What a transfer face needs from its module: a level's curve in dB, or a
/// signal's in its own units (module-faces.md, The level form, The signal
/// form).
#[derive(Debug, Clone, Copy)]
pub struct TransferDraw {
    /// What leaves for what comes in, by the module's parameters: its
    /// static curve. A level's is in dB, make-up included. NaN for none.
    pub curve: fn(&[f32], f32) -> f32,
    /// Where each handle stands, `[in, out]` in the axes' units, by the
    /// module's parameters and the handle's index in [`FaceSpec::handles`](crate::FaceSpec::handles).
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

/// The point of a transfer curve a signal rests on, `[in, out]`, from a
/// module's parameter values.
pub type RestPoint = fn(&[f32]) -> [f32; 2];

/// The words beside a signal form's plot, one fact a line, from the
/// parameters and a function that gives parameter `index`'s value in its
/// knob's own words, so the face and the knob never read a value two ways
/// (module-faces.md, rule 8). The spoken line joins them with commas.
pub type SignalWords = fn(&[f32], &dyn Fn(usize) -> String) -> Vec<String>;

/// What a transfer face of a signal needs (module-faces.md, The signal
/// form).
#[derive(Debug, Clone, Copy)]
pub struct SignalForm {
    /// The display value of how far from 0 the input reaches now, in the
    /// signal's units: the curve between minus and plus that is in use.
    pub reach: &'static str,
    /// The point of the curve the signal rests on, `[in, out]`, marked with
    /// a cross; `None` for a module that cannot move it.
    pub centre: Option<RestPoint>,
    /// The handle that stands lifted over the cross, its point, tied to it
    /// (module-faces.md, A lifted handle); `None` for none.
    pub lifted: Option<usize>,
    /// The words beside the plot: the settings the handles set.
    pub words: SignalWords,
}

/// What a transfer face of a level needs (module-faces.md, The level form).
#[derive(Debug, Clone, Copy)]
pub struct LevelForm {
    /// The display value of the level the input reads now, in dB: where
    /// the dot stands across.
    pub level: &'static str,
    /// The display value of the gain the module takes off now, in dB, 0 or
    /// less: with the level and the make-up, where the dot stands up, so
    /// the dot shows what the module does, attack and release included.
    pub reduction: &'static str,
    /// The make-up the curve includes, in dB, by the module's parameters.
    pub makeup: fn(&[f32]) -> f32,
    /// True, by the module's parameters, when the curve is the gain the
    /// module applies against the level it reads, not the level that
    /// leaves: a ducker's, whose level comes from its sidechain, and whose
    /// output level depends on another signal (module-faces.md, The level
    /// form, Gain against the key).
    pub gain: fn(&[f32]) -> bool,
}
