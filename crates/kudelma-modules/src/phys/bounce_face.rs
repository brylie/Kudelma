//! Bounce's face: the whole fall as shrinking arcs over the floor, with the
//! ball where it is now (living-systems.md, Bounce, rule 6).

use super::{Bounce, SHORTEST_ARC};
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, Handle, StateDraw, StateLive, StateLook, StateNow, StatePath, StateRun, StateTime,
    StateView,
};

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

/// How near Keep's handle comes to Fall's, in fall times, so that the two do
/// not lie on one another when Keep is 0.
const APART: f32 = 0.3;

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
/// after it following from there. After a cable moved Keep, that is not the
/// height the settings now would give it, and the ball must lie on its arc.
fn arcs_now(played: [f32; 2], index: f32, peak: f32) -> Vec<Arc> {
    let mut whole = arcs(played[0], played[1]);
    let place = index.max(0.0) as usize;
    // The peak comes rounded, so a small difference is none.
    let differs = whole.get(place).is_none_or(|arc| (arc.peak - peak).abs() > ROUNDED);
    if place > 0 && index < RESTED && differs {
        whole.truncate(place);
        bounce_on(&mut whole, played, peak);
    }
    whole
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

/// The seconds across: the first of 1, 2, 5, 10 and so on that holds the
/// whole fall, and never under two fall times, so Fall's handle has room at
/// its right.
fn across(params: &[f32]) -> [f32; 2] {
    let [fall, keep] = set(params);
    let whole = end(&arcs(fall, keep)).max(2.0 * fall);
    let step = 10f32.powf(whole.log10().floor());
    let round = [1.0, 2.0, 5.0].map(|n| n * step).into_iter().find(|&n| n >= whole);
    [0.0, round.unwrap_or(10.0 * step)]
}

/// The top of the first arc after the first fall.
fn first_arc([fall, keep]: [f32; 2]) -> [f32; 2] {
    [fall * (1.0 + keep.sqrt()), keep]
}

/// Fall's handle is on the first landing, and Keep's on the top of the arc
/// after it.
fn handle(params: &[f32], index: usize) -> [f32; 2] {
    let [fall, keep] = set(params);
    if index == 0 {
        [fall, 0.0]
    } else {
        let [x, y] = first_arc([fall, keep]);
        [x.max(fall * (1.0 + APART)), y]
    }
}

/// The floor, past both ends of the axis: it runs from edge to edge of the
/// well, also while a drag holds the axis.
fn floor(params: &[f32]) -> StateRun {
    let [_, to] = across(params);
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
        floor(params),
        StateRun {
            look: StateLook::Bright,
            points: whole.iter().flat_map(|arc| arc.points([0.0, 1.0], span)).collect(),
        },
    ]
}

/// The picture now, by the settings the ball falls by: what it has played
/// bright, what is to come dim, and the ball. While a cable moves a setting,
/// a dashed line runs from its handle to the place it plays.
fn now(params: &[f32], points: &[[f32; 2]]) -> StateNow {
    let &[[fall, keep], [index, along], [height, peak]] = points else {
        return StateNow {
            runs: Vec::new(),
            path: Vec::new(),
            named: None,
        };
    };
    let (played, [_, span]) = ([fall.exp2(), keep], across(params));
    let whole = arcs_now(played, index, peak);
    let mut runs = vec![floor(params)];
    let (mut past, mut to_come) = (Vec::new(), Vec::new());
    let mut ball = [if index < 0.0 { 0.0 } else { end(&whole) }, height];
    for (i, arc) in whole.iter().enumerate() {
        let i = i as f32;
        if i < index {
            past.extend(arc.points([0.0, 1.0], span));
        } else if i > index {
            to_come.extend(arc.points([0.0, 1.0], span));
        } else {
            past.extend(arc.points([0.0, along], span));
            to_come.extend(arc.points([along, 1.0], span));
            ball[0] = arc.start + along * arc.length;
        }
    }
    for (look, points) in [(StateLook::Edge, to_come), (StateLook::Bright, past)] {
        runs.push(StateRun { look, points });
    }
    let moved = [([played[0], 0.0], 0), (first_arc(played), 1)];
    for (to, index) in moved {
        let from = handle(params, index);
        let set = set(params);
        // The settings come rounded, so a small difference is none.
        if (played[index] - set[index]).abs() > 2e-3 * set[index].max(0.5 * index as f32) {
            runs.push(StateRun {
                look: StateLook::Shift,
                points: vec![from, to],
            });
        }
    }
    StateNow {
        runs,
        path: vec![ball],
        named: None,
    }
}

/// "At rest" for a ball on the floor before the drop or after the last arc.
fn place(params: &[f32], [seconds, height]: [f32; 2]) -> String {
    let [fall, keep] = set(params);
    let whole = end(&arcs(fall, keep));
    let still = height <= 1e-3 && (seconds <= 0.0 || seconds >= whole * 0.999);
    if still { "At rest".to_string() } else { String::new() }
}

/// Bounce's face (module-faces.md, The shape form, Time across).
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::StateSpace,
    handles: &[Handle::along("fall"), Handle::level("keep")],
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
        handle: Some(handle),
        tether: None,
    }),
};

#[cfg(test)]
mod tests;
