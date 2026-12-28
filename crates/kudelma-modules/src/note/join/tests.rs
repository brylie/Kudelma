//! Unit tests for the parts of Note Join that a patch cannot reach: what a
//! side holds before its first finite value, and a mode out of range.

use super::{JOIN, Join};
use kudelma_core::{Channels, PortDefault};

/// Every port is a bundle, and before a finite value has come in, each side
/// holds the defaults that its own ports declare.
#[test]
fn each_side_starts_from_the_defaults_of_its_own_ports() {
    for port in JOIN.inputs.iter().chain(JOIN.outputs) {
        assert_eq!(port.channels, Channels::Voices, "{}", port.name);
    }
    for (ports, constant) in Join::NOTE_INPUTS.into_iter().zip(Join::DEFAULTS) {
        let held = Join::defaults(ports);
        assert_eq!(held, constant);
        for (index, value) in [(ports.pitch, held.pitch), (ports.velocity, held.velocity)] {
            let port = &JOIN.inputs[index];
            let PortDefault::Value(declared) = port.default else {
                panic!("{} has a fixed-value default", port.name);
            };
            assert_eq!(value, declared, "{}", port.name);
        }
    }
}

/// A mode that is not a number is the default, and one out of range is the
/// nearest choice.
#[test]
fn a_mode_is_always_one_of_the_three_choices() {
    assert_eq!(Join::mode_from(f32::NAN), JOIN.params[Join::MODE].default as usize);
    assert_eq!(Join::mode_from(f32::NEG_INFINITY), 0);
    assert_eq!(Join::mode_from(1.4), 1);
    assert_eq!(Join::mode_from(f32::INFINITY), 2);
}
