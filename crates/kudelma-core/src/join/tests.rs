//! Tests of the matching of two modules' ports (`docs/design/join.md`).

use super::*;
use crate::{Channels, PortDefault, PortRange};

/// Free ports with these marks, in order.
fn ports(marks: &[JoinMark]) -> Vec<JoinPort> {
    marks
        .iter()
        .enumerate()
        .map(|(index, &mark)| JoinPort {
            index,
            mark,
            taken: false,
        })
        .collect()
}

/// The cables as pairs of output and input indices.
fn pairs(outputs: &[JoinPort], inputs: &[JoinPort]) -> Vec<(usize, usize)> {
    join_cables(outputs, inputs)
        .iter()
        .map(|cable| (cable.output, cable.input))
        .collect()
}

/// A port with this name and signal.
const fn spec(name: &'static str, signal: SignalType) -> PortSpec {
    PortSpec {
        name,
        label: name,
        signal,
        description: "A test port.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

use JoinMark::{MainSound, NoteGate, NotePitch, NotePressure, NoteVelocity};

/// Only the parts that both sides have are joined, each to its own mark
/// wherever it stands in the list.
#[test]
fn a_note_joins_the_parts_both_sides_have() {
    let notes = ports(&[NotePitch, NoteGate, NoteVelocity]);
    let turned = ports(&[JoinMark::None, NoteVelocity, NotePitch, NoteGate, NotePressure]);
    assert_eq!(pairs(&notes, &turned), [(0, 2), (1, 3), (2, 1)]);
    assert_eq!(pairs(&notes, &ports(&[NoteGate])), [(1, 0)]);
    assert_eq!(pairs(&notes, &ports(&[MainSound])), []);
}

/// One input of the set with a cable means no join at all, and a cable on
/// an input outside the set does not matter.
#[test]
fn a_taken_input_refuses_the_whole_set() {
    let notes = ports(&[NotePitch, NoteGate]);
    let mut inputs = ports(&[NotePitch, NoteGate, JoinMark::None]);
    inputs[2].taken = true;
    assert_eq!(pairs(&notes, &inputs).len(), 2);
    inputs[1].taken = true;
    assert_eq!(pairs(&notes, &inputs), []);
}

/// Inputs with the same mark are filled in order, and a full row is never
/// mixed with another.
#[test]
fn repeated_marks_fill_row_by_row() {
    let mut mixer = ports(&[MainSound; 4]);
    mixer[0].taken = true;
    mixer[1].taken = true;
    assert_eq!(pairs(&ports(&[MainSound]), &mixer), [(0, 2)]);
    for port in &mut mixer {
        port.taken = true;
    }
    assert_eq!(pairs(&ports(&[MainSound]), &mixer), []);

    let mut two_rows = ports(&[NotePitch, NoteGate, NotePitch, NoteGate]);
    two_rows[1].taken = true;
    assert_eq!(pairs(&ports(&[NotePitch, NoteGate]), &two_rows), [(0, 2), (1, 3)]);
}

/// Notes come before sound, one set at a time. Where the note's input has a
/// cable nothing is offered: a player who asks for notes gets no sound.
#[test]
fn notes_come_before_sound() {
    let both = ports(&[MainSound, NoteGate]);
    assert_eq!(pairs(&both, &both), [(1, 1)]);
    let mut full = both.clone();
    full[1].taken = true;
    assert_eq!(pairs(&both, &full), []);
}

/// A lone audio port is the main sound without a mark; one of several is
/// not, and a mark decides over the count.
#[test]
fn a_lone_audio_port_is_the_main_sound() {
    let (audio, gate) = (spec("in", SignalType::Audio), spec("gate", SignalType::Gate));
    assert_eq!(port_marks(&[gate, audio], &[(0, NoteGate)]), [NoteGate, MainSound]);
    assert_eq!(port_marks(&[audio, audio], &[]), [JoinMark::None; 2]);
    assert_eq!(
        port_marks(&[audio, audio], &[(1, MainSound)]),
        [JoinMark::None, MainSound]
    );
}

/// A module with a gate and two sounds on each side.
static TWO_SOUNDS: ModuleDescriptor = ModuleDescriptor {
    id: "test.two-sounds",
    version: 1,
    name: "Two sounds",
    category: "Test",
    family: crate::Family::Interface,
    description: "A test module.",
    inputs: &[
        spec("gate", SignalType::Gate),
        spec("a", SignalType::Audio),
        spec("b", SignalType::Audio),
    ],
    outputs: &[
        spec("gate", SignalType::Gate),
        spec("a", SignalType::Audio),
        spec("b", SignalType::Audio),
    ],
    params: &[],
    role: crate::ModuleRole::Dsp(|_| unreachable!("never created")),
    panel: crate::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// Marks for the test module that fit it: one gate, and two rows of sound.
static GOOD: JoinMarks = JoinMarks {
    module: &TWO_SOUNDS,
    inputs: &[(0, NoteGate), (1, MainSound), (2, MainSound)],
    outputs: &[(2, MainSound)],
};

/// The faults the registry refuses: a port that is not there, one listed
/// twice, a mark that does not fit the signal, and two main outputs.
#[test]
fn marks_that_do_not_fit_the_module_are_faults() {
    assert_eq!(GOOD.fault(), None);
    let fault = |inputs: &'static [MarkedPort], outputs: &'static [MarkedPort]| {
        let marks = JoinMarks {
            module: &TWO_SOUNDS,
            inputs,
            outputs,
        };
        marks.fault().unwrap_or_default()
    };
    assert!(fault(&[(3, NoteGate)], &[]).contains("not there"));
    assert!(fault(&[(1, MainSound), (1, MainSound)], &[]).contains("two join marks"));
    assert!(fault(&[(0, NotePitch)], &[]).contains("cannot be"));
    assert!(fault(&[], &[(0, JoinMark::None)]).contains("cannot be"));
    assert!(fault(&[], &[(1, MainSound), (2, MainSound)]).contains("repeats"));
}

/// The registry gives a module's marks, and takes them once, for a module
/// it has.
#[test]
fn the_registry_keeps_the_marks_of_its_modules() {
    let mut registry = Registry::new();
    assert!(registry.mark_joins(&GOOD).is_err(), "not registered");
    registry.register(&TWO_SOUNDS).unwrap();
    assert_eq!(registry.input_marks(&TWO_SOUNDS), [JoinMark::None; 3]);
    registry.mark_joins(&GOOD).unwrap();
    assert_eq!(registry.input_marks(&TWO_SOUNDS), [NoteGate, MainSound, MainSound]);
    assert_eq!(
        registry.output_marks(&TWO_SOUNDS),
        [JoinMark::None, JoinMark::None, MainSound]
    );
    assert!(registry.mark_joins(&GOOD).is_err(), "given twice");
}
