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

/// The ways through a module, as cable, input, and output.
fn ways(cables: &[Carried], at: usize, inputs: &[JoinPort], outputs: &[JoinPort]) -> Vec<(usize, usize, usize)> {
    through_ports(cables, at, inputs, outputs)
        .iter()
        .map(|way| (way.cable, way.input, way.output))
        .collect()
}

/// A cable from an output marked `source`, with nothing said of its input.
fn carried(source: JoinMark, signal: SignalType) -> Carried {
    Carried::new(source, JoinMark::None, signal)
}

/// A sound goes in by the first free main input and out by the main output.
/// A control signal and a phase go by their own marks, which a join never
/// reads.
#[test]
fn one_signal_goes_through_the_ports_marked_for_it() {
    let sound = [carried(JoinMark::None, SignalType::Audio)];
    let mut mixer = ports(&[MainSound; 3]);
    mixer[0].taken = true;
    let outputs = ports(&[JoinMark::None, MainSound]);
    assert_eq!(ways(&sound, 0, &mixer, &outputs), [(0, 1, 1)]);
    for (mark, signal) in [
        (JoinMark::MainControl, SignalType::Modulation),
        (JoinMark::MainPhase, SignalType::Phase),
    ] {
        let one = ports(&[mark]);
        assert_eq!(ways(&[carried(JoinMark::None, signal)], 0, &one, &one), [(0, 0, 0)]);
        assert_eq!(ways(&sound, 0, &one, &one), [], "{mark:?} takes no sound");
        assert_eq!(pairs(&one, &one), [], "a join does not read {mark:?}");
        assert!(!mark.joins());
    }
}

/// A port that has a cable is never used, on either side.
#[test]
fn a_wired_port_is_never_used() {
    let sound = [carried(JoinMark::None, SignalType::Audio)];
    let free = ports(&[MainSound]);
    let mut wired = free.clone();
    wired[0].taken = true;
    assert_eq!(ways(&sound, 0, &free, &free).len(), 1);
    assert_eq!(ways(&sound, 0, &wired, &free), [], "a wired input");
    assert_eq!(ways(&sound, 0, &free, &wired), [], "a wired output");
}

/// The parts of a note go together, whichever of them is hit, and a part
/// that the module does not pass stays out.
#[test]
fn the_parts_of_a_note_go_through_together() {
    let note = [
        carried(NoteGate, SignalType::Gate),
        carried(NotePitch, SignalType::Pitch),
        carried(NotePressure, SignalType::Modulation),
    ];
    let player = ports(&[NotePitch, NoteGate, NoteVelocity]);
    assert_eq!(ways(&note, 0, &player, &player), [(1, 0, 0), (0, 1, 1)]);
    assert_eq!(ways(&note, 1, &player, &player), [(1, 0, 0), (0, 1, 1)]);
    assert_eq!(ways(&note, 2, &player, &player), [], "it does not pass pressure");
    assert_eq!(ways(&note[..1], 0, &player, &player), [], "a gate without its pitch");
    let glide = ports(&[NotePitch]);
    assert_eq!(ways(&note, 1, &glide, &glide), [(1, 0, 0)]);
}

/// A note's velocity is a control signal too, for a module that plays no
/// notes. Two cables with the same part each go by themselves.
#[test]
fn a_part_of_a_note_can_go_alone() {
    let slew = ports(&[JoinMark::MainControl]);
    assert_eq!(
        ways(&[carried(NoteVelocity, SignalType::Modulation)], 0, &slew, &slew),
        [(0, 0, 0)]
    );
    let glide = ports(&[NotePitch]);
    let twice = [carried(NotePitch, SignalType::Pitch); 2];
    assert_eq!(ways(&twice, 1, &glide, &glide), [(1, 0, 0)]);
}

/// A cable is a part of a note by either end, and by an end whose mark fits
/// what the cable sends: an LFO into a pitch input sends no pitch.
#[test]
fn a_cable_carries_what_its_source_sends() {
    let glide = ports(&[NotePitch]);
    let pitch = Carried::new(JoinMark::None, NotePitch, SignalType::Pitch);
    assert_eq!(ways(&[pitch], 0, &glide, &glide).len(), 1);
    let wobble = Carried::new(JoinMark::None, NotePitch, SignalType::Modulation);
    assert_eq!(ways(&[wobble], 0, &glide, &glide), []);
    let slew = ports(&[JoinMark::MainControl]);
    assert_eq!(ways(&[wobble], 0, &slew, &slew).len(), 1);
}
