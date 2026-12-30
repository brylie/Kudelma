//! Bounce's face: the whole fall as shrinking arcs over the floor, with the
//! ball where it is now (living-systems.md, Bounce, rule 6).

use super::{Bounce, SHORTEST_ARC};
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, StateDraw, StateLive, StateLook, StateNow, StatePath, StateRun, StateTime, StateView,
};
use std::cmp::Ordering;

/// How many points one picture is made from: the settings the ball falls by,
/// which arc it is in and how far through it, and its
/// height with that arc's own peak.
pub(super) const POINTS: usize = 3;

/// The number of the arc a ball at rest is in: past every arc there is.
pub(super) const RESTED: f32 = 4096.0;

/// The number of the arc of a ball that has not been dropped.
pub(super) const WAITING: f32 = -1.0;

/// The lines a wide arc is drawn with.
const ARC_LINES: f32 = 32.0;

/// How much of the axis an arc drawn with all of them takes. A narrower one
/// takes fewer, so the last arcs cost little.
const WIDE: f32 = 0.12;

/// How far a height can be from the module's own by the rounding on its way
/// to the picture.
const ROUNDED: f32 = 1e-3;

/// The same for a setting: half the step a point is rounded to, with a
/// little room.
const ROUNDED_SETTING: f32 = 0.3e-3;

/// The first fall, or one arc after it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Arc {
    /// When it starts, in seconds from the drop.
    start: f32,
    /// How long it lasts, in seconds.
    length: f32,
    /// The height at its top.
    peak: f32,
    /// True for the first fall, which starts at its top.
    fall: bool,
}

impl Arc {
    /// When it ends.
    fn end(&self) -> f32 {
        self.start + self.length
    }

    /// The height at `along` of the way through it.
    fn height(&self, along: f32) -> f32 {
        let from_top = if self.fall { along } else { 2.0 * along - 1.0 };
        self.peak * (1.0 - from_top * from_top)
    }

    /// Its points from `from` to `to` of the way through it, on an axis
    /// `span` seconds long.
    fn points(&self, [from, to]: [f32; 2], span: f32) -> impl Iterator<Item = [f32; 2]> {
        let arc = *self;
        let share = arc.length / span / WIDE * (to - from);
        // An even number, so a whole arc has a point at its top.
        let lines = 2.0 * (share * ARC_LINES / 2.0).ceil().clamp(1.0, ARC_LINES / 2.0);
        (0..=lines as u32).map(move |i| {
            let along = from + (to - from) * i as f32 / lines;
            [arc.start + along * arc.length, arc.height(along)]
        })
    }
}

/// The first fall and every arc after it until the ball rests, by the rule
/// that `kudelma_dsp::systems::bounce` plays: each arc lasts the square root
/// of Keep times the one before, and one under [`SHORTEST_ARC`] is not taken.
fn arcs(fall: f32, keep: f32) -> Vec<Arc> {
    let mut arcs = vec![Arc {
        start: 0.0,
        length: fall,
        peak: 1.0,
        fall: true,
    }];
    bounce_on(&mut arcs, [fall, keep], keep);
    arcs
}

/// Adds the arc of this `peak` and every arc after it until the ball rests.
fn bounce_on(arcs: &mut Vec<Arc>, [fall, keep]: [f32; 2], mut peak: f32) {
    loop {
        let length = 2.0 * fall * peak.sqrt();
        if peak <= 0.0 || length < SHORTEST_ARC as f32 {
            return;
        }
        let start = arcs.last().map_or(0.0, Arc::end);
        arcs.push(Arc {
            start,
            length,
            peak,
            fall: false,
        });
        peak *= keep;
    }
}

/// The whole fall with the arc the ball is in as high as it is, and the arcs
/// after it following from there, with the place of that arc among them.
/// After a cable moved Keep, that is not the height the settings now would
/// give it, and the ball must lie on its arc. The settings now may also have
/// fewer arcs before it than the ball has played, so its place can be under
/// its number.
fn arcs_now(played: [f32; 2], number: usize, peak: f32) -> (Vec<Arc>, usize) {
    let mut whole = arcs(played[0], played[1]);
    // The peak comes rounded, so a small difference is none.
    let same = whole.get(number).is_some_and(|arc| (arc.peak - peak).abs() <= ROUNDED);
    if number == 0 || same {
        return (whole, number);
    }
    whole.truncate(number);
    let place = whole.len();
    // The ball is in this arc, so it is there however short it became.
    whole.push(Arc {
        start: end(&whole),
        length: 2.0 * played[0] * peak.max(0.0).sqrt(),
        peak,
        fall: false,
    });
    bounce_on(&mut whole, played, peak * played[1]);
    (whole, place)
}

/// When the ball rests, in seconds from the drop.
fn end(arcs: &[Arc]) -> f32 {
    arcs.last().map_or(0.0, Arc::end)
}

/// The settings, Fall and Keep.
fn set(params: &[f32]) -> [f32; 2] {
    [
        params[Bounce::FALL].clamp(0.01, 10.0),
        params[Bounce::KEEP].clamp(0.0, 0.95),
    ]
}

