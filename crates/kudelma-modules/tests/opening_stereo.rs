//! An output that a control makes stereo while the patch plays (ADR-0114).
//!
//! A stand-in source opens while a chord sounds, with the real modules after
//! it. The ideal is the same patch, stereo from its first frame, with the same
//! hand on the same knob at the same frame. A patch that opens must play the
//! ideal bit for bit: then nothing clicked, jumped, or started again, and each
//! copy on the right carried on from the left one.
//! Spec: `docs/design/stereo.md`, An output that opens.

use crate::common::{SAMPLE_RATE, in_part, in_parts, walk_value};
use kudelma_core::{
    EngineConfig, InputRef, KudelmaError, MidiControl, ModuleDescriptor, ModuleRole, OutputRef, OutputSafety, Registry,
    create_engine, input, output, param, param_index,
};
use kudelma_modules::{ALL, distort, field, gate, io, logic};
use std::sync::Arc;

#[path = "opening_stereo/displays.rs"]
mod displays;
#[path = "opening_stereo/moved.rs"]
mod moved;
#[path = "opening_stereo/nested.rs"]
mod nested;
#[path = "opening_stereo/patch.rs"]
mod patch;
#[path = "opening_stereo/side_inputs.rs"]
mod side_inputs;
use patch::*;

/// Fails at the first frame where the two renders differ.
#[track_caller]
fn assert_same(heard: &[Vec<f32>; 2], ideal: &[Vec<f32>; 2], what: &str) {
    for (side, (heard, ideal)) in heard.iter().zip(ideal).enumerate() {
        let differs = heard.iter().zip(ideal).position(|(a, b)| a.to_bits() != b.to_bits());
        if let Some(at) = differs {
            panic!(
                "{what}: side {side} differs at frame {at}: {} for {}",
                heard[at], ideal[at]
            );
        }
    }
}

fn peak(signal: &[f32]) -> f32 {
    signal.iter().fold(0.0, |peak, x| peak.max(x.abs()))
}

fn rms(signal: &[f32]) -> f32 {
    (signal.iter().map(|x| x * x).sum::<f32>() / signal.len() as f32).sqrt()
}

/// The knob leaves 0 while a chord sounds: the patch plays what it would have
/// if it had been stereo all along.
#[test]
fn a_patch_that_opens_goes_on_as_if_it_had_always_been_stereo() {
    for after in [After::FilterReverb, After::DelayToo] {
        for block in BLOCKS {
            let mut opening = Patch::new(after, false, 256);
            let heard = opening.render(block, &mut [(AT, &mut |p| p.turn(0.6))]);
            assert!(opening.is_open());
            let ideal = Patch::new(after, true, 256).render(block, &mut [(AT, &mut |p| p.turn(0.6))]);
            assert!(peak(&ideal[0][..AT]) > 0.05, "the chord sounds");
            assert!(ideal[0][AT + 1_000..] != ideal[1][AT + 1_000..], "the sides part");
            assert_same(&heard, &ideal, &format!("{after:?} at blocks of {block}"));
        }
    }
}

/// Opening alone, with the knob still at 0, changes no sample.
#[test]
fn opening_at_zero_changes_nothing() {
    for after in [After::FilterReverb, After::DelayToo] {
        for block in BLOCKS {
            let ideal = Patch::new(after, false, 256).render(block, &mut []);
            let mut opening = Patch::new(after, false, 256);
            let heard = opening.render(
                block,
                &mut [(AT, &mut |p| {
                    p.map();
                    p.parts.controller.commit().unwrap();
                })],
            );
            assert!(opening.is_open());
            assert_same(&heard, &ideal, &format!("{after:?} at blocks of {block}"));
        }
    }
}

