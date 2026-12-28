//! The letters of phrases that take turns: the widget, the check that keeps it
//! valid, and which phrase a length belongs to (panel-widgets.md, Letters).

use super::{ModuleDescriptor, Widget, WidgetKind};
use crate::{FaceDraw, PhraseDraw, PhraseOrder};

impl Widget {
    /// The letters of phrases (panel-widgets.md, Letters). `count` is the
    /// parameter that says how many there are.
    pub const fn letters(x: u8, y: u8, count: &'static str) -> Self {
        let mut widget = Self::knob(x, y, count);
        widget.kind = WidgetKind::Letters;
        widget
    }
}

impl ModuleDescriptor {
    /// The phrases of this module, if they take turns: what its face draws, and
    /// the names of the parameters that count them and take a press.
    pub fn phrases(&self) -> Option<(&'static PhraseDraw, &'static str, &'static str)> {
        match &self.face()?.1.draws {
            FaceDraw::Phrase(draw) => match draw.order {
                PhraseOrder::Turns { count, by_hand } => Some((draw, count, by_hand)),
                PhraseOrder::Round(_) => None,
            },
            _ => None,
        }
    }

    /// Which phrase, from 0, the parameter `name` is the length of, where phrases
    /// take turns.
    pub fn phrase_of_length(&self, name: &str) -> Option<usize> {
        self.phrases()?
            .0
            .phrases
            .iter()
            .position(|phrase| phrase.length == name)
    }

    /// Which phrase, from 0, the data slot `name` holds, where phrases take turns.
    pub fn phrase_of_clip(&self, name: &str) -> Option<usize> {
        self.phrases()?.0.phrases.iter().position(|phrase| phrase.clip == name)
    }

    /// How many phrases take turns for these parameter values, at the count's
    /// default where they are short. 0 where none take turns.
    pub fn phrase_count(&self, values: &[f32]) -> usize {
        let counted = self.phrases().and_then(|(draw, count, _)| {
            let index = self.param_index(count)?;
            let set = values.get(index).copied().unwrap_or(self.params[index].default);
            Some((set.round().max(1.0) as usize).min(draw.phrases.len()))
        });
        counted.unwrap_or(0)
    }

    /// False for the length of a phrase after the first. The lengths share one
    /// place, where the app shows the one of the phrase that is edited. Until then
    /// it is the first.
    pub(super) fn is_first_length(&self, widget: &Widget) -> bool {
        self.phrase_of_length(widget.bind).is_none_or(|phrase| phrase == 0)
    }

    /// True for the lengths of two phrases, which show one at a time.
    pub(super) fn are_lengths_of_two_phrases(&self, a: &Widget, b: &Widget) -> bool {
        match (self.phrase_of_length(a.bind), self.phrase_of_length(b.bind)) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        }
    }

    /// Checks the letters: the face on the same panel has phrases that take turns,
    /// and `count` is what counts them.
    pub(super) fn check_letters(&self, count: &str) -> Result<(), &'static str> {
        match self.phrases() {
            Some((_, counted, _)) if counted == count => Ok(()),
            _ => Err("letters need a phrase picture whose phrases take turns, and its count"),
        }
    }
}

#[cfg(test)]
mod tests;
