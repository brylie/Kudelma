//! An ordinary stereo cable into another input of a module that a control makes
//! run twice (stereo.md, rule 32): the module still reads the mean.

use super::patch::*;
use super::{assert_same, peak};
use kudelma_core::{
    Graph, InputKey, ModuleDescriptor, ModuleId, OutputKey, OutputRef, input, output, param, param_index,
};
use kudelma_modules::{filter::SVF, level::AMP, math, mix, voice};

/// The Oscillator with 7 copies of a saw.
const SOURCE: Source = Source::Oscillator {
    shape: 2.0,
    copies: 7.0,
    synced: false,
};

/// What the ordinary stereo cable moves on the module after the source.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Moved {
    /// The cutoff of a filter, by a cable. Sides 0.1 apart are one octave.
    Cutoff,
    /// The cutoff of a filter, by an assignment (rule 17).
    CutoffKnob,
    /// The level of an Amplifier, by a cable.
    Level,
}

const MOVED: [Moved; 3] = [Moved::Cutoff, Moved::CutoffKnob, Moved::Level];

/// The one module of a type in a patch.
fn find(graph: &Graph, descriptor: &ModuleDescriptor) -> ModuleId {
    let mut nodes = graph.nodes();
    nodes.find(|(_, node)| node.descriptor.id == descriptor.id).unwrap().0
}

/// Two constants, `middle` less and plus half of `apart`, on one stereo cable.
fn sides(patch: &mut Patch, middle: f32, apart: f32) -> OutputRef {
    let c = &mut patch.parts.controller;
    let join = c.add_module(&mix::JOIN).unwrap();
    for (side, value) in [
        (input!(mix::JOIN, "left"), middle - apart / 2.0),
        (input!(mix::JOIN, "right"), middle + apart / 2.0),
    ] {
        let constant = c.add_module(&math::CONSTANT).unwrap();
        c.set(constant, param!(math::CONSTANT, "value"), value).unwrap();
        c.connect_ports(constant, output!(math::CONSTANT, "out"), join, side)
            .unwrap();
    }
    c.output(join, output!(mix::JOIN, "out")).unwrap()
}

/// Puts `descriptor` between the source and the Voice Merge after it.
fn insert(patch: &mut Patch, descriptor: &'static ModuleDescriptor, into: InputKey, out: OutputKey) -> ModuleId {
    let c = &mut patch.parts.controller;
    let merge = find(c.graph(), &voice::MERGE);
    let to = c.input(merge, input!(voice::MERGE, "in")).unwrap();
    let from = c.graph().source_of(to).unwrap();
    let module = c.add_module(descriptor).unwrap();
    let into = c.input(module, into).unwrap();
    c.connect(from, into).unwrap();
    let out = c.output(module, out).unwrap();
    c.connect(out, to).unwrap();
    module
}

/// The source into the module that `moved` names, whose other input reads a
/// stereo cable with its sides `apart`. With `joined` a source that is always
/// stereo, here a silent one, is added to the source first.
fn patch(moved: Moved, apart: f32, joined: bool) -> Patch {
    let mut patch = Patch::of(SOURCE, After::Bare, false, 256);
    if joined {
        let add = insert(
            &mut patch,
            &math::ADD,
            input!(math::ADD, "a"),
            output!(math::ADD, "out"),
        );
        let silent = sides(&mut patch, 0.0, 0.0);
        let c = &mut patch.parts.controller;
        let second = c.input(add, input!(math::ADD, "b")).unwrap();
        c.connect(silent, second).unwrap();
    }
    if moved == Moved::Level {
        let amp = insert(&mut patch, &AMP, input!(AMP, "in"), output!(AMP, "out"));
        let from = sides(&mut patch, 0.5, apart);
        let c = &mut patch.parts.controller;
        let level = c.input(amp, input!(AMP, "level")).unwrap();
        c.connect(from, level).unwrap();
    } else {
        let filter = insert(&mut patch, &SVF, input!(SVF, "in"), output!(SVF, "low_pass"));
        let from = sides(&mut patch, 0.0, apart);
        let c = &mut patch.parts.controller;
        c.set(filter, param!(SVF, "cutoff"), 700.0).unwrap();
        c.set(filter, param!(SVF, "resonance"), 0.7).unwrap();
        if moved == Moved::Cutoff {
            let cutoff = c.input(filter, input!(SVF, "cutoff")).unwrap();
            c.connect(from, cutoff).unwrap();
        } else {
            c.add_assignment(from, filter, param_index!(SVF, "cutoff"), 1.0)
                .unwrap();
        }
    }
    patch.parts.controller.commit().unwrap();
    assert!(!patch.is_open());
    patch
}

/// The output opens with Stereo at 0, by a mapping or by a turn and back, and
/// no sample changes at any block size.
#[test]
fn opening_at_zero_keeps_the_mean_of_a_stereo_cable() {
    for moved in MOVED {
        let closed = patch(moved, 0.1, false).render(512, &mut []);
        assert!(peak(&closed[0]) > 0.05);
        for block in BLOCKS {
            for by_hand in [false, true] {
                let mut opening = patch(moved, 0.1, false);
                let heard = opening.render(
                    block,
                    &mut [(AT, &mut |p| {
                        if by_hand {
                            p.turn(0.5);
                            p.turn(0.0);
                        } else {
                            p.add(Mover::Midi);
                        }
                    })],
                );
                assert!(opening.is_open());
                assert_same(
                    &heard,
                    &closed,
                    &format!("{moved:?}, by hand {by_hand}, blocks of {block}"),
                );
            }
        }
    }
}

/// With Stereo up the cable still acts as its mean, and a patch that is saved
/// and opened again plays the same.
#[test]
fn a_saved_patch_reads_the_same_mean() {
    for moved in MOVED {
        let mut before = patch(moved, 0.1, false);
        before.turn(1.0);
        let mut again = before.reopened();
        // The turn glides, and a patch that opens starts at the new place.
        before.restart();
        assert!(again.is_open());
        let heard = before.render(512, &mut []);
        assert!(heard[0] != heard[1], "{moved:?}: the sides part");
        assert_same(&again.render(512, &mut []), &heard, &format!("{moved:?} opened again"));
        let mut mean = patch(moved, 0.0, false);
        mean.turn(1.0);
        mean.restart();
        assert_same(
            &heard,
            &mean.render(512, &mut []),
            &format!("{moved:?} against its mean"),
        );
    }
}

/// Where a source that is always stereo reaches the same input, the module
/// runs twice before and after, and each copy reads its own side.
#[test]
fn beside_an_always_stereo_source_each_copy_reads_its_side() {
    for moved in MOVED {
        let closed = patch(moved, 0.1, true).render(512, &mut []);
        assert!(closed[0] != closed[1], "{moved:?}: each side has its own");
        let mut opening = patch(moved, 0.1, true);
        let heard = opening.render(512, &mut [(AT, &mut |p| p.add(Mover::Midi))]);
        assert!(opening.is_open());
        assert_same(&heard, &closed, &format!("{moved:?} beside a stereo source"));
    }
}
