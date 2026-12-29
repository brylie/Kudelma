//! The bar of a Scene: two ends, and a place between them
//! (`docs/design/scene.md`, The bar).
//!
//! It knows where the bar is and what is at its ends, and nothing of values or
//! of time. A Scene module says how much of a change's time is gone, and hands
//! the result to the engine as a [`SceneStep`]. So a letter, a hand, MIDI, and
//! a cable all move the same bar.

use super::{MAX_SCENES, SceneCurve, SceneDoing, SceneState, SceneStep};

/// The choices of the From and To parameters: the values as they are, or one
/// of the scenes.
pub const SCENE_ENDS: &[&str] = &["Now", "A", "B", "C", "D", "E", "F", "G", "H"];

/// An end is reached this near to it, and left past [`LEFT`].
const REACHED: f32 = 0.005;
/// An end is left when the bar is farther from it than this. It is more than
/// [`REACHED`], so a source that shakes at an end arrives once.
const LEFT: f32 = 0.01;

/// The place of an end on the bar.
const fn place_of(side: usize) -> f32 {
    if side == 0 { 0.0 } else { 1.0 }
}

/// The scene that a From or To parameter names, or `None` for "Now".
pub(crate) fn end_of(value: f32) -> Option<usize> {
    (value as usize).checked_sub(1).map(|scene| scene.min(MAX_SCENES - 1))
}

/// The value of a From or To parameter for an end.
pub(crate) fn end_value(end: Option<usize>) -> f32 {
    end.map_or(0.0, |scene| (scene + 1) as f32)
}

/// A timed change that runs.
#[derive(Debug, Clone, Copy)]
struct Goal {
    /// The end it goes to.
    side: usize,
    /// The place it started from.
    start: f32,
    /// How much of its time is gone, from 0 to 1.
    travel: f32,
}

/// The bar of one Scene. See the module docs.
#[derive(Debug, Clone)]
pub struct SceneBar {
    count: usize,
    there: usize,
    /// The scene at each end, or `None` for "Now".
    ends: [Option<usize>; 2],
    /// Where the bar is, before modulation.
    base: f32,
    /// What modulation adds.
    added: f32,
    /// The value of the cable that holds the bar, if it has one.
    cable: Option<f32>,
    /// The end the bar is at, or `None` between them.
    at: Option<usize>,
    /// The scene asked for last, from which Next and Previous count.
    asked: usize,
    /// A scene that waits: for its line, or with a cable for the bar to come
    /// to an end.
    waiting: Option<usize>,
    goal: Option<Goal>,
    /// The bar was put somewhere by an edit, which moves no control.
    placed: bool,
    /// What the edits put, before a step put it in order: the letter, the ends,
    /// and the place. A list with another number of scenes can come after them,
    /// and they count for that list.
    put: Option<(usize, [Option<usize>; 2], f32)>,
    /// A hand, MIDI, or a letter changed something that no step has seen.
    moved: bool,
    /// Where a hand moved the bar after an edit put it somewhere, with no step
    /// between the two. The edit moves no control and the hand does, so the
    /// hand has the step after it.
    hand: Option<f32>,
    following: Option<SceneState>,
    arrivals: u32,
    done: bool,
}

impl Default for SceneBar {
    /// One scene, with the bar at it.
    fn default() -> Self {
        Self {
            count: 1,
            there: 0,
            ends: [Some(0), Some(1)],
            base: 0.0,
            added: 0.0,
            cable: None,
            at: Some(0),
            asked: 0,
            waiting: None,
            goal: None,
            placed: true,
            put: None,
            moved: false,
            hand: None,
            following: None,
            arrivals: 0,
            done: false,
        }
    }
}

impl SceneBar {
    /// How many scenes there are.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The scene that is there.
    pub fn there(&self) -> usize {
        self.there
    }

    /// The scene asked for last.
    pub fn asked(&self) -> usize {
        self.asked
    }

    /// The scene that waits for its line. One that waits for a cable to come
    /// to an end is not among them.
    pub fn waiting(&self) -> Option<usize> {
        self.waiting.filter(|_| !self.cabled())
    }

