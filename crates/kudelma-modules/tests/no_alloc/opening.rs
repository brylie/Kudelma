//! An output that a control makes stereo never allocates at the swap
//! (`docs/design/stereo.md`, An output that opens).

use super::*;

#[expect(dead_code, reason = "these tests use only some of the patch")]
#[path = "../opening_stereo/patch.rs"]
mod patch;
use patch::*;

/// The first turn while a chord sounds: the swap, the copied state of each
/// voice's right side, and the frames after it.
#[test]
fn opening_an_output_never_allocates() {
    let oscillator = |synced| Source::Oscillator {
        shape: 2.0,
        copies: 7.0,
        synced,
    };
    for (source, after) in [
        (Source::StandIn, After::DelayToo),
        (Source::StandIn, After::Pan(0.0)),
        (oscillator(false), After::Mixer),
        (oscillator(true), After::FilterReverb),
    ] {
        let mut patch = Patch::of(source, after, false, 256);
        let mut out = [[0.0; 128]; 2];
        for block in 0..60 {
            if block == 30 {
                patch.turn(0.6);
                assert!(patch.is_open());
            }
            let [left, right] = &mut out;
            on_audio_thread(|| patch.parts.engine.process(left, right));
        }
    }
}
