//! What the slide rows draw: how far each voice of a module still is from its
//! new note, and how long it needs (module-faces.md, The slide rows).

use super::FaceSpec;
use crate::{DisplayKind, ModuleDescriptor};

/// The slides of the example that shows with no cable in, in semitones: an
/// octave, a fifth, and a minor third.
pub const EXAMPLE_SLIDES: [f32; 3] = [12.0, 7.0, 3.0];

/// What the example shows at a module's settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideExample {
    /// When each of [`EXAMPLE_SLIDES`] arrives, as a share of the time that
    /// the parameter `time` sets.
    pub arrives: [f32; 3],
    /// The parameter whose value stands at the right.
    pub time: &'static str,
    /// What takes that time, as the picture says it: "new note".
    pub word: &'static str,
    /// The same for a screen reader: "Each slide takes".
    pub said: &'static str,
}

/// What the slide rows take from their module.
#[derive(Debug, Clone, Copy)]
pub struct SlidesDraw {
    /// The pitch input. With no cable in it the face shows the example.
    pub input: &'static str,
    /// The voice value of how far a voice is above its note, in semitones: 0
    /// once it has arrived.
    pub gap: &'static str,
    /// The voice value of how long it still needs, in seconds.
    pub left: &'static str,
    /// The example at the module's parameters.
    pub example: fn(&[f32]) -> SlideExample,
}

impl SlidesDraw {
    /// True for the display value `name`, which its dots move with.
    pub fn reads(&self, name: &str) -> bool {
        [self.gap, self.left].contains(&name)
    }

    /// Checks what the face needs of module `d`.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        if d.input_index(self.input).is_none() {
            return Err(format!("slide rows watch `{}`: no such input", self.input));
        }
        for name in [self.gap, self.left] {
            let each_voice = d
                .display_index(name)
                .is_some_and(|i| d.displays[i].kind == DisplayKind::Voices);
            if !each_voice || !face.reads.contains(&name) {
                return Err(format!(
                    "slide rows draw `{name}`, which must be a voice value they read"
                ));
            }
        }
        if !face.handles.is_empty() {
            return Err("slide rows have no handles: the dots are values".to_string());
        }
        Ok(())
    }
}

impl PartialEq for SlidesDraw {
    /// Compared by names, as every face is: a function has no useful
    /// equality.
    fn eq(&self, other: &Self) -> bool {
        self.input == other.input && self.gap == other.gap && self.left == other.left
    }
}
