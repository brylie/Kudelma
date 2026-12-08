use super::mute::{MUTE, Mute};
use loom_core::testing::run;
use loom_core::{Module, ModuleConfig, ModuleRole};

const RATE: f32 = 48_000.0;

/// A Mute with these parameters, as the `Controller` starts one.
fn mute(params: &[(usize, f32)]) -> Box<dyn Module> {
    let ModuleRole::Dsp(create) = MUTE.role else {
        unreachable!()
    };
    let mut m = create(&ModuleConfig {
        sample_rate: RATE,
        max_block: 4_096,
    });
    for &(index, value) in params {
        m.set_param(index, value);
    }
    m.reset();
    m
}

/// The output for `input` and `gate`, with the gate patched or not.
fn process(m: &mut dyn Module, input: &[f32], gate: &[f32], patched: bool) -> Vec<f32> {
    let mut out = vec![0.0; input.len()];
    run(m, RATE, &[input, gate], &[true, patched], &mut [&mut out], &[]);
    out
}

/// Turning the button on fades the gain down in a straight line over the
/// fade time, and off fades it back (spec).
#[test]
fn mute_fades_linearly_over_fade() {
    // 10 frames of fade.
    let fade = 10.0 / RATE;
    let mut m = mute(&[(Mute::FADE, fade)]);
    // Playing first, so the mute is a change and not the starting state.
    assert_eq!(process(m.as_mut(), &[1.0], &[0.0], false), [1.0]);
    m.set_param(Mute::MUTE, 1.0);
    let out = process(m.as_mut(), &[1.0; 12], &[0.0; 12], false);
    for (i, value) in out.iter().enumerate() {
        let want = (1.0 - (i + 1) as f32 / 10.0).max(0.0);
        assert!((value - want).abs() < 1e-5, "frame {i}: {value}, want {want}");
    }
    m.set_param(Mute::MUTE, 0.0);
    let out = process(m.as_mut(), &[1.0; 12], &[0.0; 12], false);
    assert!((out[4] - 0.5).abs() < 1e-5);
    assert_eq!(out[11], 1.0);
}

/// While a cable is in the gate, the gate decides over the button: high
/// mutes and low plays, whatever the button says (spec; naming rule 16).
#[test]
fn a_connected_gate_decides_over_the_button() {
    let mut m = mute(&[(Mute::FADE, 0.0)]);
    let out = process(m.as_mut(), &[1.0; 4], &[0.0, 1.0, 1.0, 0.0], true);
    assert_eq!(out, [1.0, 0.0, 0.0, 1.0]);
    let mut m = mute(&[(Mute::FADE, 0.0), (Mute::MUTE, 1.0)]);
    let out = process(m.as_mut(), &[1.0; 3], &[0.0, 1.0, 0.0], true);
    assert_eq!(out, [1.0, 0.0, 1.0], "a low gate plays with the button on");
}

/// With the gate pulled, the button decides again, and a gate value that
/// would mute is not read (spec; ADR-0043, switched input).
#[test]
fn a_pulled_gate_gives_the_button_back() {
    let mut m = mute(&[(Mute::FADE, 0.0)]);
    let out = process(m.as_mut(), &[1.0; 3], &[1.0; 3], false);
    assert_eq!(out, [1.0; 3], "an unconnected gate is not read");
    m.set_param(Mute::MUTE, 1.0);
    let out = process(m.as_mut(), &[1.0; 3], &[0.0; 3], false);
    assert_eq!(out, [0.0; 3]);
    // Connected again, high, then pulled: the gate decides from its first
    // frame, and the button after.
    m.set_param(Mute::MUTE, 0.0);
    let out = process(m.as_mut(), &[1.0; 2], &[1.0; 2], true);
    assert_eq!(out, [0.0; 2]);
    let out = process(m.as_mut(), &[1.0; 2], &[1.0; 2], false);
    assert_eq!(out, [1.0; 2]);
}

/// A mute that ends before its fade does turns back from where the gain is,
/// with no jump (spec).
#[test]
fn a_mute_that_returns_turns_round_without_a_jump() {
    let mut m = mute(&[(Mute::FADE, 10.0 / RATE)]);
    // Playing on the first frame, then muted for four frames, then not.
    let gate = [0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let out = process(m.as_mut(), &[1.0; 9], &gate, true);
    assert_eq!(out[0], 1.0);
    for pair in out.windows(2) {
        assert!((pair[1] - pair[0]).abs() <= 0.1 + 1e-6, "{out:?}");
    }
    assert!(out[4] < 1.0 && out[4] < out[8], "it turned back up from part way");
}

/// While muted, the output is exactly 0, even for an infinite input (spec).
#[test]
fn muted_output_is_exactly_zero_for_infinite_input() {
    let mut m = mute(&[(Mute::FADE, 0.0), (Mute::MUTE, 1.0)]);
    let out = process(m.as_mut(), &[f32::INFINITY, f32::NAN], &[0.0; 2], false);
    let bits: Vec<u32> = out.iter().map(|v| v.to_bits()).collect();
    assert_eq!(bits, [0, 0], "exactly +0.0, not NaN");
}

/// A Mute added with its button on starts silent, with no fade from loud
/// (live patching, rule 7).
#[test]
fn a_mute_made_on_starts_silent() {
    let mut m = mute(&[(Mute::MUTE, 1.0)]);
    let out = process(m.as_mut(), &[1.0; 2], &[0.0; 2], false);
    assert_eq!(out, [0.0, 0.0]);
}

/// A gate high from the first frame mutes from the first frame: the gain
/// takes its first target at once, with no fade from loud (live patching,
/// rule 7).
#[test]
fn a_gate_high_from_the_start_is_silent_from_the_start() {
    let mut m = mute(&[]);
    let out = process(m.as_mut(), &[1.0; 4], &[1.0; 4], true);
    assert_eq!(out, [0.0; 4]);
}
