use super::*;
use std::f64::consts::TAU;

/// A round rate, so a time is a whole number of frames.
const RATE: f32 = 1_000.0;

/// `semitones` as a pitch.
fn st(semitones: f64) -> f32 {
    (semitones * OCTAVE / 12.0) as f32
}

/// A glide that rests at `pitch`.
fn resting(rate: f32, pitch: f32, pace: Pace) -> Glide {
    let mut glide = Glide::new(rate);
    glide.tick(pitch, pace);
    glide
}

/// How many frames `glide` takes to arrive at `goal`, up to `most`.
fn frames_to(glide: &mut Glide, goal: f32, pace: Pace, most: usize) -> Option<usize> {
    (1..=most).find(|_| {
        glide.tick(goal, pace);
        glide.gap() == 0.0
    })
}

/// The largest move of the output from one sample to the next.
fn largest_move(out: &[f32]) -> f32 {
    out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
}

/// The first pitch is taken with no slide, also after a reset.
#[test]
fn the_first_pitch_passes_through() {
    let mut glide = Glide::new(RATE);
    assert_eq!(glide.tick(0.7, Pace::Time(1.0)), 0.7);
    glide.tick(0.2, Pace::Time(1.0));
    glide.reset();
    assert_eq!(glide.tick(-0.3, Pace::Time(1.0)), -0.3);
    assert_eq!(glide.seconds_left(), 0.0);
}

/// In a set time every slide arrives on the same frame, however far it goes,
/// up and down, and then is exactly the input.
#[test]
fn every_slide_takes_the_time() {
    for semitones in [1.0, 2.0, 5.0, 12.0, -1.0, -7.0, -36.0] {
        let mut glide = resting(RATE, 0.25, Pace::Time(5.0));
        let goal = 0.25 + st(semitones);
        assert_eq!(
            frames_to(&mut glide, goal, Pace::Time(5.0), 6_000),
            Some(5_000),
            "{semitones} semitones"
        );
        assert_eq!(glide.value(), goal);
    }
}

/// At a set speed an octave takes the time, and a whole tone a sixth of it.
#[test]
fn a_longer_way_takes_longer_at_a_set_speed() {
    for (semitones, frames) in [(12.0, 6_000), (2.0, 1_000), (-24.0, 12_000), (-1.0, 500)] {
        let mut glide = resting(RATE, 0.0, Pace::Speed(6.0));
        let took = frames_to(&mut glide, st(semitones), Pace::Speed(6.0), 13_000).unwrap();
        assert!(took.abs_diff(frames) <= 1, "{semitones} semitones: {took} frames");
        assert_eq!(glide.value(), st(semitones));
    }
}

/// A slide is a straight line, and it never passes its note.
#[test]
fn a_slide_is_a_straight_line() {
    for pace in [Pace::Time(1.0), Pace::Speed(1.0)] {
        let mut glide = resting(RATE, 0.0, pace);
        for frame in 1..=1_000 {
            let out = glide.tick(0.1, pace);
            let line = 0.1 * frame as f32 / 1_000.0;
            assert!((out - line).abs() < 1e-6, "{pace:?}, frame {frame}: {out}, not {line}");
            assert!(out <= 0.1);
        }
    }
}

/// A new note during a slide goes on from where the output is. In a set time
/// it takes the full time again.
#[test]
fn a_new_note_during_a_slide_makes_no_jump() {
    let pace = Pace::Time(5.0);
    let mut glide = resting(RATE, 0.0, pace);
    let mut out: Vec<f32> = (0..2_000).map(|_| glide.tick(st(5.0), pace)).collect();
    assert!((out[1_999] - st(2.0)).abs() < 1e-6);
    let mut again = glide;
    assert_eq!(frames_to(&mut again, st(-3.0), pace, 6_000), Some(5_000));
    out.extend((0..5_000).map(|_| glide.tick(st(-3.0), pace)));
    assert!(largest_move(&out) < st(0.0011), "{}", largest_move(&out));
    // At a set speed the voice keeps its speed.
    let pace = Pace::Speed(1.0);
    let mut glide = resting(RATE, 0.0, pace);
    let mut out: Vec<f32> = (0..200).map(|_| glide.tick(st(5.0), pace)).collect();
    out.extend((0..700).map(|_| glide.tick(st(-3.0), pace)));
    assert!(largest_move(&out) < 1.01e-4, "{}", largest_move(&out));
    assert_eq!(*out.last().unwrap(), st(-3.0));
}

/// A vibrato keeps its depth and its place during a slide and after it: the
/// output is the slide of the plain note with the vibrato on top.
#[test]
fn a_vibrato_passes_through_a_slide() {
    let rate = 48_000.0;
    for pace in [Pace::Time(0.5), Pace::Speed(1.2)] {
        let (mut plain, mut bent) = (resting(rate, 0.0, pace), resting(rate, 0.0, pace));
        for frame in 0..48_000 {
            let vibrato = f64::from(st(0.3)) * (TAU * 5.0 * f64::from(frame) / 48_000.0).sin();
            let straight = f64::from(plain.tick(st(5.0), pace));
            let out = f64::from(bent.tick((f64::from(st(5.0)) + vibrato) as f32, pace));
            assert!((out - straight - vibrato).abs() < 1e-6, "{pace:?}, frame {frame}");
        }
        assert_eq!((plain.gap(), bent.gap()), (0.0, 0.0));
    }
}

