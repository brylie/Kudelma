//! What the lab can play: one small interface, and the list of instruments.

use crate::{modal, sketch};
use serde::Serialize;

/// How a control's value moves along its slider.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scale {
    /// In equal steps.
    Linear,
    /// In equal ratios, for a value that spans decades. The range is above 0.
    Ratio,
    /// One of the named choices: the value is the choice's place in the list.
    Choice(&'static [&'static str]),
}

/// One setting of an instrument.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Control {
    /// The name in a scene file, in lower case with hyphens.
    pub id: &'static str,
    /// The name on the page.
    pub name: &'static str,
    /// The unit, or nothing.
    pub unit: &'static str,
    /// The lowest value.
    pub min: f32,
    /// The highest value.
    pub max: f32,
    /// The value to start with.
    pub default: f32,
    /// How the value moves along a slider.
    pub scale: Scale,
}

impl Control {
    /// A control that moves in equal steps.
    #[must_use]
    pub const fn new(
        id: &'static str,
        name: &'static str,
        unit: &'static str,
        [min, max]: [f32; 2],
        default: f32,
    ) -> Self {
        Self {
            id,
            name,
            unit,
            min,
            max,
            default,
            scale: Scale::Linear,
        }
    }

    /// This control, moving in equal ratios.
    #[must_use]
    pub const fn ratio(self) -> Self {
        Self {
            scale: Scale::Ratio,
            ..self
        }
    }

    /// A control that picks one of `choices`, starting at the first.
    #[must_use]
    pub const fn choice(id: &'static str, name: &'static str, choices: &'static [&'static str]) -> Self {
        Self {
            id,
            name,
            unit: "",
            min: 0.0,
            max: (choices.len() - 1) as f32,
            default: 0.0,
            scale: Scale::Choice(choices),
        }
    }

    /// `value` within the range, and a whole number for a choice.
    #[must_use]
    pub fn hold(&self, value: f32) -> f32 {
        let value = if value.is_finite() { value } else { self.default };
        let value = value.clamp(self.min, self.max);
        match self.scale {
            Scale::Choice(_) => value.round(),
            Scale::Linear | Scale::Ratio => value,
        }
    }

    /// `value` moved by `share` of the whole range, and held within it.
    #[must_use]
    pub fn moved(&self, value: f32, share: f32) -> f32 {
        self.hold(match self.scale {
            Scale::Ratio => value * (self.max / self.min).powf(share),
            Scale::Linear | Scale::Choice(_) => value + (self.max - self.min) * share,
        })
    }

    /// The value at `place` along the slider, from 0 to 1.
    #[must_use]
    pub fn at(&self, place: f32) -> f32 {
        self.moved(self.min, place)
    }
}

/// What an instrument is told at each sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Play<'a> {
    /// The pitch of the note, in hertz.
    pub hz: f32,
    /// Whether the note is held.
    pub gate: bool,
    /// Whether a note starts at this sample.
    pub strike: bool,
    /// How hard the note is played, from 0 to 1. A struck instrument hits with
    /// it. The player turns a blown or bowed one down by it.
    pub velocity: f32,
    /// The controls' values, in the order of [`Entry::controls`].
    pub controls: &'a [f32],
}

impl Play<'_> {
    /// The first `N` controls' values, so an instrument can name each. All are
    /// 0 when there are fewer.
    #[inline]
    #[must_use]
    pub fn settings<const N: usize>(&self) -> [f32; N] {
        match self.controls.first_chunk() {
            Some(values) => *values,
            None => [0.0; N],
        }
    }
}

/// What makes an instrument's pitch, and so how its tuning is measured.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tuned {
    /// The sound repeats at the pitch, as a string's or a pipe's does.
    Repeats,
    /// One partial carries the pitch, at this ratio to the note. A bell's or a
    /// drum's other partials are not its harmonics, so the sound as a whole
    /// repeats at no pitch.
    Partial(f32),
    /// One partial carries the pitch, as with [`Partial`](Self::Partial) at 1,
    /// and a hard blow makes it start sharp. The pitch is read this many
    /// seconds after the blow, when it has come down.
    Falls(f32),
}

