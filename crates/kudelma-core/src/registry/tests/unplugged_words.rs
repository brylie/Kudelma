//! Tests for what an unplugged input plays by a mode, with a parameter's value in
//! its words, and for the words of a cable (port-and-parameter-text.md).

use super::{param, port};
use crate::{ModuleDescriptor, ModuleRole, Registry};

/// The input whose words the tests read.
const INPUTS: &[crate::PortSpec] =
    &[port("phase", crate::SignalType::Phase).with_default(crate::PortDefault::BarPhase)];

/// A mode with two choices.
const MODE: crate::ParamSpec = param("mode", 0.0, 1.0, 0.0, "").integer().choices(&["A", "B"]);

/// A descriptor with [`INPUTS`] and these parameters, and what the registry says
/// of it.
macro_rules! with {
    ($params:expr) => {{
        static DESCRIPTOR: ModuleDescriptor = ModuleDescriptor {
            id: "test.unplugged-words",
            version: 1,
            name: "Unplugged words",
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
        let said = Registry::new().register(&DESCRIPTOR).map_err(|error| error.to_string());
        (&DESCRIPTOR, said)
    }};
}

/// `{bars}` in the words is the parameter's value in its own words, or its
/// default where no value is given, and a cable has the words it was given. A
/// name that is no parameter is refused.
#[test]
fn unplugged_words_say_a_parameters_value() {
    let (descriptor, result) = with!(&[
        MODE.unplugged("phase", &["one turn in {bars}", ""], &[])
            .cable_does("plays the phrase"),
        param("bars", 1.0, 8.0, 2.0, "bars").integer().reads_whole("bar"),
    ]);
    assert_eq!(result, Ok(()));
    assert_eq!(descriptor.unplugged_text(0, &[]), "one turn in 2 bars", "the default");
    assert_eq!(descriptor.unplugged_text(0, &[0.0, 1.0]), "one turn in 1 bar");
    assert_eq!(descriptor.cabled_text(0), Some("plays the phrase"));
    let (_, refused) = with!(&[MODE.unplugged("phase", &["", "in {bars}"], &[])]);
    assert!(refused.unwrap_err().contains("name no parameter"));
}

/// A choice in braces reads as its name, not as its number.
#[test]
fn unplugged_words_say_the_name_of_a_choice() {
    let (descriptor, result) = with!(&[MODE.unplugged("phase", &["{mode}, on its own", "{mode}"], &[])]);
    assert_eq!(result, Ok(()));
    assert_eq!(descriptor.unplugged_text(0, &[]), "A, on its own", "the default");
    assert_eq!(descriptor.unplugged_text(0, &[1.0]), "B");
}

/// What a mode says an unplugged input plays (ADR-0066): an input the
/// module has, a parameter with choice names, one entry per choice name,
/// unused names the module has, each only an input or only a parameter,
/// and one parameter per input.
/// `unplugged_text` follows the choice, and the input's default where the
/// entry is empty; `cabled_text` and `cable_unused_text` say what a cable
/// does.
#[test]
fn checks_and_reads_what_an_unplugged_input_plays() {
    macro_rules! with {
        ($params:expr) => {{
            static DESCRIPTOR: ModuleDescriptor = ModuleDescriptor {
                id: "test.unplugged",
                version: 1,
                name: "Unplugged",
                category: "Test",
                family: crate::Family::Interface,
                description: "",
                inputs: &[
                    port("phase", crate::SignalType::Phase).with_default(crate::PortDefault::BarPhase),
                    port("clock", crate::SignalType::Gate),
                ],
                outputs: &[],
                params: $params,
                role: ModuleRole::Dsp(|_| unreachable!("never created")),
                panel: crate::Panel::EMPTY,
                displays: &[],
                data: &[],
                roles: &[],
            };
            (
                &DESCRIPTOR,
                Registry::new().register(&DESCRIPTOR).map_err(|error| error.to_string()),
            )
        }};
    }
    const MODE: crate::ParamSpec = param("mode", 0.0, 1.0, 0.0, "").integer().choices(&["A", "B"]);
    let (descriptor, result) = with!(&[
        MODE.unplugged("phase", &["", "runs at its own rate"], &["clock", "rate"]),
        param("rate", 0.0, 1.0, 0.0, ""),
        param("depth", 0.0, 1.0, 0.0, ""),
    ]);
    assert_eq!(result, Ok(()));
    assert_eq!(descriptor.unplugged_text(0, &[0.0]), "reads bar phase");
    assert_eq!(descriptor.unplugged_text(0, &[1.0]), "runs at its own rate");
    assert_eq!(
        descriptor.unplugged_text(0, &[]),
        "reads bar phase",
        "the default choice"
    );
    assert_eq!(
        descriptor.unplugged_text(0, &[7.0]),
        "runs at its own rate",
        "a value past the last choice is the last choice"
    );
    assert_eq!(descriptor.unplugged_text(2, &[1.0]), "", "no such input");
    assert_eq!(descriptor.cabled_text(0), Some("drives the module in every mode"));
    assert_eq!(descriptor.cabled_text(1), None, "no mode reads the clock");
    let unused = "Not used while a phase cable is connected";
    for name in ["mode", "rate", "clock"] {
        assert_eq!(
            descriptor.cable_unused_text(name, |i| i == 0).as_deref(),
            Some(unused),
            "{name}"
        );
        assert_eq!(descriptor.cable_unused_text(name, |_| false), None, "{name}, unplugged");
    }
    assert_eq!(descriptor.cable_unused_text("depth", |_| true), None, "not listed");
    let refused = [
        (with!(&[MODE.unplugged("nope", &["", "x"], &[])]).1, "no such input"),
        (
            with!(&[MODE.unplugged("phase", &["x"], &[])]).1,
            "one entry for each choice",
        ),
        (
            with!(&[param("plain", 0.0, 1.0, 0.0, "").unplugged("phase", &[], &[])]).1,
            "no choice names needs one entry",
        ),
        (
            with!(&[param("plain", 0.0, 1.0, 0.0, "").sets_unplugged("phase", &[" "], "x", &[])]).1,
            "no choice names needs one entry, not empty",
        ),
        (
            with!(&[param("plain", 0.0, 1.0, 0.0, "").sets_unplugged("phase", &["x", "y"], "x", &[])]).1,
            "no choice names needs one entry",
        ),
        (
            with!(&[param("plain", 0.0, 1.0, 0.0, "").sets_unplugged("phase", &["x"], "", &[])]).1,
            "needs words for what a cable does",
        ),
        (
            with!(&[MODE.sets_unplugged("phase", &["x"], "y", &[])]).1,
            "needs one entry for each choice name",
        ),
        (
            with!(&[MODE.unplugged("phase", &["", "x"], &["nope"])]).1,
            "no input or parameter `nope`",
        ),
        (
            with!(&[
                MODE.unplugged("phase", &["", "x"], &["clock"]),
                param("clock", 0.0, 1.0, 0.0, "")
            ])
            .1,
            "`clock` is both an input and a parameter",
        ),
        (
            with!(&[
                MODE.unplugged("phase", &["", "x"], &[]),
                param("other", 0.0, 1.0, 0.0, "")
                    .integer()
                    .choices(&["A", "B"])
                    .unplugged("phase", &["", "y"], &[])
            ])
            .1,
            "another parameter already says",
        ),
    ];
    for (result, expected) in refused {
        let error = result.expect_err(expected);
        assert!(error.contains(expected), "{error}");
    }
}