/// The settings the ball falls by, from a point that rounded them: the knobs'
/// own where they are the same but for the rounding, so the live picture is
/// the still one's while nothing moves them.
fn played(params: &[f32], [fall, keep]: [f32; 2]) -> [f32; 2] {
    let near = |a: f32, b: f32| (a - b).abs() <= ROUNDED_SETTING;
    let [set_fall, set_keep] = set(params);
    [
        if near(fall, set_fall.log2()) {
            set_fall
        } else {
            fall.exp2()
        },
        if near(keep, set_keep) { set_keep } else { keep },
    ]
}

/// The seconds across at the knobs' settings, for the still shape.
fn across(params: &[f32]) -> [f32; 2] {
    let [fall, keep] = set(params);
    holding(&arcs(fall, keep), fall)
}

/// The seconds across that hold `arcs`: up to the first of 1, 2, 5, 10 and
/// so on past their end, and never under two `fall` times, so the first
/// landing has room at its right.
fn holding(arcs: &[Arc], fall: f32) -> [f32; 2] {
    let whole = end(arcs).max(2.0 * fall);
    let step = 10f32.powf(whole.log10().floor());
    let round = [1.0, 2.0, 5.0].map(|n| n * step).into_iter().find(|&n| n >= whole);
    [0.0, round.unwrap_or(10.0 * step)]
}

/// The floor under an axis `to` seconds long, past both its ends: it runs
/// from edge to edge of the well.
fn floor(to: f32) -> StateRun {
    StateRun {
        look: StateLook::Wall,
        points: vec![[-10.0 * to, 0.0], [10.0 * to, 0.0]],
    }
}

/// The whole fall as the settings have it, none of it played: the still
/// shape.
fn shape(params: &[f32]) -> Vec<StateRun> {
    let ([fall, keep], [_, span]) = (set(params), across(params));
    let whole = arcs(fall, keep);
    vec![
        floor(span),
        StateRun {
            look: StateLook::Bright,
            points: whole.iter().flat_map(|arc| arc.points([0.0, 1.0], span)).collect(),
        },
    ]
}

/// The picture now, by the settings the ball falls by: what it has played
/// bright, what is to come dim, and the ball, on an axis that holds them all.
/// A ball that lies still is named by the start of the floor, so its words
/// say "At rest" on any axis.
fn now(params: &[f32], points: &[[f32; 2]]) -> StateNow {
    let &[[fall, keep], [index, along], [height, peak]] = points else {
        return StateNow {
            runs: Vec::new(),
            path: Vec::new(),
            named: None,
            across: None,
        };
    };
    let played = played(params, [fall, keep]);
    // A ball that waits has played no arc, and one at rest every one.
    let still = index < 0.0 || index >= RESTED;
    let (whole, place) = match index {
        ..0.0 => (arcs(played[0], played[1]), None),
        RESTED.. => (arcs(played[0], played[1]), Some(usize::MAX)),
        _ => {
            let (whole, place) = arcs_now(played, index as usize, peak);
            (whole, Some(place))
        }
    };
    let across = holding(&whole, played[0]);
    let [_, span] = across;
    let mut runs = vec![floor(span)];
    let (mut past, mut to_come) = (Vec::new(), Vec::new());
    let mut ball = [if place.is_none() { 0.0 } else { end(&whole) }, height];
    for (i, arc) in whole.iter().enumerate() {
        match place.map(|place| i.cmp(&place)) {
            Some(Ordering::Less) => past.extend(arc.points([0.0, 1.0], span)),
            Some(Ordering::Equal) => {
                past.extend(arc.points([0.0, along], span));
                to_come.extend(arc.points([along, 1.0], span));
                ball[0] = arc.start + along * arc.length;
            }
            Some(Ordering::Greater) | None => to_come.extend(arc.points([0.0, 1.0], span)),
        }
    }
    for (look, points) in [(StateLook::Edge, to_come), (StateLook::Bright, past)] {
        runs.push(StateRun { look, points });
    }
    StateNow {
        runs,
        path: vec![ball],
        named: still.then_some([0.0, 0.0]),
        across: Some(across),
    }
}

/// "At rest" for a ball that lies still, which [`now`] names by the start of
/// the floor: a ball that falls is at the top there.
fn place(_: &[f32], [seconds, height]: [f32; 2]) -> String {
    let still = height <= 1e-3 && seconds <= 0.0;
    if still { "At rest".to_string() } else { String::new() }
}

/// Bounce's face (module-faces.md, The shape form, Time across).
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::StateSpace,
    handles: &[],
    shows: &[],
    reads: &[],
    mode: None,
    draws: FaceDraw::StateSpace(StateDraw {
        views: &[StateView {
            x: "height",
            y: "height",
            frame: [0.0, 1.0],
            path: StatePath::Point,
            arms: None,
            cycles: 1,
        }],
        view: |_| 0,
        shape,
        rule: None,
        live: Some(StateLive {
            points: POINTS,
            draw: now,
        }),
        image: None,
        time: Some(StateTime {
            across,
            from_now: false,
        }),
        rate: "fall",
        place,
        handle: None,
        held: None,
    }),
};

#[cfg(test)]
mod tests;