/// Undo of the first turn, and of the first mapping, leaves the patch stereo,
/// and it plays on as one that was always stereo.
#[test]
fn undo_leaves_the_patch_stereo() {
    let back = AT + 4_800;
    let ideal = Patch::new(After::FilterReverb, true, 256)
        .render(512, &mut [(AT, &mut |p| p.turn(0.6)), (back, &mut |p| p.turn(0.0))]);
    let mut turned = Patch::new(After::FilterReverb, false, 256);
    let heard = turned.render(
        512,
        &mut [
            (AT, &mut |p| p.turn(0.6)),
            (back, &mut |p| {
                p.turn(0.0);
                p.parts.controller.commit().unwrap();
            }),
        ],
    );
    assert!(turned.is_open());
    assert_same(&heard, &ideal, "the turn undone");

    let ideal = Patch::new(After::FilterReverb, false, 256).render(512, &mut []);
    for mover in [Mover::Midi, Mover::Assignment] {
        let mut moved = Patch::new(After::FilterReverb, false, 256);
        let heard = moved.render(
            512,
            &mut [
                (AT, &mut |p| p.add(mover)),
                (back, &mut |p| {
                    assert!(p.is_open(), "{mover:?} opens it");
                    p.remove(mover);
                }),
            ],
        );
        assert!(moved.is_open());
        assert_same(&heard, &ideal, &format!("{mover:?} undone"));
    }
}

/// A knob that rests near 0 compiles the patch once.
#[test]
fn a_knob_near_zero_compiles_once() {
    let mut patch = Patch::new(After::FilterReverb, false, 256);
    let before = patch.parts.controller.revision();
    let mut out = [[0.0; 64]; 2];
    for _ in 0..1_000 {
        for value in [1e-4, 0.0] {
            patch.turn(value);
            let [left, right] = &mut out;
            patch.parts.engine.process(left, right);
            patch.parts.controller.collect_garbage();
        }
    }
    assert_eq!(patch.parts.controller.revision(), before + 1);
    assert!(patch.is_open());
}

/// When the copies on the right do not fit, the turn is refused and the patch
/// plays on, and later edits still work.
#[test]
fn a_turn_with_no_room_for_the_copies_is_refused() {
    // Four voices of the source and of the filter, and four more modules.
    let mut patch = Patch::new(After::FilterReverb, false, 13);
    let refused = patch.parts.controller.set(patch.source, param!(OPENING, "stereo"), 0.5);
    assert!(matches!(refused, Err(KudelmaError::TooManyModules(13))), "{refused:?}");
    let node = patch.parts.controller.graph().node(patch.source).unwrap();
    assert_eq!(node.params[param_index!(OPENING, "stereo")], 0.0);
    assert!(!patch.is_open());
    patch.parts.controller.commit().unwrap();
}

/// A Pan or a Stereo Mixer plays at the level it had once the cable into it
/// opens.
#[test]
fn a_pan_after_it_keeps_its_level() {
    let mut changes = Vec::new();
    for after in [After::Pan(0.0), After::Pan(0.5), After::Mixer] {
        let closed = Patch::new(after, false, 256).render(512, &mut []);
        let heard = Patch::new(after, false, 256).render(512, &mut [(AT, &mut |p| p.turn(1e-4))]);
        for side in 0..2 {
            let level = |sides: &[Vec<f32>; 2]| rms(&sides[side][AT + 2_400..]);
            changes.push((after, side, 20.0 * (level(&heard) / level(&closed)).log10()));
        }
    }
    assert!(changes.iter().all(|(.., change)| change.abs() < 0.1), "{changes:?}");
}

/// Where a source that is always stereo joins the one that opens, the cable is
/// an ordinary stereo one before and after: opening changes no sample.
#[test]
fn opening_beside_an_always_stereo_source_changes_nothing() {
    let ideal = Patch::new(After::JoinedPan, false, 256).render(512, &mut []);
    let mut opening = Patch::new(After::JoinedPan, false, 256);
    let heard = opening.render(512, &mut [(AT, &mut |p| p.add(Mover::Midi))]);
    assert!(opening.is_open());
    assert!(peak(&ideal[0]) > 0.05);
    assert_same(&heard, &ideal, "joined");
}

/// While the knob rests, the schedule is that of a source with an ordinary
/// output, and a patch opened again at 0 has one side.
#[test]
fn a_patch_at_zero_is_mono() {
    let patch = Patch::new(After::FilterReverb, false, 256);
    let report = patch.parts.controller.last_report();
    assert!(!report.stereo_outputs.iter().any(|output| output.module == patch.source));
    assert!(report.per_channel.is_empty(), "no copy for a right side");
}

