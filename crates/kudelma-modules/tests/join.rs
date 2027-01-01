//! Which cables a join makes between two modules, from the marks on their
//! ports (`docs/design/join.md`).

use kudelma_core::{Carried, JoinMark, JoinPort, ModuleDescriptor, PortSpec, SignalType, join_cables, through_ports};
use kudelma_modules::{
    display, dynamics, env, filter, level, math, midi, mix, note, osc, phase, pitch, rand, route, voice,
};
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

/// The ids of the modules that could go into a cable that carries `carried`.
fn fitting(carried: &[Carried]) -> Vec<&'static str> {
    let registry = kudelma_modules::registry();
    let free = |marks: Vec<JoinMark>| -> Vec<JoinPort> {
        let port = |(index, mark)| JoinPort {
            index,
            mark,
            taken: false,
        };
        marks.into_iter().enumerate().map(port).collect()
    };
    registry
        .browsable()
        .filter(|d| {
            let (inputs, outputs) = (free(registry.input_marks(d)), free(registry.output_marks(d)));
            !through_ports(carried, 0, &inputs, &outputs).is_empty()
        })
        .map(|d| d.id)
        .collect()
}

/// What goes into a cable with no mark on either end, by the kind of signal
/// (insert-on-cable.md, rules 14 to 17). The modules that shape one control
/// signal or one phase are listed whole, so a new one is a choice. An
/// Oscillator has a sound input for its FM and is no effect.
#[test]
fn a_cable_takes_the_modules_that_pass_its_signal() {
    let plain = |signal| fitting(&[Carried::new(JoinMark::None, JoinMark::None, signal)]);
    let sound = plain(SignalType::Audio);
    for effect in [&filter::SVF, &mix::MIXER, &dynamics::DYNAMICS, &display::SCOPE] {
        assert!(sound.contains(&effect.id), "{} goes into a sound cable", effect.id);
    }
    for other in [&osc::OSCILLATOR, &filter::CROSSOVER, &env::ENVELOPE, &note::ARPEGGIATOR] {
        assert!(!sound.contains(&other.id), "{} does not", other.id);
    }
    let whole: [(SignalType, &[&ModuleDescriptor]); 3] = [
        (
            SignalType::Modulation,
            &[
                &level::CLAMP,
                &level::REMAP,
                &level::SCALE,
                &level::SLEW,
                &math::CONVERT,
                &rand::SAMPLE_HOLD,
            ],
        ),
        (
            SignalType::Phase,
            &[&phase::SCALE, &phase::SHIFT, &phase::MIRROR, &phase::WARP],
        ),
        (SignalType::Pitch, &[&pitch::GLIDE, &pitch::MATH, &pitch::QUANTISE]),
    ];
    for (signal, modules) in whole {
        let listed: BTreeSet<&str> = modules.iter().map(|module| module.id).collect();
        let found: BTreeSet<&str> = plain(signal).into_iter().collect();
        assert_eq!(found, listed, "{signal:?}");
    }
    assert!(plain(SignalType::Gate).is_empty(), "an Envelope's End is a late gate");
}

/// A note's gate alone offers nothing. With its pitch there too, the modules
/// that play both fit, and still the ones that take a pitch alone.
#[test]
fn a_module_that_plays_notes_needs_the_pitch_and_the_gate() {
    let part = |mark, signal| Carried::new(mark, JoinMark::None, signal);
    let (pitch, gate) = (
        part(JoinMark::NotePitch, SignalType::Pitch),
        part(JoinMark::NoteGate, SignalType::Gate),
    );
    assert!(fitting(&[gate]).is_empty());
    assert!(!fitting(&[pitch]).contains(&note::ARPEGGIATOR.id));
    let both = fitting(&[pitch, gate]);
    assert!(both.contains(&note::ARPEGGIATOR.id) && both.contains(&pitch::GLIDE.id));
    assert!(
        !fitting(&[gate, pitch]).contains(&pitch::GLIDE.id),
        "the gate does not pass it"
    );
}
