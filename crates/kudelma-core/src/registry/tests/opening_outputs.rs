//! Tests for the registry's rules on an output that a parameter makes stereo
//! (stereo.md, rule 33).

use super::{param, port};
use crate::{Channels, ModuleDescriptor, ModuleRole, ParamSpec, PortSpec, Registry, SignalType};

/// A test module with these ports and parameters.
const fn module(
    inputs: &'static [PortSpec],
    outputs: &'static [PortSpec],
    params: &'static [ParamSpec],
) -> ModuleDescriptor {
    ModuleDescriptor {
        id: "test.opening",
        version: 1,
        name: "Opening",
        category: "Test",
        family: crate::Family::Interface,
        description: "",
        inputs,
        outputs,
        params,
        role: ModuleRole::Dsp(|_| unreachable!("never created")),
        panel: crate::Panel::EMPTY,
        displays: &[],
        data: &[],
        roles: &[],
    }
}

/// The registry's answer for `descriptor`: `None` when it registers, else
/// its reason.
fn refused(descriptor: &'static ModuleDescriptor) -> Option<String> {
    Registry::new()
        .register(descriptor)
        .err()
        .map(|error| error.to_string())
}

/// A port that the parameter `open` makes stereo.
const OPENS: PortSpec = port("out", SignalType::Audio).with_channels(Channels::StereoWhen("open"));

/// An ordinary parameter that starts at its lowest value may open an output.
#[test]
fn an_output_may_open_with_an_ordinary_parameter() {
    static GOOD: ModuleDescriptor = module(&[], &[OPENS], &[param("open", 0.0, 1.0, 0.0, "")]);
    assert_eq!(refused(&GOOD), None);
}

/// The registry refuses an input that opens, a parameter that the module does
/// not have, one that starts above its lowest value, one that compiles the
/// patch by itself, and a transient one.
#[test]
fn the_registry_refuses_an_opening_that_cannot_work() {
    static ON_INPUT: ModuleDescriptor = module(&[OPENS], &[], &[param("open", 0.0, 1.0, 0.0, "")]);
    static UNKNOWN: ModuleDescriptor = module(&[], &[OPENS], &[param("other", 0.0, 1.0, 0.0, "")]);
    static STARTS_OPEN: ModuleDescriptor = module(&[], &[OPENS], &[param("open", 0.0, 1.0, 0.5, "")]);
    static SHAPES_GRAPH: ModuleDescriptor = module(
        &[],
        &[OPENS],
        &[param("open", 0.0, 1.0, 0.0, "").integer().shapes_graph()],
    );
    static TRANSIENT: ModuleDescriptor =
        module(&[], &[OPENS], &[param("open", 0.0, 1.0, 0.0, "").integer().transient()]);
    for (name, descriptor, words) in [
        ("on an input", &ON_INPUT, "an input cannot be StereoWhen"),
        ("unknown", &UNKNOWN, "a parameter that the module does not have"),
        ("starts open", &STARTS_OPEN, "whose default is its lowest value"),
        ("shapes the graph", &SHAPES_GRAPH, "needs an ordinary parameter"),
        ("transient", &TRANSIENT, "needs an ordinary parameter"),
    ] {
        let reason = refused(descriptor);
        assert!(
            reason.as_deref().is_some_and(|reason| reason.contains(words)),
            "{name}: {reason:?}, not {words:?}"
        );
    }
}
