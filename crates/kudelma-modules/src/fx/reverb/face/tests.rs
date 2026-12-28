use super::*;
use crate::fx::reverb::REVERB;

/// Every parameter at its default, then `changes` set.
pub(super) fn params(changes: &[(usize, f32)]) -> Vec<f32> {
    let mut params: Vec<f32> = REVERB.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in changes {
        params[index] = value;
    }
    params
}

/// The face's words end with the side it shows.
#[test]
fn the_words_say_the_left_side_is_shown() {
    let p = params(&[]);
    let line = face_line(&PanelRead {
        data: &[],
        displays: &[],
        params: &p,
        tempo: 120.0,
        quarters_per_bar: 4.0,
        inputs_cabled: 0,
        link: None,
    });
    assert_eq!(
        line,
        "Reverb, Hall. Decay 2.8 s, pre-delay 20.0 ms, size 70%. Damping 40%: high sounds fade sooner. Left side shown."
    );
}

/// No sound, no edge. Sound starts a run, which takes the decay; it runs
/// again while sound keeps coming, and after the sound stops it finishes
/// its pass and rests.
#[test]
fn the_edge_runs_at_the_decays_pace_while_sound_comes_in() {
    // An eighth of the decay a frame: exact in binary, so a pass is eight.
    let step = 0.125;
    let mut edge = Edge::default();
    edge.tick(0.0, step);
    assert_eq!(edge.place(), 0.0);
    edge.tick(0.5, step);
    assert_eq!(edge.place(), 0.125);
    // Seven more frames of sound reach the end and start again.
    for _ in 0..7 {
        edge.tick(0.5, step);
    }
    assert_eq!(edge.place(), 0.125);
    // Silence: it finishes this pass, then rests.
    for _ in 0..6 {
        edge.tick(0.0, step);
        assert!(edge.place() > 0.0);
    }
    edge.tick(0.0, step);
    assert_eq!(edge.place(), 0.0);
    edge.tick(0.0, step);
    assert_eq!(edge.place(), 0.0);
}

/// A level at -60 dB is not sound coming in; just above it is.
#[test]
fn the_edge_hears_above_minus_60_db() {
    let mut edge = Edge::default();
    edge.tick(0.001, 0.1);
    assert_eq!(edge.place(), 0.0);
    edge.tick(0.0011, 0.1);
    assert!(edge.place() > 0.0);
}