    /// True while a timed change runs.
    pub fn runs(&self) -> bool {
        self.goal.is_some()
    }

    /// True for a copy that shows what another Scene does.
    pub fn follows(&self) -> bool {
        self.following.is_some()
    }

    /// True when the next step has work of its own.
    pub fn has_work(&self) -> bool {
        self.placed || self.moved || self.hand.is_some() || self.goal.is_some()
    }

    /// True once for each arrival: Done fires.
    pub fn take_done(&mut self) -> bool {
        std::mem::take(&mut self.done)
    }

    /// True when [`Self::read_cable`] gave a cable's value last.
    pub fn has_cable(&self) -> bool {
        self.cable.is_some()
    }

    /// True while a cable holds the bar. With one scene there is nothing to
    /// hold.
    fn cabled(&self) -> bool {
        self.cable.is_some() && self.count > 1
    }

    /// The exact place, with what a cable or modulation says.
    fn place(&self) -> f32 {
        match self.cable {
            _ if self.count < 2 => self.base,
            Some(cable) => cable,
            None => (self.base + self.added).clamp(0.0, 1.0),
        }
    }

    /// The scenes of the list changed in number. A bar that followed another
    /// one stops doing so.
    pub fn set_count(&mut self, count: usize) {
        self.following = None;
        let count = count.clamp(1, MAX_SCENES);
        if count == self.count {
            return;
        }
        self.count = count;
        if let Some((there, ends, base)) = self.put {
            (self.there, self.ends, self.base) = (there, ends, base);
            self.asked = there;
        }
        self.there = self.there.min(count - 1);
        self.asked = self.asked.min(count - 1);
        self.waiting = self.waiting.filter(|&scene| scene < count);
        self.placed = true;
    }

    /// Asks for a scene. Gives true when it waits for its line from now on.
    pub fn ask(&mut self, scene: usize) -> bool {
        let scene = scene.min(self.count - 1);
        self.asked = scene;
        self.put = None;
        if self.cabled() {
            if self.ends.contains(&Some(scene)) {
                self.waiting = None;
            } else if let Some(side) = self.at {
                self.ends[1 - side] = Some(scene);
                self.waiting = None;
            } else {
                self.waiting = Some(scene);
            }
            self.moved = true;
            return false;
        }
        let present = match self.goal {
            Some(goal) => self.ends[goal.side],
            None => self.at.map(|_| self.there),
        };
        if self.waiting.is_some() && Some(scene) == present {
            self.waiting = None;
        } else if self.goal.is_none() || Some(scene) != present {
            return self.waiting.replace(scene) != Some(scene);
        }
        false
    }

    /// A hand or MIDI moves the bar. It ends a change that runs, and takes
    /// away a scene that waits. A cable holds the bar against it.
    pub fn hold(&mut self, place: f32) {
        self.moved = true;
        if self.count > 1 && !self.cabled() {
            let place = place.clamp(0.0, 1.0);
            self.goal = None;
            self.waiting = None;
            if self.placed {
                self.hand = Some(place);
            } else {
                self.base = place;
                self.put = None;
            }
        }
    }

    /// Chooses the scene of an end that has no part in the mix. Any other
    /// choice does nothing.
    pub fn choose(&mut self, side: usize, end: Option<usize>) {
        self.moved = true;
        let far = self.at == Some(1 - side) && self.goal.is_none();
        if far && end.is_some_and(|scene| scene < self.count) && end != self.ends[1 - side] {
            self.ends[side] = end;
            self.put = None;
        }
    }

    /// Sets parameter `own` of the module, in the order of
    /// [`SceneParams::all`](super::SceneParams::all): the letter, From, the
    /// place, or To. So an edit puts the parts where they were, as when a patch
    /// opens or a step is undone. No control moves, and a change that runs ends.
    /// The next step puts the parts in order.
    pub fn put(&mut self, own: usize, value: f32) {
        let put = self.put.get_or_insert((self.there, self.ends, self.base));
        match own {
            0 => put.0 = (value as usize).min(MAX_SCENES - 1),
            2 => put.2 = value.clamp(0.0, 1.0),
            _ => put.1[own / 2] = end_of(value),
        }
        (self.there, self.ends, self.base) = *put;
        self.asked = self.there;
        // Another scene at the far end takes no wait away.
        if own.is_multiple_of(2) {
            self.waiting = None;
        }
        self.goal = None;
        self.hand = None;
        self.placed = true;
    }

