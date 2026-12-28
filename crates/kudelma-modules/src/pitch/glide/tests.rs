//! Glide as a module: its ports, its settings, and what its face reads. What
//! a slide does is tested with the algorithm (`kudelma-dsp`, `glide`).

use super::*;
use kudelma_core::testing::run;

/// A round rate, so a time is a whole number of frames.
const RATE: f32 = 1_000.0;

/// `semitones` as a pitch.
fn st(semitones: f32) -> f32 {
    semitones / SEMITONES
}

/// A voice at these settings.
fn glide(each_slide: f32, seconds: f32) -> Glide {
    let mut glide = Glide::new(&ModuleConfig {
        sample_rate: RATE,
        max_block: 4_096,
    });
    glide.set_param(Glide::EACH_SLIDE, each_slide);
    glide.set_param(Glide::TIME, seconds);
    glide.set_param(Glide::ONE_OCTAVE, seconds);
    glide
}

/// Plays `input` through `glide`, with a cable in or not.
fn play(glide: &mut Glide, input: &[f32], cabled: bool) -> Vec<f32> {
    let mut out = vec![0.0; input.len()];
    run(glide, RATE, &[input], &[cabled], &mut [&mut out], &[]);
    out
}

/// What the module publishes: the distance and the time left.
fn published(glide: &Glide) -> [f32; 2] {
    let mut values = [0.0; 2];
    glide.displays(&mut values);
    values
}

/// Time sets a slide in Same time, and One octave sets it in Same speed.
#[test]
fn each_choice_has_its_own_time() {
    let mut same_time = glide(0.0, 2.0);
    same_time.set_param(Glide::ONE_OCTAVE, 0.01);
    play(&mut same_time, &[0.0], true);
    let out = play(&mut same_time, &[st(2.0); 2_001], true);
    assert!((out[999] - st(1.0)).abs() < 1e-6, "{}", out[999]);
    assert!(out[1_998] < st(2.0) && out[1_999] == st(2.0));
    let mut same_speed = glide(1.0, 1.2);
    same_speed.set_param(Glide::TIME, 0.01);
    play(&mut same_speed, &[0.0], true);
    let out = play(&mut same_speed, &[st(2.0); 300], true);
    assert!((out[99] - st(1.0)).abs() < 1e-6, "{}", out[99]);
    assert_eq!(out[201], st(2.0), "a whole tone takes a sixth of an octave's time");
}

/// With no cable the output is middle C, and the first note of a new cable is
/// there after the cable's fade, however far it is, with no slide.
#[test]
fn a_new_cable_starts_with_no_slide() {
    let mut glide = glide(0.0, 1.0);
    assert_eq!(play(&mut glide, &[0.0; 50], false), [0.0; 50]);
    // The engine moves from the default to the cable over 5 ms: 5 frames here.
    let fade: Vec<f32> = (0..5).map(|k| -0.3 * k as f32 / 5.0).collect();
    assert_eq!(play(&mut glide, &fade, true), fade);
    assert_eq!(play(&mut glide, &[-0.3; 4], true), [-0.3; 4]);
    assert_eq!(published(&glide), [0.0, 0.0]);
    // The next note slides.
    assert!(play(&mut glide, &[0.1], true)[0] < -0.29);
}

/// The face reads how far the voice is above its note, and how long it needs.
#[test]
fn it_publishes_the_distance_and_the_time_left() {
    let mut glide = glide(0.0, 4.0);
    play(&mut glide, &[0.0], true);
    play(&mut glide, &[st(8.0); 1_000], true);
    let [distance, left] = published(&glide);
    assert!((distance + 6.0).abs() < 1e-3, "{distance}");
    assert!((left - 3.0).abs() < 1e-3, "{left}");
    play(&mut glide, &[st(8.0); 3_000], true);
    assert_eq!(published(&glide), [0.0, 0.0]);
}

/// A value that is not a number leaves a slide as it was.
#[test]
fn what_is_not_a_number_does_not_stop_a_slide() {
    let (mut whole, mut broken) = (glide(0.0, 0.1), glide(0.0, 0.1));
    let mut input = vec![0.0];
    input.extend([st(7.0); 120]);
    let expected = play(&mut whole, &input, true);
    input[30] = f32::NAN;
    input[31] = f32::INFINITY;
    assert_eq!(play(&mut broken, &input, true), expected);
}

/// The example's lines are what the module plays: at the time that the face
/// gives each one, that slide has just arrived.
#[test]
fn the_example_is_what_glide_plays() {
    for each_slide in [0.0, 1.0] {
        let mut params: Vec<f32> = GLIDE.params.iter().map(|p| p.default).collect();
        params[Glide::EACH_SLIDE] = each_slide;
        let shown = example(&params);
        for (semitones, arrives) in EXAMPLE_SLIDES.into_iter().zip(shown.arrives) {
            let mut glide = glide(each_slide, 1.0);
            play(&mut glide, &[st(semitones)], true);
            let out = play(&mut glide, &[0.0; 1_002], true);
            let took = out.iter().position(|&pitch| pitch == 0.0).expect("it arrives") + 1;
            assert!(
                (took as f32 / RATE - arrives).abs() < 2e-3,
                "{semitones}: {took}, not {arrives}"
            );
        }
    }
}
