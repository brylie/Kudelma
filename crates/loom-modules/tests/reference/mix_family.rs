//! Reference renders of the mix family's modules.

use super::*;

/// Reference render for `loom.mix.mixer`: three inputs, one muted.
#[test]
fn mixer() {
    Harness::new(&mix::MIXER)
        .seconds(0.02)
        .input("in1", Signal::phase(100.0))
        .input("in2", Signal::constant(0.25))
        .input("in3", Signal::constant(0.5))
        .param("level1", 0.5)
        .param("level2", 2.0)
        .param("mute3", 1.0)
        .check(reference!("mixer"));
}

/// Reference render for `loom.mix.stereo`: a stereo pair balanced to the
/// right, a mono tone panned half left, and a third input muted.
#[test]
fn stereo_mixer() {
    Harness::new(&mix::STEREO_MIXER)
        .seconds(0.02)
        .stereo_input("in1", [Signal::phase(100.0), Signal::phase(150.0)])
        .input("in2", Signal::from_fn(|frame| (frame as f32 * 0.03).sin()))
        .input("in3", Signal::constant(0.5))
        .param("pan1", 0.5)
        .param("pan2", -0.5)
        .param("level2", 0.5)
        .param("mute3", 1.0)
        .check(reference!("stereo_mixer"));
}

/// Reference render for `loom.mix.crossfade`: equal power at mix 0.25.
#[test]
fn crossfade() {
    Harness::new(&mix::CROSSFADE)
        .seconds(0.02)
        .input("a", Signal::phase(100.0))
        .input("b", Signal::constant(0.5))
        .param("mix", 0.25)
        .check(reference!("crossfade"));
}

/// Reference render for the left channel of Join.
#[test]
fn join() {
    Harness::new(&mix::JOIN)
        .seconds(0.02)
        .input("left", Signal::from_fn(|frame| (frame as f32 * 0.01).sin()))
        .input("right", Signal::from_fn(|frame| (frame as f32 * 0.02).sin()))
        .check(reference!("join"));
}

/// Reference render for Split with a mono input.
#[test]
fn split() {
    Harness::new(&mix::SPLIT)
        .seconds(0.02)
        .input("in", Signal::from_fn(|frame| (frame as f32 * 0.01).sin()))
        .check(reference!("split"));
}