/// The Oscillators the proofs run on: each shape, whole numbers of copies and
/// one part way in, and with sync.
const OSCILLATORS: [Source; 5] = [
    Source::Oscillator {
        shape: 2.0,
        copies: 7.0,
        synced: false,
    },
    Source::Oscillator {
        shape: 0.0,
        copies: 3.4,
        synced: false,
    },
    Source::Oscillator {
        shape: 3.0,
        copies: 2.0,
        synced: false,
    },
    Source::Oscillator {
        shape: 2.0,
        copies: 5.0,
        synced: true,
    },
    Source::Oscillator {
        shape: 1.0,
        copies: 1.0,
        synced: true,
    },
];

/// The Oscillator keeps the promise of an output that opens: with Stereo at 0
/// its sides are the mono wave, to the bit, through a filter and a reverb and
/// through a Pan.
#[test]
fn the_oscillator_opens_without_a_trace() {
    for source in OSCILLATORS {
        for after in [After::FilterReverb, After::Pan(0.3)] {
            let ideal = Patch::of(source, after, false, 256).render(512, &mut []);
            assert!(peak(&ideal[0]) > 0.05);
            let mut opening = Patch::of(source, after, false, 256);
            let heard = opening.render(512, &mut [(AT, &mut |p| p.add(Mover::Midi))]);
            assert!(opening.is_open());
            assert_same(&heard, &ideal, &format!("{source:?}, {after:?}"));
        }
    }
}

/// Stereo leaves 0 while a chord sounds, at every block size: the patch plays
/// as if it had been stereo all along, and the sides part, but for one copy,
/// which stays in the middle.
#[test]
fn the_oscillator_opens_as_if_it_had_always_been_stereo() {
    for source in OSCILLATORS {
        let ideal = Patch::of(source, After::FilterReverb, true, 256).render(512, &mut [(AT, &mut |p| p.turn(1.0))]);
        for block in BLOCKS {
            let mut opening = Patch::of(source, After::FilterReverb, false, 256);
            let heard = opening.render(block, &mut [(AT, &mut |p| p.turn(1.0))]);
            assert_same(&heard, &ideal, &format!("{source:?} at blocks of {block}"));
        }
        let alone = matches!(source, Source::Oscillator { copies: 1.0, .. });
        let mid_side = |sides: &[Vec<f32>; 2]| {
            let side: Vec<f32> = sides[0].iter().zip(&sides[1]).map(|(l, r)| l - r).collect();
            rms(&side[AT + 2_400..]) / rms(&sides[0][AT + 2_400..])
        };
        let dry = Patch::of(source, After::Mixer, true, 256).render(512, &mut [(AT, &mut |p| p.turn(1.0))]);
        assert!(rms(&dry[0][AT + 2_400..]) > 0.05, "{source:?} is silent after the turn");
        assert_eq!(mid_side(&dry) == 0.0, alone, "{source:?}");
    }
}

/// A turn of Stereo and back, after its glide and the tail, gives two equal
/// sides again.
#[test]
fn back_at_zero_the_oscillator_has_two_equal_sides() {
    for source in OSCILLATORS {
        let back = AT + 4_800;
        let mut patch = Patch::of(source, After::Mixer, false, 256);
        let sides = patch.render(77, &mut [(AT, &mut |p| p.turn(1.0)), (back, &mut |p| p.turn(0.0))]);
        assert!(patch.is_open());
        // The filter still rings from the two sides for a moment.
        let apart = sides[0][back + 7_200..]
            .iter()
            .zip(&sides[1][back + 7_200..])
            .fold(0.0, |most: f32, (l, r)| most.max((l - r).abs()));
        assert!(apart < 1e-5, "{source:?}: {apart}");
    }
}

/// A jump of Stereo from one end to the other makes no click. The gains move
/// on short lines, so a jump makes no step but a bend, and without the glide
/// (rule 66) the bend is sharp. So the test takes the largest second
/// difference, on sines, against that of the wave at rest. No filter stands
/// after the Oscillator, which would hide a click.
#[test]
fn a_jump_of_stereo_does_not_click() {
    let source = Source::Oscillator {
        shape: 0.0,
        copies: 7.0,
        synced: false,
    };
    let bend = |samples: &[f32]| {
        let bends = samples.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs());
        bends.fold(0.0, f32::max)
    };
    let back = AT + 4_800;
    let mut patch = Patch::of(source, After::Bare, false, 256);
    let sides = patch.render(64, &mut [(AT, &mut |p| p.turn(1.0)), (back, &mut |p| p.turn(0.0))]);
    for side in sides {
        let rest = bend(&side[AT + 1_200..back]);
        for at in [AT, back] {
            let jump = bend(&side[at - 10..at + 1_200]);
            // At most 1.55 with the glide, and at least 1.95 without it.
            assert!(jump < 1.75 * rest, "{at}: {jump} against {rest}");
        }
    }
}

