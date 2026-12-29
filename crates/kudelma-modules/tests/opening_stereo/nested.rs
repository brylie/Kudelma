//! An output that opens inside a feedback loop, and inside a sub-patch.

use super::patch::*;
use super::{assert_same, peak};
use crate::common::SAMPLE_RATE;
use kudelma_core::{EngineConfig, OutputSafety, create_engine, input, output, param};
use kudelma_modules::{level::SCALE, osc::OSCILLATOR};
use kudelma_patch::Patch as File;

/// The Oscillator with 7 copies of a sine.
const SOURCE: Source = Source::Oscillator {
    shape: 0.0,
    copies: 7.0,
    synced: false,
};

/// The Oscillator reads its own output back into Phase mod. When Stereo leaves
/// 0, the loop plays on as if it had been stereo all along, and when the output
/// opens at 0, no sample changes.
#[test]
fn an_output_opens_inside_a_feedback_loop() {
    let looped = |ready| {
        let mut patch = Patch::of(SOURCE, After::Bare, ready, 256);
        let c = &mut patch.parts.controller;
        let back = c.add_module(&SCALE).unwrap();
        c.set(back, param!(SCALE, "depth"), 0.2).unwrap();
        c.connect_ports(patch.source, output!(OSCILLATOR, "out"), back, input!(SCALE, "in"))
            .unwrap();
        c.connect_ports(
            back,
            output!(SCALE, "out"),
            patch.source,
            input!(OSCILLATOR, "phase_mod"),
        )
        .unwrap();
        c.commit().unwrap();
        assert_eq!(c.last_report().loops.len(), 1);
        patch
    };
    let ideal = looped(true).render(512, &mut [(AT, &mut |p| p.turn(1.0))]);
    let closed = looped(false).render(512, &mut []);
    assert!(peak(&closed[0]) > 0.05);
    assert!(ideal[0][AT + 1_000..] != ideal[1][AT + 1_000..], "the sides part");
    for block in BLOCKS {
        let mut opening = looped(false);
        let heard = opening.render(block, &mut [(AT, &mut |p| p.turn(1.0))]);
        assert!(opening.is_open());
        assert_same(&heard, &ideal, &format!("a loop at blocks of {block}"));
        let heard = looped(false).render(block, &mut [(AT, &mut |p| p.add(Mover::Midi))]);
        assert_same(&heard, &closed, &format!("a loop opened at 0, blocks of {block}"));
    }
}

/// An Oscillator and a filter in a sub-patch, with a reverb outside it, play
/// as the same patch built flat when Stereo opens the Oscillator.
#[test]
fn an_output_opens_inside_a_sub_patch() {
    const OSCILLATOR_AND_FILTER: &str = r#"
        PatchModule(id: 1, kind: "core.osc.oscillator@1", params: {"shape": "Saw", "unison": 7.0}),
        PatchModule(id: 2, kind: "core.filter.multimode@2", params: {"cutoff": 700.0}),"#;
    const REVERB_AND_OUT: &str = r#"
        PatchModule(id: 4, kind: "core.fx.reverb@2"),
        PatchModule(id: 5, kind: "core.io.audio-out@1"),"#;
    let flat = format!(
        r#"Patch(version: 1, modules: [{OSCILLATOR_AND_FILTER} {REVERB_AND_OUT}], cables: [
            PatchCable(from: (1, "out"), to: (2, "in")),
            PatchCable(from: (2, "low_pass"), to: (4, "in")),
            PatchCable(from: (4, "out"), to: (5, "in")),
        ])"#
    );
    let nested = format!(
        r#"Patch(version: 1, subpatches: {{"voice": SubPatch(
            metadata: Metadata(name: "Voice"),
            modules: [{OSCILLATOR_AND_FILTER}
                PatchModule(id: 3, kind: "core.struct.output@1", label: Some("out")),
            ],
            cables: [
                PatchCable(from: (1, "out"), to: (2, "in")),
                PatchCable(from: (2, "low_pass"), to: (3, "in")),
            ],
        )}}, modules: [
            PatchModule(id: 3, kind: "core.struct.subpatch@1", subpatch: Some("voice")), {REVERB_AND_OUT}
        ], cables: [
            PatchCable(from: (3, "out"), to: (4, "in")),
            PatchCable(from: (4, "out"), to: (5, "in")),
        ])"#
    );
    let render = |text: &str, block: usize| {
        let config = EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::with_sample_rate(SAMPLE_RATE)
        };
        let mut parts = create_engine(kudelma_modules::registry(), config);
        File::from_ron(text).unwrap().load_into(&mut parts.controller).unwrap();
        let mut nodes = parts.controller.graph().nodes();
        let source = nodes.find(|(_, node)| node.descriptor.id == OSCILLATOR.id).unwrap().0;
        drop(nodes);
        let mut sides = [vec![0.0; FRAMES], vec![0.0; FRAMES]];
        let [left, right] = &mut sides;
        for (part, value) in [(0..AT, 0.0), (AT..FRAMES, 1.0)] {
            parts
                .controller
                .set(source, param!(OSCILLATOR, "stereo"), value)
                .unwrap();
            for (left, right) in left[part.clone()].chunks_mut(block).zip(right[part].chunks_mut(block)) {
                parts.engine.process(left, right);
            }
        }
        sides
    };
    let ideal = render(&flat, 512);
    assert!(peak(&ideal[0][..AT]) > 0.05);
    assert!(ideal[0][AT + 1_000..] != ideal[1][AT + 1_000..], "the sides part");
    for block in BLOCKS {
        assert_same(
            &render(&nested, block),
            &ideal,
            &format!("a sub-patch at blocks of {block}"),
        );
    }
}