    /// The value of the Position input, or `None` with no cable. A value that
    /// is no number is not read.
    pub fn read_cable(&mut self, value: Option<f32>) {
        if value.is_some() != self.cable.is_some() {
            // The cable comes or goes: what waited, waited for something else.
            self.waiting = None;
            self.goal = None;
            self.moved = true;
        }
        self.cable = value.map(|value| {
            if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                self.cable.unwrap_or(self.base)
            }
        });
    }

    /// The Position parameter with its modulation, or `None` without any.
    pub fn read_modulation(&mut self, value: Option<f32>) {
        self.added = value.filter(|value| value.is_finite()).map_or(0.0, |v| v - self.base);
    }

    /// Begins a step. `curve` is the module's. After an edit put the bar
    /// somewhere, the step is of that alone: call [`Self::end_step`] next.
    pub fn begin_step(&mut self, curve: SceneCurve) -> SceneStep {
        let placed = std::mem::take(&mut self.placed);
        self.moved = false;
        if placed {
            self.settle();
        } else if let Some(place) = self.hand.take().filter(|_| self.count > 1 && !self.cabled()) {
            self.base = place;
            self.put = None;
        }
        SceneStep {
            curve,
            placed,
            ..SceneStep::default()
        }
    }

    /// Puts the parts in order after an edit: the scene that is there stands
    /// at the end that the bar is at, and no scene stands at both.
    fn settle(&mut self) {
        let last = self.count - 1;
        self.there = self.there.min(last);
        if self.count == 1 {
            self.ends = [Some(0), Some(1)];
            self.base = 0.0;
            self.at = Some(0);
            return;
        }
        let place = self.place();
        self.at = (0..2).find(|&side| (place - place_of(side)).abs() <= REACHED);
        let there = Some(self.there);
        let mut fixed = self.at;
        if let Some(side) = self.at {
            // At "Now" no scene is there, so the letter says nothing of the
            // place: it is the one that arrived last.
            let at_scene = self.ends[side].is_some();
            if at_scene && self.ends[side] != there && self.ends[1 - side] == there && !self.cabled() {
                self.base = place_of(1 - side);
                self.at = Some(1 - side);
                fixed = self.at;
            } else if at_scene {
                self.ends[side] = there;
            }
        } else if self.ends.iter().all(|end| end.is_some() && *end != there) {
            // Between two others: the scene that is there takes one end.
            self.ends[0] = there;
        }
        // The other end takes any scene that is left.
        let keep = fixed.unwrap_or_else(|| usize::from(self.ends[0] != there));
        let other = 1 - keep;
        if self.ends[keep].is_some_and(|scene| scene > last) {
            self.ends[keep] = there;
        }
        if self.ends[other].is_some_and(|scene| scene > last || Some(scene) == self.ends[keep]) {
            self.ends[other] = (0..self.count).find(|&scene| Some(scene) != self.ends[keep] && Some(scene) != there);
            if self.ends[other].is_none() {
                self.ends[other] = there;
            }
        }
    }

    /// Starts a timed change to the scene that waited (rules 2, 4, and 5).
    /// `changed` says that a control differs from the end that the bar is at.
    pub fn start(&mut self, changed: bool, step: &mut SceneStep) {
        let Some(to) = self.waiting.take() else {
            return;
        };
        let side = self.ends.iter().position(|end| *end == Some(to));
        let side = match side {
            Some(side) => {
                if self.at == Some(1 - side) && changed {
                    self.ends[1 - side] = None;
                    step.hold = Some(1 - side);
                }
                side
            }
            // One scene: its own letter brings its controls back.
            None if self.count < 2 => 0,
            None => {
                let near = self.at.filter(|_| !changed);
                self.ends = [near.and_then(|side| self.ends[side]), Some(to)];
                if near.is_none() {
                    step.hold = Some(0);
                }
                self.base = 0.0;
                self.at = Some(0);
                1
            }
        };
        step.start = Some(self.place());
        self.goal = Some(Goal {
            side,
            start: self.base,
            travel: 0.0,
        });
    }

    /// The part `travel` of the change's time is gone. `ends` says that it is
    /// over.
    pub fn travel(&mut self, travel: f32, ends: bool, step: &mut SceneStep) {
        let Some(goal) = &mut self.goal else {
            return;
        };
        goal.travel = if ends { 1.0 } else { travel.clamp(0.0, 1.0) };
        let to = place_of(goal.side);
        self.base = if ends {
            to
        } else {
            goal.start + (to - goal.start) * goal.travel
        };
        step.travel = Some(goal.travel);
    }

    /// Ends a step: says where the bar is, and which end it left or reached.
    pub fn end_step(&mut self, changed: bool, step: &mut SceneStep) {
        if step.placed {
            (step.ends, step.place) = (self.ends, self.place());
            return;
        }
        if self.cabled() {
            self.base = self.place();
        }
        let place = self.place();
        let timed = self.goal.is_some();
        let over = self.goal.is_some_and(|goal| goal.travel >= 1.0);
        let before = self.at;
        if let Some(side) = self.at
            && (place - place_of(side)).abs() > LEFT
        {
            self.at = None;
            if !timed {
                step.left = true;
                if changed {
                    self.ends[side] = None;
                    step.hold = Some(side);
                }
            }
        }
        // A timed change arrives when its time is over, not a hair before.
        if self.at.is_none() && (!timed || over) {
            self.at = (0..2).find(|&side| (place - place_of(side)).abs() <= REACHED);
        }
        if before != self.at {
            self.put = None;
        }
        // A change that brings controls back stands still, and arrives too.
        if let Some(side) = self.at
            && (before != self.at || over)
        {
            step.arrived = Some(side);
            if let Some(scene) = self.ends[side] {
                self.there = scene;
            }
            if !timed && !self.cabled() {
                self.asked = self.there;
            }
            if self.cabled()
                && let Some(scene) = self.waiting.take()
            {
                self.ends[1 - side] = Some(scene);
            }
            self.arrivals = self.arrivals.wrapping_add(1);
            self.done = true;
        }
        if over {
            self.goal = None;
        }
        step.ends = self.ends;
        step.place = place;
    }

    /// Where the bar is now.
    pub fn state(&self) -> SceneState {
        if let Some(state) = self.following {
            return state;
        }
        let goal = self.goal.and_then(|goal| self.ends[goal.side]);
        let other = || self.ends.into_iter().flatten().find(|&scene| scene != self.there);
        let between = self.at.is_none() && self.count > 1;
        SceneState {
            count: self.count,
            there: self.there,
            ends: self.ends,
            base: self.base,
            at: self.at,
            coming: self.waiting.or(goal).or_else(|| other().filter(|_| between)),
            travel: self.goal.map_or(0.0, |goal| goal.travel),
            doing: if self.waiting.is_some() {
                if self.cabled() {
                    SceneDoing::WaitsForEnd
                } else {
                    SceneDoing::WaitsForLine
                }
            } else if self.goal.is_some() {
                SceneDoing::Morphs
            } else if between {
                SceneDoing::Held
            } else {
                SceneDoing::Rests
            },
            arrivals: self.arrivals,
        }
    }

    /// Shows the state of another Scene.
    pub fn follow(&mut self, state: &SceneState) {
        self.done |= self.following.is_some() && self.arrivals != state.arrivals;
        self.count = state.count.max(1);
        self.there = state.there;
        self.asked = state.there;
        self.ends = state.ends;
        self.base = state.base;
        self.at = state.at;
        self.arrivals = state.arrivals;
        self.waiting = None;
        self.goal = None;
        self.placed = false;
        self.moved = false;
        self.following = Some(*state);
    }

    /// Nothing comes. The scene that is there and the bar stay.
    pub fn reset(&mut self) {
        self.asked = self.there;
        self.waiting = None;
        self.goal = None;
        self.done = false;
    }
}

#[cfg(test)]
mod tests;
