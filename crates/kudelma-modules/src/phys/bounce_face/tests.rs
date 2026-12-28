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
    let rested = now(RESTED, 0.0, 0.0);
    assert!(run(&rested.runs, StateLook::Edge).is_empty());
    assert_eq!(place(&set, rested.named.expect("a place")), "At rest");
    let waiting = now(WAITING, 0.0, 0.0);
    assert!(run(&waiting.runs, StateLook::Bright).is_empty());
    assert_eq!(waiting.path, [[0.0, 0.0]]);
    assert_eq!(place(&set, waiting.named.expect("a place")), "At rest");
    assert_eq!((picture.named, place(&set, ball)), (None, String::new()));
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

/// A picture of `settings` and a ball in the arc `number`, whose peak is
/// `peak`, `along` of the way through it, with the knobs at `set`.
fn in_an_arc(set: [f32; 2], settings: [f32; 2], [number, peak, along]: [f32; 3]) -> StateNow {
    let height = peak * (1.0 - (2.0 * along - 1.0).powi(2));
    let points = [[settings[0].log2(), settings[1]], [number, along], [height, peak]];
    now(&params(set[0], set[1]), &points)
}

/// Checks that the ball of `picture` ends what was played, starts what is to
/// come, and lies with both inside the axis.
fn holds_the_ball(picture: &StateNow, name: &str) {
    let ([from, to], ball) = (picture.across.expect("an axis"), picture.path[0]);
    let (played, to_come) = (
        run(&picture.runs, StateLook::Bright),
        run(&picture.runs, StateLook::Edge),
    );
    let ends = [played.last(), to_come.first()].map(|point| *point.expect("a point"));
    for point in ends {
        let apart = (point[0] - ball[0]).abs().max((point[1] - ball[1]).abs());
        assert!(apart < 1e-5, "{name}: {point:?}, the ball at {ball:?}");
    }
    for [x, _] in played.iter().chain(to_come) {
        assert!((from..=to).contains(x), "{name}: {x} s on {from} to {to}");
    }
}

/// Keep at 0 in the middle of an arc removes the arcs before it from what the
/// settings now give, and the ball still lies on the arc it is in.
#[test]
fn the_ball_keeps_its_arc_when_keep_goes_to_nothing() {
    for number in [1.0, 2.0, 5.0] {
        let picture = in_an_arc([0.5, 0.0], [0.5, 0.0], [number, 0.36, 0.3]);
        holds_the_ball(&picture, &format!("arc {number}"));
    }
}

/// The axis holds the arc the ball is in, even one that the settings now
/// would not give: Fall 0.5 s with Keep at 0 is a whole fall of half a second,
/// and a rebound to 0.95 lasts almost a second more.
#[test]
fn the_axis_holds_the_arc_that_plays() {
    let picture = in_an_arc([0.5, 0.0], [0.5, 0.0], [1.0, 0.95, 0.75]);
    holds_the_ball(&picture, "a high rebound");
    assert_eq!(picture.across, Some([0.0, 2.0]));
}

/// While a cable moves Keep or Fall, the axis is that of the played fall, and
/// the floor runs under all of it.
#[test]
fn the_axis_follows_a_moved_setting() {
    for (set, played) in [([0.5, 0.0], [0.5, 0.64]), ([0.01, 0.6], [4.0, 0.6])] {
        let picture = in_an_arc(set, played, [1.0, played[1], 0.75]);
        holds_the_ball(&picture, "a moved setting");
        assert_eq!(picture.across, Some(across(&params(played[0], played[1]))));
    }
}

/// With nothing moved, the live picture has the still one's axis, although
/// its settings come rounded.
#[test]
fn a_still_setting_keeps_the_still_axis() {
    let round = |v: f32| (v * 2048.0).round() / 2048.0;
    for fall in [0.013f32, 0.2, 0.5, 1.7, 10.0] {
        for keep in [0.0, 0.31, 0.64, 0.95] {
            let points = [[round(fall.log2()), round(keep)], [0.0, 0.5], [0.75, 1.0]];
            let set = params(fall, keep);
            assert_eq!(now(&set, &points).across, Some(across(&set)), "{fall} {keep}");
        }
    }
}

/// An arc that Fall made shorter than the shortest is still the one the ball
/// is in, so it is drawn.
#[test]
fn an_arc_made_short_is_still_drawn() {
    let picture = in_an_arc([0.01, 0.0], [0.01, 0.0], [3.0, 0.001, 0.5]);
    holds_the_ball(&picture, "a short arc");
}
