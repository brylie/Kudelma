use super::super::QUANTISE;
use super::*;
use kudelma_core::Tempo;

/// The picture at `set` over the defaults, of what the module published.
fn at(set: &[(usize, f32)], state: LaneState) -> LaneScene {
    let mut params: Vec<f32> = QUANTISE.params.iter().map(|p| p.default).collect();
    for &(index, value) in set {
        params[index] = value;
    }
    scene(&LaneAsk {
        params: &params,
        tempo: Tempo {
            bpm: 120.0,
            quarters_per_bar: 4.0,
        },
        state,
    })
}

/// A frame at `place` of its step.
fn frame(place: f32) -> Heard {
    Heard {
        rose: false,
        reset: false,
        grid: false,
        place,
    }
}

/// Plays `frames` from `source`.
fn play(source: Source, frames: &[Heard]) -> Shown {
    let mut shown = Shown::new(1_000.0);
    for &heard in frames {
        shown.frame(source, heard);
    }
    shown
}

/// The line that is lit.
fn lit(scene: &LaneScene) -> Option<f32> {
    scene.lines.iter().find(|line| line.lit).map(|line| line.at)
}

/// An event waits for the next line, goes out on it, moves to the left with
/// the grid, and leaves the picture.
#[test]
fn an_event_waits_and_goes_out() {
    let rose = Heard {
        rose: true,
        ..frame(0.6)
    };
    let grid = Heard {
        grid: true,
        ..frame(0.0)
    };
    let mut frames = vec![rose, frame(0.9)];
    let waits = at(&[], play(Source::Notes, &frames).state());
    assert_eq!(waits.words, "Waiting, 0.1 bars to go");
    assert_eq!((lit(&waits), waits.wait), (Some(3.0), Some([2.6, 3.0])));
    assert_eq!(waits.playhead, Some(2.9));
    assert_eq!(waits.boxes.len(), 1, "only where it came in");
    for line in [2.0, 1.0, 0.0] {
        frames.push(grid);
        let went = at(&[], play(Source::Notes, &frames).state());
        assert_eq!(went.words, "Went out on the line");
        assert_eq!(lit(&went), Some(line));
        assert_eq!(went.boxes[1].from, line);
        assert!((went.boxes[0].from - (line - 0.4)).abs() < 1e-5);
    }
    frames.push(grid);
    let gone = at(&[], play(Source::Notes, &frames).state());
    assert_eq!(gone.words, "Nothing waits");
    assert!(gone.boxes.is_empty() && lit(&gone).is_none());
}

/// An event on a grid point goes out at once, and one that came in at the
/// very start of a step still waits.
#[test]
fn an_event_on_the_line_does_not_wait() {
    let on = Heard {
        rose: true,
        grid: true,
        ..frame(0.0)
    };
    assert_eq!(play(Source::Notes, &[on]).state().times, [0.0, WENT]);
    let after = Heard { grid: false, ..on };
    assert_eq!(play(Source::Notes, &[after]).state().times, [0.0, WAITS]);
    let reset = Heard {
        reset: true,
        ..frame(0.3)
    };
    let dropped = play(Source::Notes, &[after, reset]);
    assert_eq!(at(&[], dropped.state()).words, "Nothing waits");
}

/// A wait shorter than a bar is counted in steps, as a phase's is.
#[test]
fn a_short_wait_is_in_steps() {
    let waits = LaneState {
        place: 0.35,
        times: [0.1, WAITS],
        ..LaneState::default()
    };
    let words = |set: &[(usize, f32)]| at(set, waits).words;
    assert_eq!(words(&[(Quantise::NOTE, 0.0)]), "Waiting, 2.6 bars to go");
    assert_eq!(words(&[(Quantise::NOTE, 18.0)]), "Waiting, 0.7 steps to go");
    assert_eq!(words(&[(Quantise::SOURCE, 1.0)]), "Waiting, 0.7 steps to go");
    // A cable in Phase sets the grid in Notes too.
    let cabled = LaneState { mode: 2, ..waits };
    assert_eq!(at(&[], cabled).words, "Waiting, 0.7 steps to go");
}

/// Nobody knows when the next clock comes, so its line is not drawn, and now
/// waits at the end of the step.
#[test]
fn a_late_clock_has_no_line() {
    let mut shown = Shown::new(1_000.0);
    let place = |shown: &mut Shown, frames: usize| {
        let mut place = shown.clock(true);
        for _ in 1..frames {
            place = shown.clock(false);
        }
        place
    };
    assert_eq!(place(&mut shown, 100), 0.0, "one clock gives no step");
    let halfway = place(&mut shown, 51);
    assert!((halfway - 0.5).abs() < 1e-6);
    // The step before was 51 frames, so 200 frames are past its end.
    assert_eq!(place(&mut shown, 200), 1.0);
    let waits = LaneState {
        place: 1.0,
        times: [0.5, WAITS],
        mode: 3,
        ..LaneState::default()
    };
    let scene = at(&[(Quantise::SOURCE, 2.0)], waits);
    assert_eq!(scene.words, "Waiting for a clock");
    assert_eq!(scene.lines.len(), 3);
    assert_eq!((lit(&scene), scene.wait), (None, None));
    assert_eq!(scene.playhead, Some(3.0));
}
