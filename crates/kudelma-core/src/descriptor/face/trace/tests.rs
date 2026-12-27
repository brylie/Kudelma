//! Tests of the registry's rules for a time trace's handles.

use super::*;
use crate::module::{Module, PortIo, ProcessContext};
use crate::{Handle, ModuleDescriptor};

/// Does nothing: only the descriptor is read.
struct Silent;

impl Module for Silent {
    fn process(&mut self, _ctx: &ProcessContext<'_>, _io: &mut PortIo<'_>) {}
}

/// A module with no ports and no parameters.
static MODULE: ModuleDescriptor = ModuleDescriptor {
    id: "test.trace",
    version: 1,
    name: "Trace",
    category: "Test",
    family: crate::Family::Interface,
    description: "A module for the time trace's checks.",
    inputs: &[],
    outputs: &[],
    params: &[],
    role: crate::ModuleRole::Dsp(|_| Box::new(Silent)),
    panel: crate::Panel::new(6, 3, &[]),
    displays: &[],
    data: &[],
    roles: &[],
};

/// A module's marks with a handle on `gain`, on line 0.
fn placed(_: &[f32]) -> Vec<TraceMark> {
    vec![TraceMark::handle(0, 0.0, "gain", 0)]
}

/// The error of a trace whose only line reads an input, adding `plus` where it
/// is set, with these handles and marks.
fn check(plus: bool, handles: &'static [Handle], marks: TraceMarks) -> Result<(), String> {
    let line = TraceLine::input("in");
    let line = if plus { line.plus("gain") } else { line };
    let draw = TraceDraw {
        lines: Box::leak(Box::new([line])),
        range: None,
        marks,
    };
    let face = crate::FaceSpec {
        kind: crate::FaceKind::TimeTrace,
        handles,
        reads: &[],
        mode: None,
        draws: crate::FaceDraw::TimeTrace(draw),
    };
    draw.check_handles(&MODULE, &face)
}

/// A handle needs one place among the marks, on a line that adds a set value;
/// it goes up and down only, and a place needs its handle.
#[test]
fn a_time_traces_handle_needs_one_place_on_a_set_level() {
    static LEVEL: [Handle; 1] = [Handle::level("gain")];
    static ALONG: [Handle; 1] = [Handle::along("gain")];
    assert_eq!(check(true, &LEVEL, placed), Ok(()));
    let refused = |result: Result<(), String>, expected: &str| {
        let error = result.unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    refused(check(true, &ALONG, placed), "across is time");
    refused(check(true, &LEVEL, no_marks), "not one place");
    refused(check(false, &LEVEL, placed), "follows no set level");
    refused(check(true, &[], placed), "does not name");
}
