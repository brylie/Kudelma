//! The LFO's Wavetable shape (`docs/design/wavetables.md`, The LFO's
//! Wavetable shape), on `test.lfo.wavetable`.

use super::*;
use loom_core::{SlotData, data, param};
use loom_test::{Harness, Signal};

/// The Wavetable LFO at `shape`, with the table `table`.
fn lfo(shape: f32, table: loom_core::Builtin) -> Harness {
    Harness::new(&LFO_WAVETABLE)
        .seconds(0.5)
        .param(param!(LFO_WAVETABLE, "rate"), 7.0)
        .param(param!(LFO_WAVETABLE, "shape"), shape)
        .data(data!(LFO_WAVETABLE, "table"), SlotData::Builtin(table))
}

/// The most two renders' four wave outputs differ by.
fn most_apart(a: &loom_test::Render, b: &loom_test::Render) -> f32 {
    a.outputs()[..4]
        .iter()
        .zip(&b.outputs()[..4])
        .flat_map(|(a, b)| a.iter().zip(b).map(|(a, b)| (a - b).abs()))
        .fold(0.0, f32::max)
}

/// Basic's first frame is a sine that rises through its middle at phase 0,
/// as the LFO's Sine does, so on all four outputs the Wavetable shape plays
/// the Sine shape, each output its quarter cycle ahead.
#[test]
fn basic_plays_the_sine_on_every_output() {
    let table = lfo(5.0, loom_core::Builtin::Basic).render();
    let sine = lfo(0.0, loom_core::Builtin::Basic).render();
    assert!(table.outputs()[1].iter().any(|&v| v > 0.9), "out90 moves");
    let most = most_apart(&table, &sine);
    assert!(most < 1e-3, "{most}");
}

/// Synced, it follows the bar phase of the transport, as the Sine shape
/// does.
#[test]
fn synced_it_follows_the_transport() {
    let synced = |shape| {
        lfo(shape, loom_core::Builtin::Basic)
            .param(param!(LFO_WAVETABLE, "sync"), 1.0)
            .transport(loom_core::TransportSettings {
                running: true,
                tempo: 480.0,
                ..loom_core::TransportSettings::default()
            })
            .render()
    };
    let (table, sine) = (synced(5.0), synced(0.0));
    assert!(
        table.outputs()[0].iter().any(|&v| v.abs() > 0.5),
        "it moves with the bar"
    );
    let most = most_apart(&table, &sine);
    assert!(most < 1e-3, "{most}");
}

/// The same output at every block size: between frames, with the position
/// and the shape changed while it plays, across the edge of the Wavetable
/// shape both ways, and driven by a phase cable.
#[test]
fn block_sizes_give_the_same_output() {
    let harmonics = || lfo(5.0, loom_core::Builtin::Harmonics).param(param!(LFO_WAVETABLE, "position"), 0.37);
    harmonics().check_block_sizes();
    harmonics()
        .param_at(0.1, param!(LFO_WAVETABLE, "position"), 0.9)
        .param_at(0.2, param!(LFO_WAVETABLE, "shape"), 2.0)
        .param_at(0.3, param!(LFO_WAVETABLE, "shape"), 5.0)
        .check_block_sizes();
    harmonics()
        .input(loom_core::input!(LFO_WAVETABLE, "phase"), Signal::phase(3.0))
        .check_block_sizes();
}

/// `reset` and `copy_state_from` give the output of a fresh module and of
/// one that kept running, with the readers' state.
#[test]
fn reset_and_copy_state_hold() {
    let harness = lfo(5.0, loom_core::Builtin::PulseWidth).param(param!(LFO_WAVETABLE, "position"), 0.5);
    harness.check_reset();
    assert!(harness.check_copy_state(1_000));
}

/// A step of `position` glides over 5 ms, and the module says so (ADR-0022).
#[test]
fn position_glides_and_says_so() {
    let ModuleRole::Dsp(create) = LFO_WAVETABLE.role else {
        unreachable!("a DSP module")
    };
    let mut module = create(&ModuleConfig {
        sample_rate: 48_000.0,
        max_block: 64,
    });
    module.reset();
    assert_eq!(module.param_glide(Lfo::POSITION), None);
    module.set_param(Lfo::POSITION, 1.0);
    assert!(module.param_glide(Lfo::POSITION).is_some());
}

/// The indices the two LFOs share agree, so one `Lfo` serves both, and the
/// Wavetable LFO's Position and table show on the Wavetable shape only.
#[test]
fn the_two_lfos_share_their_indices() {
    for (index, spec) in LFO.params.iter().enumerate() {
        assert_eq!(LFO_WAVETABLE.params[index].name, spec.name);
    }
    let names = |ports: &[loom_core::PortSpec]| ports.iter().map(|p| p.name).collect::<Vec<_>>();
    assert_eq!(names(LFO_WAVETABLE.inputs), names(LFO.inputs));
    assert_eq!(names(LFO_WAVETABLE.outputs), names(LFO.outputs));
    let mut values: Vec<f32> = LFO_WAVETABLE.params.iter().map(|p| p.default).collect();
    for shape in 0..=5 {
        values[Lfo::SHAPE] = shape as f32;
        let shown = shape == 5;
        assert_eq!(LFO_WAVETABLE.is_shown(Lfo::POSITION, &values), shown, "{shape}");
        assert_eq!(LFO_WAVETABLE.is_slot_shown(Lfo::TABLE, &values), shown, "{shape}");
    }
}

/// The shipped LFO has no Wavetable shape: a shape modulated past Square
/// plays Square, as before.
#[test]
fn the_lfo_without_the_shape_plays_square_above_it() {
    let render = |shape| {
        Harness::new(&LFO)
            .seconds(0.1)
            .param(param!(LFO, "rate"), 7.0)
            .param_clamped(param!(LFO, "shape"), shape)
            .render()
    };
    assert_eq!(render(5.0).outputs(), render(4.0).outputs());
}
