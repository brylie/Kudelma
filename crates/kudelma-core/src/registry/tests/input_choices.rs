//! Tests for the inputs that only some choices use
//! (`docs/design/cables-set-a-choice.md`).

use super::{param, port};
use crate::{InputChoices, ModuleDescriptor, ModuleRole, Registry};

/// The inputs of the test module.
const INPUTS: &[crate::PortSpec] = &[
    port("clock", crate::SignalType::Gate),
    port("select", crate::SignalType::Modulation),
    port("plain", crate::SignalType::Gate),
];

/// A source with three choices.
const SOURCE: crate::ParamSpec = param("source", 0.0, 2.0, 0.0, "")
    .integer()
    .choices(&["Song", "Clock", "Select"]);

/// A descriptor with [`INPUTS`] and these parameters.
macro_rules! with {
    ($params:expr) => {{
        static DESCRIPTOR: ModuleDescriptor = ModuleDescriptor {
            id: "test.input-choices",
            version: 1,
            name: "Input choices",
            category: "Test",
            family: crate::Family::Interface,
            description: "",
            inputs: INPUTS,
            outputs: &[],
            params: $params,
            role: ModuleRole::Dsp(|_| unreachable!("never created")),
            panel: crate::Panel::EMPTY,
            displays: &[],
            data: &[],
            roles: &[],
        };
        &DESCRIPTOR
    }};
}

/// The clock, which plays as Song with no cable.
const CLOCK: InputChoices = InputChoices::new("clock", &[1]).or(0, "follows the song");

/// The descriptor says which choices use an input, and what the module
/// plays with no cable there: the words, and the choice it plays as.
#[test]
fn an_input_names_the_choices_that_use_it() {
    let d = with!(&[SOURCE.input_choices(&[CLOCK, InputChoices::new("select", &[2])])]);
    assert_eq!(Registry::new().register(d).map_err(|e| e.to_string()), Ok(()));
    assert_eq!(d.choices_for_input(0), Some((0, &[1][..])));
    assert_eq!(d.choices_for_input(1), Some((0, &[2][..])));
    assert_eq!(d.choices_for_input(2), None);
    assert_eq!(d.choices_for_input(3), None, "no such input");

    assert_eq!(d.unplugged_text(0, &[1.0]), "follows the song");
    assert_eq!(d.unplugged_text(0, &[0.0]), "reads 0", "Song does not use it");
    assert_eq!(d.unplugged_text(1, &[2.0]), "reads 0", "it reads its default");

    let plays_as = |value: f32, cabled: bool| d.plays_as(&[value], move |_| cabled).collect::<Vec<_>>();
    assert_eq!(plays_as(1.0, false), [(0, 0.0)]);
    assert_eq!(plays_as(1.0, true), [], "a cable is counted");
    assert_eq!(plays_as(0.0, false), []);
    assert_eq!(plays_as(2.0, false), []);
}

/// Choices count from 0, also where the parameter's values start at 1.
#[test]
fn choices_count_from_the_parameters_lowest_value() {
    const FROM_ONE: crate::ParamSpec =
        param("source", 1.0, 3.0, 1.0, "")
            .integer()
            .choices(&["Song", "Clock", "Select"]);
    let d = with!(&[FROM_ONE.input_choices(&[CLOCK])]);
    assert_eq!(Registry::new().register(d).map_err(|e| e.to_string()), Ok(()));
    assert_eq!(d.unplugged_text(0, &[2.0]), "follows the song", "2 is Clock");
    assert_eq!(d.unplugged_text(0, &[1.0]), "reads 0", "1 is Song");
    let plays_as = |value: f32| d.plays_as(&[value], |_| false).collect::<Vec<_>>();
    assert_eq!(plays_as(2.0), [(0, 1.0)], "Song's value");
    assert_eq!(plays_as(1.0), []);
}

/// The registry refuses a list that would set a wrong choice.
#[test]
fn wrong_input_choices_are_refused() {
    const fn on(input: &'static str, choices: &'static [u32]) -> InputChoices {
        InputChoices::new(input, choices)
    }
    const MIXED: &str = "some choices use it, and some do not";
    const EMPTY: &str = "with no cable it plays as on another choice, and says so";
    let refused = [
        (
            with!(&[SOURCE.input_choices(&[on("nope", &[1])])]),
            "the module has no such input",
        ),
        (
            with!(&[SOURCE.input_choices(&[CLOCK, CLOCK])]),
            "the input is given twice",
        ),
        (with!(&[SOURCE.input_choices(&[on("clock", &[3])])]), "is not offered"),
        (
            with!(&[SOURCE.held_back(&[2]).input_choices(&[on("select", &[2])])]),
            "is not offered",
        ),
        (with!(&[SOURCE.input_choices(&[on("clock", &[])])]), MIXED),
        (with!(&[SOURCE.input_choices(&[on("clock", &[0, 1, 2])])]), MIXED),
        (
            with!(&[SOURCE.input_choices(&[on("clock", &[1]).or(1, "waits")])]),
            EMPTY,
        ),
        (with!(&[SOURCE.input_choices(&[on("clock", &[1]).or(0, " ")])]), EMPTY),
    ];
    for (descriptor, reason) in refused {
        let error = Registry::new().register(descriptor).unwrap_err().to_string();
        assert!(error.contains(reason), "{error} should say {reason}");
    }
}
