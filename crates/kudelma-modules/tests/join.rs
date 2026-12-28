//! Which cables a join makes between two modules, from the marks on their
//! ports (`docs/design/join.md`).

use kudelma_core::{JoinMark, JoinPort, ModuleDescriptor, PortSpec, SignalType, join_cables};
use kudelma_modules::{display, dynamics, env, filter, midi, mix, note, osc, route, seq, voice};
use std::collections::BTreeSet;

/// The modules with several audio inputs and none marked as the main one,
/// each with the reason.
const NO_MAIN_INPUT: &[(&ModuleDescriptor, &str)] = &[
    (&display::XY, "X and Y are two axes of one picture"),
    (&mix::MID_SIDE_JOIN, "Mid and Side are two parts of one sound"),
    (&mix::JOIN, "Left and Right are two sides of one sound"),
];

/// The modules with several audio outputs and none marked as the main one,
/// each with the reason.
const NO_MAIN_OUTPUT: &[(&ModuleDescriptor, &str)] = &[
    (&display::XY, "X and Y are two axes of one picture"),
    (&filter::CROSSOVER, "each output is one band of the sound"),
    (&filter::hilbert::HILBERT, "the two outputs are used as a pair"),
    (&mix::MID_SIDE_SPLIT, "Mid and Side are two parts of one sound"),
    (&mix::SPLIT, "Left and Right are two sides of one sound"),
    (&route::DISTRIBUTOR, "a trigger picks the output the sound leaves by"),
    (&route::MATRIX, "the player chooses what each output carries"),
    (&voice::SPLIT, "each output is one voice"),
];

/// The cables from one module to another, as pairs of port names, with a
/// cable already in each input of `taken`.
fn cables(from: &ModuleDescriptor, to: &ModuleDescriptor, taken: &[&str]) -> Vec<(&'static str, &'static str)> {
    let registry = kudelma_modules::registry();
    let ports = |specs: &[PortSpec], marks: Vec<JoinMark>, taken: &[&str]| -> Vec<JoinPort> {
        marks
            .into_iter()
            .enumerate()
            .map(|(index, mark)| JoinPort {
                index,
                mark,
                taken: taken.contains(&specs[index].name),
            })
            .collect()
    };
    let outputs = ports(from.outputs, registry.output_marks(from), &[]);
    let inputs = ports(to.inputs, registry.input_marks(to), taken);
    join_cables(&outputs, &inputs)
        .iter()
        .map(|cable| (from.outputs[cable.output].name, to.inputs[cable.input].name))
        .collect()
}

