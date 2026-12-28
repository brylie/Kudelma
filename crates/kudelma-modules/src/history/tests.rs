use super::*;

/// What one picture of `history` gives.
fn picture<const N: usize>(history: &mut History<N>) -> Vec<[f32; 2]> {
    let mut points = Vec::new();
    history.give(&mut StateSink::new(&mut |point, _| points.push(point)));
    points
}

/// It keeps the first frame and then one each step, says how far now is past
/// the newest, gives the missing ones first as no numbers, and forgets the
/// oldest when it is full.
#[test]
fn it_keeps_an_even_stretch_of_the_past() {
    // Four points of a second at 100 Hz: one each 25 frames.
    let mut history = History::<4>::new(1.0, 100.0);
    let play = |history: &mut History<4>, frames: std::ops::Range<u32>| {
        for frame in frames {
            if history.due() {
                history.keep([frame as f32, 0.0]);
            }
            history.played(1);
        }
    };
    play(&mut history, 0..31);
    let points = picture(&mut history);
    assert_eq!(points.len(), History::<4>::POINTS);
    assert_eq!(points[0], [5.0 / 25.0, 0.0]);
    assert!(points[1][0].is_nan() && points[2][0].is_nan());
    assert_eq!(points[3..], [[0.0, 0.0], [25.0, 0.0]]);
    assert_eq!(history.ahead(), 20);
    play(&mut history, 31..130);
    let kept: Vec<f32> = picture(&mut history)[1..].iter().map(|p| p[0]).collect();
    assert_eq!(kept, [50.0, 75.0, 100.0, 125.0]);
    history.clear();
    play(&mut history, 130..133);
    assert_eq!(
        picture(&mut history)[4],
        [130.0, 0.0],
        "the first frame after a reset is kept"
    );
}

/// A picture comes about 60 times a second, however short the blocks are.
#[test]
fn it_paces_its_pictures() {
    let mut history = History::<4>::new(1.0, 48_000.0);
    let pictures = (0..750).filter(|_| {
        history.played(64);
        !picture(&mut history).is_empty()
    });
    let count = pictures.count();
    assert!((55..=60).contains(&count), "{count} a second");
}

/// The newest kept point is as old as the share given, and each before it one
/// step older.
#[test]
fn ages_run_up_to_now() {
    assert_eq!(ages(3, 0.25).collect::<Vec<_>>(), [-2.25, -1.25, -0.25]);
}
