//! Which choices use an input, so that a new cable can set one
//! (`docs/design/cables-set-a-choice.md`).

use super::ParamSpec;
use crate::ModuleDescriptor;

/// An input that only some choices of a parameter use, such as a Euclidean
/// Rhythm's Clock, which only its Source on Clock counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputChoices {
    /// The input's name.
    pub input: &'static str,
    /// The choices that use the input, by index from 0. A new cable sets the
    /// first one, while the parameter holds none of them.
    pub choices: &'static [u32],
    /// The choice that the module plays as with no cable in the input, by
    /// index from 0, and the words for it, which follow "Not connected, ",
    /// such as "follows the song". `None` where the input reads its default.
    pub empty: Option<(u32, &'static str)>,
}

impl InputChoices {
    /// `input` works under `choices` only.
    pub const fn new(input: &'static str, choices: &'static [u32]) -> Self {
        Self {
            input,
            choices,
            empty: None,
        }
    }

    /// With no cable in the input, the module plays as on `choice`, which
    /// `words` says.
    pub const fn or(mut self, choice: u32, words: &'static str) -> Self {
        self.empty = Some((choice, words));
        self
    }
}

impl ParamSpec {
    /// Says which choices of this parameter use which inputs, for the inputs
    /// that not every choice uses. A cable that the player plugs into one of
    /// them sets a choice that uses it. The registry refuses an input the
    /// module does not have, an input given twice, a choice the parameter
    /// does not offer, and a list with no choice or with all of them.
    pub const fn input_choices(mut self, inputs: &'static [InputChoices]) -> Self {
        self.options.input_choices = inputs;
        self
    }
}

impl ModuleDescriptor {
    /// The parameter that decides whether the input at index `input` is used,
    /// and the choices that use it, or `None` for an input that every choice
    /// uses.
    pub fn choices_for_input(&self, input: usize) -> Option<(usize, &'static [u32])> {
        let name = self.inputs.get(input)?.name;
        self.params.iter().enumerate().find_map(|(index, param)| {
            let needs = param.options.input_choices.iter().find(|needs| needs.input == name)?;
            Some((index, needs.choices))
        })
    }

    /// What the module does with no cable in the input at index `input`, by
    /// the choice that `values` holds, or `None` where the input reads its
    /// default ([`InputChoices::empty`]).
    pub(in crate::descriptor) fn unplugged_by_choice(&self, input: usize, values: &[f32]) -> Option<&'static str> {
        let (index, choices) = self.choices_for_input(input)?;
        let name = self.inputs[input].name;
        let choice = self.held_choice(index, values) as u32;
        let mut needs = self.params[index].options.input_choices.iter();
        let (_, words) = needs.find(|needs| needs.input == name)?.empty?;
        choices.contains(&choice).then_some(words)
    }

    /// The parameters that the module plays at another choice than the one it
    /// holds, because no cable is in the input of that one, with the value of
    /// the choice it plays as ([`InputChoices::empty`]). `is_cabled` takes an input's index.
    pub(crate) fn plays_as<'a>(
        &'a self,
        values: &'a [f32],
        is_cabled: impl Fn(usize) -> bool + 'a,
    ) -> impl Iterator<Item = (usize, f32)> + 'a {
        self.params.iter().enumerate().filter_map(move |(index, param)| {
            let choice = self.held_choice(index, values) as u32;
            param.options.input_choices.iter().find_map(|needs| {
                let (plays_as, _) = needs.empty.filter(|_| needs.choices.contains(&choice))?;
                let input = self.inputs.iter().position(|input| input.name == needs.input)?;
                (!is_cabled(input)).then_some((index, param.min + plays_as as f32))
            })
        })
    }

    /// Checks [`ParamSpec::input_choices`] of `param`.
    pub(in crate::descriptor) fn check_input_choices(&self, param: &ParamSpec) -> Result<(), String> {
        let offered = |choice: &u32| {
            (*choice as usize) < param.options.choices.len() && !param.options.held_back.contains(choice)
        };
        for needs in param.options.input_choices {
            let input = needs.input;
            let listed = self
                .params
                .iter()
                .flat_map(|param| param.options.input_choices)
                .filter(|other| other.input == input)
                .count();
            let why = if self.input_index(input).is_none() {
                "the module has no such input"
            } else if listed != 1 {
                "the input is given twice"
            } else if !needs.choices.iter().all(offered) {
                "a choice that uses it is not offered"
            } else if needs.choices.is_empty() || needs.choices.len() >= param.options.choices.len() {
                "some choices use it, and some do not"
            } else if needs.empty.is_some_and(|(choice, words)| {
                needs.choices.contains(&choice) || !offered(&choice) || words.trim().is_empty()
            }) {
                "with no cable it plays as on another choice, and says so"
            } else {
                continue;
            };
            return Err(format!("parameter `{}`, input `{input}`: {why}", param.name));
        }
        Ok(())
    }
}