/// Every module with several audio inputs or outputs marks its main ones,
/// or is listed with the reason it has none. A listed module that gains a
/// mark, or goes, must leave the list. An internal module is never on the
/// canvas, so it needs neither.
#[test]
fn every_module_with_several_sounds_says_which_is_the_main_one() {
    let registry = kudelma_modules::registry();
    let mut wrong = Vec::new();
    for (side, listed) in [("inputs", NO_MAIN_INPUT), ("outputs", NO_MAIN_OUTPUT)] {
        let unmarked: Vec<&str> = registry
            .browsable()
            .filter(|d| {
                let (ports, marks) = if side == "inputs" {
                    (d.inputs, registry.input_marks(d))
                } else {
                    (d.outputs, registry.output_marks(d))
                };
                ports.iter().filter(|p| p.signal == SignalType::Audio).count() > 1
                    && !marks.contains(&JoinMark::MainSound)
            })
            .map(|d| d.id)
            .collect();
        for id in &unmarked {
            if !listed.iter().any(|(known, _)| known.id == *id) {
                wrong.push(format!("{id}: mark its main {side}, or list it with a reason"));
            }
        }
        for (module, _) in listed {
            if !unmarked.contains(&module.id) {
                wrong.push(format!("{}: take it off the list of {side}", module.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every module with a pitch and a gate on one side marks both as a note's,
/// and a velocity, a pressure, or a timbre there too. So a new module that takes or sends notes is not forgotten.
#[test]
fn every_module_with_a_note_says_so() {
    let registry = kudelma_modules::registry();
    let parts = [
        ("pitch", JoinMark::NotePitch),
        ("gate", JoinMark::NoteGate),
        ("velocity", JoinMark::NoteVelocity),
        ("pressure", JoinMark::NotePressure),
        ("timbre", JoinMark::NoteTimbre),
    ];
    let mut unmarked = BTreeSet::new();
    for d in registry.browsable() {
        for (ports, marks) in [
            (d.inputs, registry.input_marks(d)),
            (d.outputs, registry.output_marks(d)),
        ] {
            let at = |name: &str| ports.iter().position(|port| port.name == name);
            if at("pitch").is_none() || at("gate").is_none() {
                continue;
            }
            for (name, mark) in parts {
                if at(name).is_some_and(|index| marks[index] != mark) {
                    unmarked.insert((d.id, name));
                }
            }
        }
    }
    assert!(unmarked.is_empty(), "mark these: {unmarked:?}");
}

/// The note chain of the acceptance criteria, and the parts an Envelope and
/// an Oscillator take. The Chord Sequencer has no Velocity to join, and
/// neither it nor the Arpeggiator has Pressure or Timbre.
#[test]
fn notes_join_the_parts_both_modules_use() {
    let three = [("pitch", "pitch"), ("gate", "gate"), ("velocity", "velocity")];
    assert_eq!(cables(&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &[]), three[..2]);
    assert_eq!(cables(&note::ARPEGGIATOR, &voice::ASSIGN, &[]), three);
    assert_eq!(cables(&voice::ASSIGN, &voice::ASSIGN, &[]).len(), 5);
    assert_eq!(cables(&midi::NOTE_IN, &note::HOLD, &[]).len(), 5);
    assert_eq!(cables(&note::ARPEGGIATOR, &env::ENVELOPE, &[]), [("gate", "gate")]);
    assert_eq!(cables(&note::ARPEGGIATOR, &osc::OSCILLATOR, &[]), [("pitch", "pitch")]);
}

/// The pitch of a filter moves its cutoff, which a player who joins notes
/// does not expect.
#[test]
fn a_note_does_not_join_a_filter() {
    assert_eq!(cables(&note::ARPEGGIATOR, &filter::SVF, &[]), []);
}

/// A third Oscillator goes into In 3 of a Mixer.
#[test]
fn sound_takes_the_first_free_input_of_a_mixer() {
    assert_eq!(cables(&osc::OSCILLATOR, &mix::MIXER, &["in1", "in2"]), [("out", "in3")]);
    assert_eq!(
        cables(&osc::OSCILLATOR, &dynamics::DYNAMICS, &["in"]),
        [],
        "the sidechain is never filled"
    );
}

/// A second source of notes goes into Note Join's second side.
#[test]
fn a_second_source_joins_the_second_side() {
    let side_1 = [("pitch", "pitch1"), ("gate", "gate1"), ("velocity", "velocity1")];
    let side_2 = [("pitch", "pitch2"), ("gate", "gate2"), ("velocity", "velocity2")];
    assert_eq!(cables(&seq::NOTE_CYCLE, &note::JOIN, &[]), side_1);
    let taken = ["pitch1", "gate1", "velocity1"];
    assert_eq!(cables(&seq::NOTE_CYCLE, &note::JOIN, &taken), side_2);
}

/// After a source with no velocity on side 1, the second source's velocity
/// still goes to side 2, with its own pitch and gate.
#[test]
fn a_velocity_never_joins_the_other_side() {
    let side_2 = [("pitch", "pitch2"), ("gate", "gate2"), ("velocity", "velocity2")];
    assert_eq!(cables(&seq::NOTE_CYCLE, &note::JOIN, &["pitch1", "gate1"]), side_2);
}
