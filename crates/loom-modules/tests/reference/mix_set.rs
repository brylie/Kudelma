//! Reference renders of the mix set's modules.

use super::*;
use loom_core::{input, param};

/// Reference render for `loom.mix.mixer`: three inputs, one muted.
#[test]
fn mixer() {
    Harness::new(&mix::MIXER)
        .seconds(0.02)
        .input(input!(mix::MIXER, "in1"), Signal::phase(100.0))
        .input(input!(mix::MIXER, "in2"), Signal::constant(0.25))
        .input(input!(mix::MIXER, "in3"), Signal::constant(0.5))
        .param(param!(mix::MIXER, "level1"), 0.5)
        .param(param!(mix::MIXER, "level2"), 2.0)
        .param(param!(mix::MIXER, "mute3"), 1.0)
        .check(reference!("mixer"));
}

/// Reference render for `loom.mix.stereo`: a stereo pair balanced to the
/// right, a mono tone panned half left, and a third input muted.
#[test]
fn stereo_mixer() {
    Harness::new(&mix::STEREO_MIXER)
        .seconds(0.02)
        .stereo_input(
            input!(mix::STEREO_MIXER, "in1"),
            [Signal::phase(100.0), Signal::phase(150.0)],
        )
        .input(
            input!(mix::STEREO_MIXER, "in2"),
            Signal::from_fn(|frame| (frame as f32 * 0.03).sin()),
        )
        .input(input!(mix::STEREO_MIXER, "in3"), Signal::constant(0.5))
        .param(param!(mix::STEREO_MIXER, "pan1"), 0.5)
        .param(param!(mix::STEREO_MIXER, "pan2"), -0.5)
        .param(param!(mix::STEREO_MIXER, "level2"), 0.5)
        .param(param!(mix::STEREO_MIXER, "mute3"), 1.0)
        .check(reference!("stereo_mixer"));
}

/// Reference render for `loom.mix.crossfade`: equal power at mix 0.25.
#[test]
fn crossfade() {
    Harness::new(&mix::CROSSFADE)
        .seconds(0.02)
        .input(input!(mix::CROSSFADE, "a"), Signal::phase(100.0))
        .input(input!(mix::CROSSFADE, "b"), Signal::constant(0.5))
        .param(param!(mix::CROSSFADE, "mix"), 0.25)
        .check(reference!("crossfade"));
}

/// Reference render for the left channel of Join.
#[test]
fn join() {
    Harness::new(&mix::JOIN)
        .seconds(0.02)
        .input(
            input!(mix::JOIN, "left"),
            Signal::from_fn(|frame| (frame as f32 * 0.01).sin()),
        )
        .input(
            input!(mix::JOIN, "right"),
            Signal::from_fn(|frame| (frame as f32 * 0.02).sin()),
        )
        .check(reference!("join"));
}

/// Reference render for Split with a mono input.
#[test]
fn split() {
    Harness::new(&mix::SPLIT)
        .seconds(0.02)
        .input(
            input!(mix::SPLIT, "in"),
            Signal::from_fn(|frame| (frame as f32 * 0.01).sin()),
        )
        .check(reference!("split"));
}