/// Each step of the finest equal tunings slides. A step of under 10 cents
/// passes at once, and leaves no slide.
#[test]
fn a_new_note_is_more_than_ten_cents() {
    let pace = Pace::Time(1.0);
    for divisions in [12.0, 53.0, 64.0] {
        let step = (OCTAVE / divisions) as f32;
        for from in 0..64 {
            let at = step * from as f32;
            let mut glide = resting(RATE, at, pace);
            assert_eq!(
                frames_to(&mut glide, at + step, pace, 1_100),
                Some(1_000),
                "step {from} of {divisions}"
            );
        }
    }
    let mut glide = resting(RATE, 0.3, pace);
    assert_eq!(glide.tick(0.3 + st(0.09), pace), 0.3 + st(0.09));
    assert_eq!(glide.gap(), 0.0);
}

/// A bend that comes in jumps of 20 cents: the output never jumps, and it
/// arrives a full time after the last one.
#[test]
fn a_bend_in_jumps_is_smoothed() {
    let pace = Pace::Time(0.3);
    let mut glide = resting(RATE, 0.0, pace);
    let bend = |frame: usize| st(0.2 * (frame / 5 + 1).min(20) as f64);
    let out: Vec<f32> = (0..95).map(|frame| glide.tick(bend(frame), pace)).collect();
    assert!(largest_move(&out) < st(0.02), "{}", largest_move(&out));
    assert!(out.windows(2).all(|w| w[1] >= w[0]));
    assert_eq!(frames_to(&mut glide, bend(95), pace, 400), Some(300));
}

/// A change of the time during a slide sets the pace of the rest: halfway, a
/// voice needs half of the new time.
#[test]
fn a_changed_time_paces_the_rest() {
    let mut glide = resting(RATE, 0.0, Pace::Time(2.0));
    for _ in 0..1_000 {
        glide.tick(0.1, Pace::Time(2.0));
    }
    let before = glide.value();
    let mut slower = glide;
    assert!((slower.tick(0.1, Pace::Time(10.0)) - before).abs() < 2e-5);
    assert!((slower.seconds_left() - 5.0).abs() < 0.02);
    assert_eq!(frames_to(&mut slower, 0.1, Pace::Time(10.0), 6_000), Some(4_999));
}

/// A change between the two ways during a slide goes on from where the voice
/// is, and the rest of the way takes the full time.
#[test]
fn a_changed_way_makes_no_jump() {
    let (time, speed) = (Pace::Time(1.0), Pace::Speed(2.0));
    let mut glide = resting(RATE, 0.0, time);
    let mut out: Vec<f32> = (0..500).map(|_| glide.tick(0.1, time)).collect();
    out.extend((0..500).map(|_| glide.tick(0.1, speed)));
    assert!((glide.value() - 0.075).abs() < 1e-6, "{}", glide.value());
    let mut last = glide;
    assert_eq!(frames_to(&mut last, 0.1, time, 1_100), Some(1_000));
    out.extend((0..1_000).map(|_| glide.tick(0.1, time)));
    assert!(largest_move(&out) < 1.01e-4, "{}", largest_move(&out));
}

/// The time left counts down to 0, in both ways.
#[test]
fn the_time_left_counts_down() {
    let mut glide = resting(RATE, 0.0, Pace::Time(4.0));
    for _ in 0..1_000 {
        glide.tick(-0.1, Pace::Time(4.0));
    }
    assert!((glide.seconds_left() - 3.0).abs() < 1e-3);
    assert!(glide.gap() > 0.0, "it is above its note on the way down");
    glide.tick(-0.1, Pace::Speed(4.0));
    assert!((glide.seconds_left() - 3.0).abs() < 1e-2);
}

/// Two minutes at 192 kHz, a semitone, eight octaves up: each step is far
/// under what an `f32` can show there, and the slide still moves all the way
/// and ends on its frame.
#[test]
fn a_slide_of_two_minutes_does_not_stall() {
    let (rate, seconds) = (192_000.0, 120.0);
    let frames = (rate * seconds) as usize;
    let goal = 0.8 + st(1.0);
    let mut glide = resting(rate, 0.8, Pace::Time(seconds));
    for _ in 0..frames / 2 {
        glide.tick(goal, Pace::Time(seconds));
    }
    let half = f64::from(glide.value()) - 0.8;
    assert!((half / f64::from(st(1.0)) - 0.5).abs() < 1e-3, "{half}");
    for _ in frames / 2..frames - 1 {
        glide.tick(goal, Pace::Time(seconds));
    }
    assert_ne!(glide.gap(), 0.0, "one frame early");
    assert_eq!(glide.tick(goal, Pace::Time(seconds)), goal);
    assert_eq!(glide.gap(), 0.0);
}

/// A huge value, as from a feedback loop, does not leave a slide on its way
/// for hours: the way back is at most 20 octaves.
#[test]
fn a_huge_pitch_is_over_in_twenty_octaves() {
    for huge in [f32::MAX, f32::MIN] {
        let pace = Pace::Speed(0.1);
        let mut glide = resting(RATE, 0.0, pace);
        glide.tick(huge, pace);
        assert!(glide.value().is_finite());
        let frames = frames_to(&mut glide, 0.0, pace, 10_000).expect("it arrives");
        assert!(frames.abs_diff(2_000) <= 1, "{huge}: {frames} frames");
    }
}