/// One copy of an instrument: plain DSP code that plays one note.
pub trait Instrument: Send {
    /// The next sample. It never allocates.
    fn tick(&mut self, play: &Play<'_>) -> f32;

    /// The bytes one copy takes, its buffers included.
    fn bytes(&self) -> usize;

    /// How many voices one copy is: 1, or the most players of a section. A limit
    /// for one voice holds for each of them.
    fn voices(&self) -> usize {
        1
    }
}

/// One instrument of the lab.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Entry {
    /// The name in a scene file and for the command.
    pub id: &'static str,
    /// The name on the page.
    pub name: &'static str,
    /// Whether the code is a sketch of the lab, not yet in an algorithm crate.
    pub sketch: bool,
    /// The method, its source, and the year (ADR-0087).
    pub source: &'static str,
    /// Whether a note starts with a strike, so the controls jump to their
    /// values there and do not glide.
    pub struck: bool,
    /// The pitches its tuning is measured at, in hertz. Empty for an
    /// instrument with no clear pitch.
    pub pitches: &'static [f32],
    /// What makes its pitch.
    pub tuned: Tuned,
    /// Its settings: at least one, and as many as it needs.
    pub controls: &'static [Control],
    /// Makes one copy for a sample rate.
    #[serde(skip)]
    pub make: fn(f32) -> Box<dyn Instrument>,
}

/// Every instrument, in the order of the page's list.
#[must_use]
pub fn catalogue() -> &'static [Entry] {
    const ALL: [Entry; 40] = [
        sketch::bowed::ENTRY,
        sketch::fiddles::VIOLIN_ENTRY,
        sketch::fiddles::VIOLA_ENTRY,
        sketch::fiddles::CELLO_ENTRY,
        sketch::fiddles::BASS_ENTRY,
        sketch::fiddles::GAMBA_ENTRY,
        sketch::fiddles::ERHU_ENTRY,
        sketch::section::VIOLINS_ENTRY,
        sketch::section::VIOLAS_ENTRY,
        sketch::section::CELLOS_ENTRY,
        sketch::section::BASSES_ENTRY,
        sketch::plucks::GUITAR_ENTRY,
        sketch::plucks::HARP_ENTRY,
        sketch::plucks::STEEL_ENTRY,
        sketch::plucks::LUTE_ENTRY,
        sketch::plucks::KOTO_ENTRY,
        sketch::plucks::KORA_ENTRY,
        sketch::reed::ENTRY,
        sketch::flute::ENTRY,
        sketch::brass::ENTRY,
        sketch::solids::MARIMBA_ENTRY,
        sketch::solids::XYLOPHONE_ENTRY,
        sketch::solids::VIBRAPHONE_ENTRY,
        sketch::solids::GLOCKENSPIEL_ENTRY,
        sketch::solids::TUBULAR_BELLS_ENTRY,
        sketch::solids::SINGING_BOWL_ENTRY,
        sketch::solids::KALIMBA_ENTRY,
        sketch::solids::CELESTA_ENTRY,
        sketch::skins::TIMPANI_ENTRY,
        sketch::skins::TOM_ENTRY,
        sketch::skins::BASS_DRUM_ENTRY,
        sketch::skins::SNARE_DRUM_ENTRY,
        sketch::skins::FRAME_DRUM_ENTRY,
        sketch::skins::HAND_DRUM_ENTRY,
        sketch::shaken::MARACAS_ENTRY,
        sketch::shaken::SHAKER_ENTRY,
        sketch::shaken::TAMBOURINE_ENTRY,
        sketch::shaken::SLEIGH_BELLS_ENTRY,
        sketch::shaken::GUIRO_ENTRY,
        modal::ENTRY,
    ];
    &ALL
}

/// The place of the instrument called `id` in the [`catalogue`].
#[must_use]
pub fn find(id: &str) -> Option<usize> {
    catalogue().iter().position(|entry| entry.id == id)
}

#[cfg(test)]
mod tests;