/// One module between the stand-in source, into every input it has, and the
/// output: what `port` plays while the source's knob stays at 0. With `mapped`
/// the source's output is stereo from that frame on.
fn through(descriptor: &'static ModuleDescriptor, port: usize, walked: bool, mapped: Option<usize>) -> [Vec<f32>; 2] {
    const LENGTH: usize = 9_600;
    let mut registry = Registry::new();
    kudelma_modules::register_all(&mut registry).unwrap();
    registry.register(&OPENING).unwrap();
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(SAMPLE_RATE)
    };
    let mut parts = create_engine(Arc::new(registry), config);
    let c = &mut parts.controller;
    let source = c.add_module(&OPENING).unwrap();
    c.set(source, param!(OPENING, "level"), 0.9).unwrap();
    let module = c.add_module(descriptor).unwrap();
    if walked {
        for (index, spec) in descriptor.params.iter().enumerate() {
            if !spec.is_transient() {
                c.set_param(module, index, walk_value(descriptor, spec)).unwrap();
            }
        }
    }
    let from = c.output(source, output!(OPENING, "out")).unwrap();
    for input in 0..descriptor.inputs.len() {
        c.connect(from, InputRef { module, port: input }).unwrap();
    }
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    let to = c.input(out, input!(io::AUDIO_OUT, "in")).unwrap();
    c.connect(OutputRef { module, port }, to).unwrap();
    c.commit().unwrap();
    let mut sides = [vec![0.0; LENGTH], vec![0.0; LENGTH]];
    let [left, right] = &mut sides;
    for at in (0..LENGTH).step_by(480) {
        if mapped == Some(at) {
            let knob = MidiControl {
                channel: 0,
                controller: 20,
            };
            parts
                .controller
                .map_midi(knob, source, param_index!(OPENING, "stereo"))
                .unwrap();
            parts.controller.commit().unwrap();
        }
        let range = at..at + 480;
        parts.engine.process(&mut left[range.clone()], &mut right[range]);
    }
    sides
}

/// The modules that draw random values of their own, so a right side plays
/// other values than the left (stereo.md, rule 15). Their left side alone is
/// held to the mono cable.
const SEEDED: [&ModuleDescriptor; 4] = [
    &distort::reducer::REDUCER,
    &logic::SHIFT_REGISTER,
    &field::VORONOI,
    &gate::MARKOV,
];

in_parts!(
    /// Every module plays the same, bit for bit, on a cable that a control
    /// opened and has not moved as on a mono one: from the first frame, and
    /// from the frame where it opens.
    every_module_hears_an_opened_cable_as_mono,
    |part| {
        let mut different = Vec::new();
        let modules = ALL.iter().copied().filter(|d| {
            matches!(
                d.role,
                ModuleRole::Dsp(_) | ModuleRole::Mixer(_) | ModuleRole::Blend(_) | ModuleRole::Notes(_)
            ) && !d.inputs.is_empty()
                && !d.outputs.is_empty()
        });
        for descriptor in in_part(modules, part) {
            for walked in [false, true] {
                for port in 0..descriptor.outputs.len() {
                    let mono = through(descriptor, port, walked, None);
                    for mapped in [0, 4_800] {
                        let opened = through(descriptor, port, walked, Some(mapped));
                        let sides = if SEEDED.iter().any(|seeded| seeded.id == descriptor.id) {
                            1
                        } else {
                            2
                        };
                        for side in 0..sides {
                            let at =
                                (0..mono[side].len()).find(|&i| mono[side][i].to_bits() != opened[side][i].to_bits());
                            let error: Vec<f32> = mono[side].iter().zip(&opened[side]).map(|(a, b)| a - b).collect();
                            if let Some(at) = at {
                                let output = descriptor.outputs[port].name;
                                let peaks = (peak(&error), peak(&mono[side]));
                                different.push((descriptor.id, output, walked, mapped, side, at, peaks));
                            }
                        }
                    }
                }
            }
        }
        for line in &different {
            println!("DIFF {line:?}");
        }
        assert!(different.is_empty());
    }
);
