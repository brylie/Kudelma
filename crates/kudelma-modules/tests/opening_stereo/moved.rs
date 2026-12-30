//! Stereo moved on the audio thread, where nothing can compile (stereo.md,
//! rule 28): by an LFO and by a MIDI controller.

use super::patch::*;
use super::{assert_same, rms};
use kudelma_core::{MidiEvent, output, param};
use kudelma_modules::lfo::LFO;

/// The Oscillator with 7 copies of a saw, with nothing after it.
const SOURCE: Source = Source::Oscillator {
    shape: 2.0,
    copies: 7.0,
    synced: false,
};

/// How far apart the sides are over `frames`, against the left one.
fn apart(sides: &[Vec<f32>; 2], frames: std::ops::Range<usize>) -> f32 {
    let [left, right] = sides;
    let side: Vec<f32> = left[frames.clone()]
        .iter()
        .zip(&right[frames.clone()])
        .map(|(l, r)| l - r)
        .collect();
    rms(&side) / rms(&left[frames])
}

/// An LFO on Stereo opens and closes the sound with each wave, the same at
/// every block size, and compiles nothing. Below 0 the knob rests at its
/// lowest, and the two sides are the same.
#[test]
fn an_lfo_moves_stereo() {
    const HALF: usize = 4_800;
    let mut renders = BLOCKS.map(|block| {
        let mut patch = Patch::of(SOURCE, After::Bare, false, 256);
        let c = &mut patch.parts.controller;
        let lfo = c.add_module(&LFO).unwrap();
        // A wave of two halves, each 0.1 s long: up, then down.
        c.set(lfo, param!(LFO, "rate"), 5.0).unwrap();
        let from = c.output(lfo, output!(LFO, "out")).unwrap();
        let knob = patch.knob.index();
        c.add_assignment(from, patch.source, knob, 1.0).unwrap();
        c.commit().unwrap();
        assert!(patch.is_open());
        let revision = patch.parts.controller.revision();
        let sides = patch.render(block, &mut []);
        assert_eq!(patch.parts.controller.revision(), revision);
        sides
    });
    let [first, rest @ ..] = &mut renders;
    for other in rest {
        assert_same(other, first, "an LFO on Stereo");
    }
    for wave in 0..2 {
        let start = 2 * wave * HALF;
        let wide = apart(first, start + HALF / 4..start + 3 * HALF / 4);
        let narrow = apart(first, start + 5 * HALF / 4..start + 7 * HALF / 4);
        assert!(wide > 0.3, "wave {wave}: {wide}");
        assert_eq!(narrow, 0.0, "wave {wave}");
    }
}

/// A MIDI controller on Stereo opens the sound, the same at every block size,
/// and compiles nothing.
#[test]
fn a_midi_controller_moves_stereo() {
    let renders = BLOCKS.map(|block| {
        let mut patch = Patch::of(SOURCE, After::Bare, true, 256);
        let revision = patch.parts.controller.revision();
        let sides = patch.render(
            block,
            &mut [(AT, &mut |p| {
                assert!(p.parts.midi.send(MidiEvent::control_change(0, 0, 20, 127)));
            })],
        );
        assert_eq!(patch.parts.controller.revision(), revision);
        sides
    });
    assert_eq!(apart(&renders[0], 0..AT), 0.0);
    assert!(apart(&renders[0], AT + 2_400..FRAMES) > 0.3);
    for other in &renders[1..] {
        assert_same(other, &renders[0], "a controller on Stereo");
    }
}
