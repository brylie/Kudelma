use super::*;
use kudelma_dsp::systems::bounce::Bounce as Ball;

/// Bounce's parameters with this Fall and Keep.
fn params(fall: f32, keep: f32) -> Vec<f32> {
    let mut values: Vec<f32> = super::super::BOUNCE.params.iter().map(|p| p.default).collect();
    values[Bounce::FALL] = fall;
    values[Bounce::KEEP] = keep;
    values
}

/// The run of `look` in a picture.
fn run(runs: &[StateRun], look: StateLook) -> &[[f32; 2]] {
    &runs
        .iter()
        .find(|run| run.look == look)
        .expect("a run of the look")
        .points
}

/// The drawn arcs are the ones the module plays: each landing falls where the
/// ball's own arithmetic puts it, and the ball rests at the last one.
#[test]
fn the_arcs_are_the_ones_the_ball_takes() {
    for (fall, keep) in [(0.5, 0.6), (0.1, 0.95), (2.0, 0.0)] {
        let drawn: Vec<f32> = arcs(fall, keep).iter().map(Arc::end).collect();
        let mut ball = Ball::new();
        ball.release();
        let step = 1.0 / 10_000.0;
        let mut played = Vec::new();
        for i in 1.. {
            let tick = ball.tick(step, f64::from(keep), SHORTEST_ARC / f64::from(fall));
            if tick.landed {
                played.push((f64::from(i) * step) as f32 * fall);
            }
            if tick.settled {
                break;
            }
        }
        assert_eq!(drawn.len(), played.len(), "{fall} {keep}");
        for (a, b) in drawn.iter().zip(&played) {
            assert!((a - b).abs() < 1e-3 * fall.max(*b), "{fall} {keep}: {a} {b}");
        }
    }
}

/// The axis ends on a round number past the whole fall, with room at the
/// right of the first landing.
#[test]
fn the_axis_holds_the_whole_fall() {
    assert_eq!(across(&params(0.5, 0.6)), [0.0, 5.0]);
    for fall in [0.01, 0.3, 10.0] {
        for keep in [0.0, 0.5, 0.95] {
            let [_, span] = across(&params(fall, keep));
            assert!(span >= end(&arcs(fall, keep)) * 0.999 && span >= 2.0 * fall * 0.999);
        }
    }
}

/// Fall's handle is on the first landing and Keep's on the next arc's top;
/// with Keep at 0 the two stay apart.
#[test]
fn the_handles_sit_on_the_fall() {
    let set = params(0.5, 0.64);
    assert_eq!(handle(&set, 0), [0.5, 0.0]);
    let [x, y] = handle(&set, 1);
    assert!((x - 0.9).abs() < 1e-6 && (y - 0.64).abs() < 1e-6);
    assert!(handle(&params(0.5, 0.0), 1)[0] > 0.6);
}

/// In the middle of an arc, what was played ends at the ball and what comes
/// starts there. At rest all of it is played, and before the drop none.
#[test]
fn the_played_part_ends_at_the_ball() {
    let set = params(0.5, 0.64);
    let settings = [0.5f32.log2(), 0.64];
    let now = |arc: f32, along: f32, height: f32| {
        now(
            &set,
            &[settings, [arc, along], [height, 0.64f32.powf(arc.clamp(0.0, 9.0))]],
        )
    };
    let picture = now(1.0, 0.5, 0.64);
    let ball = picture.path[0];
    assert!((ball[0] - 0.9).abs() < 1e-5 && ball[1] == 0.64);
    for (point, name) in [
        (run(&picture.runs, StateLook::Bright).last(), "played"),
        (run(&picture.runs, StateLook::Edge).first(), "to come"),
    ] {
        let point = point.expect(name);
        assert!(
            (point[0] - ball[0]).abs() < 1e-5 && (point[1] - ball[1]).abs() < 1e-5,
            "{name}"
        );
    }
    assert!(!picture.runs.iter().any(|run| run.look == StateLook::Shift));
    let rested = now(RESTED, 0.0, 0.0);
    assert!(run(&rested.runs, StateLook::Edge).is_empty());
    assert_eq!(place(&set, rested.path[0]), "At rest");
    let waiting = now(WAITING, 0.0, 0.0);
    assert!(run(&waiting.runs, StateLook::Bright).is_empty());
    assert_eq!(waiting.path, [[0.0, 0.0]]);
    assert_eq!(place(&set, waiting.path[0]), "At rest");
    assert_eq!(place(&set, ball), "");
}

/// While a cable holds Keep elsewhere, a dashed line runs from its handle to
/// the arc that plays.
#[test]
fn a_moved_setting_ties_its_handle_to_what_plays() {
    let set = params(0.5, 0.64);
    let picture = now(&set, &[[-1.0, 0.25], [0.0, 0.5], [0.75, 1.0]]);
    let line = run(&picture.runs, StateLook::Shift);
    assert_eq!(line[0], handle(&set, 1));
    assert!((line[1][0] - 0.75).abs() < 1e-5 && line[1][1] == 0.25);
}

/// After a cable moved Keep, the ball still lies on its arc, and the arcs to
/// come follow from that arc's own height.
#[test]
fn the_ball_lies_on_its_arc_after_keep_moved() {
    let set = params(0.5, 0.64);
    let picture = now(&set, &[[-1.0, 0.64], [2.0, 0.25], [0.3, 0.4]]);
    let ball = picture.path[0];
    let to_come = run(&picture.runs, StateLook::Edge);
    let played = run(&picture.runs, StateLook::Bright);
    for point in [to_come[0], played[played.len() - 1]] {
        assert!((point[0] - ball[0]).abs() < 1e-5 && (point[1] - 0.3).abs() < 1e-5);
    }
    let next = to_come
        .iter()
        .filter(|p| p[0] > ball[0] + 0.5)
        .fold(0.0f32, |top, p| top.max(p[1]));
    assert!((next - 0.4 * 0.64).abs() < 1e-5, "{next}");
}

/// A whole arc is drawn to its top, however narrow it is.
#[test]
fn every_arc_reaches_its_top() {
    for arc in arcs(0.5, 0.95) {
        let top = arc.points([0.0, 1.0], 20.0).fold(0.0f32, |top, p| top.max(p[1]));
        assert!((top - arc.peak).abs() < 1e-5, "{arc:?}: {top}");
    }
}
