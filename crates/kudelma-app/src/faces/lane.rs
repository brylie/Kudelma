//! A lane face's picture and words, from its module's own sums and its
//! read-out (module-faces.md, The lane form; telemetry.md, Module
//! read-outs). Repeater, Gate Shaper, the Clock, and Clock Quantise draw it.

use crate::motion::{Gate, STEP};
use kudelma_canvas::{FacePicture, FaceValue, LaneLayout, LaneLive, LaneLook, LaneMark, LanePicture};
use kudelma_core::{
    Controller, FaceDraw, FaceSpec, LaneAsk, LaneDraw, LaneGate, LaneRows, LaneScene, LaneState, ModuleDescriptor,
    ModuleId, Node, Tempo,
};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// How long a gate shows white at least, so one of a few samples is seen.
const FLASH: Duration = Duration::from_millis(100);

/// How far, as a share of the axis, a cable moves a knob's place before the
/// dashed line shows.
const APART: f32 = 0.002;

/// What a lane face is worked out from beside its module's parameters.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Asked {
    /// What the module published.
    pub(crate) state: LaneState,
    /// The transport's tempo.
    pub(crate) tempo: Tempo,
    /// The axis in seconds that the turn of a knob holds.
    pub(crate) held: Option<f32>,
}

impl Asked {
    /// Nothing measured, on the face's own axis.
    pub(crate) fn at_rest(tempo: Tempo) -> Self {
        Self {
            state: LaneState::default(),
            tempo,
            held: None,
        }
    }

    /// What face `index` of module `id` shows: the state its step holds and
    /// the axis a knob's turn holds, or else what the module publishes now.
    pub(crate) fn read(
        controller: &Controller,
        (id, index): (ModuleId, usize),
        readings: &super::FaceReadings,
    ) -> Self {
        let key = (id.0, index);
        let state = readings.lanes.get(&key).copied();
        Self {
            state: state.unwrap_or_else(|| state_now(controller, id)),
            tempo: readings.tempo.unwrap_or_else(|| crate::scene::tempo_now(controller)),
            held: readings.held_axes.get(&key).copied(),
        }
    }

    /// The question for the module, at `params`.
    fn ask<'a>(&self, params: &'a [f32]) -> LaneAsk<'a> {
        LaneAsk {
            params,
            tempo: self.tempo,
            state: self.state,
        }
    }

    /// The module's picture at `params`, on the axis a knob's turn holds or
    /// its own.
    fn scene(&self, draw: &LaneDraw, params: &[f32]) -> LaneScene {
        let mut scene = (draw.scene)(&self.ask(params));
        scene.window = self.held.unwrap_or(scene.window).max(f32::MIN_POSITIVE);
        scene
    }
}

/// What `face` draws, if it is a lane face.
fn draw_of(face: &FaceSpec) -> Option<LaneDraw> {
    match face.draws {
        FaceDraw::Lane(draw) => Some(draw),
        _ => None,
    }
}

/// What module `id` publishes now, or nothing measured before its first
/// read-out.
fn state_now(controller: &Controller, id: ModuleId) -> LaneState {
    let mut words = [0; LaneState::WORDS];
    controller.readout(id, &mut words);
    LaneState::read(&words)
}

/// What the face of module `id` is worked out from now.
fn asked_now(controller: &Controller, id: ModuleId) -> Asked {
    Asked {
        state: state_now(controller, id),
        tempo: crate::scene::tempo_now(controller),
        held: None,
    }
}

/// How long the axis is now, in seconds, for a knob's turn to hold.
pub(crate) fn axis(controller: &Controller, (id, node): (ModuleId, &Node), draw: &LaneDraw) -> f32 {
    asked_now(controller, id).scene(draw, &node.params).window
}

/// The still part of the face: its axis and its words in sentences.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, asked: &Asked) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let Some(draw) = draw_of(face) else {
        return FaceValue::default();
    };
    let params = &node.params;
    let scene = asked.scene(&draw, params);
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    parts.extend(scene.settings);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    scene.window.to_bits().hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Lane(LanePicture {
            form: match draw.rows {
                LaneRows::Two => LaneLayout::Two,
                LaneRows::One => LaneLayout::One,
                LaneRows::Events => LaneLayout::Events,
            },
            window: scene.window,
            live: Vec::new(),
        }),
        ..FaceValue::default()
    }
}

/// What the spoken line adds of what the module measured: "The last gate in
/// lasted 84.0 ms." Empty where it measured nothing.
pub(crate) fn measured_words(face: &FaceSpec, node: &Node, asked: &Asked) -> String {
    draw_of(face)
        .map(|draw| asked.scene(&draw, &node.params).measured)
        .unwrap_or_default()
}

/// The whole spoken line of module `id`'s face now.
pub(crate) fn line_now(controller: &Controller, (id, node): (ModuleId, &Node), face: &FaceSpec) -> String {
    let asked = asked_now(controller, id);
    let line = value(node.descriptor, face, node, &asked).line;
    format!("{line} {}", measured_words(face, node, &asked))
        .trim_end()
        .to_string()
}

/// The moving part of the face: its gates on the axis, and what sounds.
pub(crate) fn live(face: &FaceSpec, node: &Node, asked: &Asked) -> LaneLive {
    let Some(draw) = draw_of(face) else {
        return LaneLive::default();
    };
    let scene = asked.scene(&draw, &node.params);
    let share = |seconds: f32| seconds / scene.window;
    let marks = scene.boxes.iter().map(|gate| LaneMark {
        look: match gate.kind {
            LaneGate::In => LaneLook::In,
            LaneGate::Next => LaneLook::Next,
            LaneGate::Out => LaneLook::Out,
            LaneGate::More => LaneLook::More,
        },
        from: share(gate.from),
        to: share(gate.to),
    });
    LaneLive {
        marks: marks.collect(),
        lines: scene.lines.iter().map(|line| (share(line.at), line.lit)).collect(),
        wait: scene.wait.map(|ends| ends.map(share)),
        now: scene
            .now
            .filter(|_| asked.state.high)
            .map(|(index, at)| (index, share(at))),
        playhead: scene.playhead.map(share),
        came: scene.came,
        words: scene.words,
    }
}

/// Where a cable moves each knob's place to at the modulated parameters
/// `live`, on an axis of `window` seconds: none for a knob that no cable
/// moves, and past 1 for one past the axis's end.
pub(crate) fn live_points(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    face: &FaceSpec,
    live: &[f32],
    window: f32,
) -> Vec<[f32; 2]> {
    let Some(draw) = draw_of(face) else {
        return Vec::new();
    };
    let asked = asked_now(controller, id);
    let places = |params: &[f32]| asked.scene(&draw, params).knobs;
    let moved = places(live);
    let shown = |param: usize| node.descriptor.is_shown(param, &node.params);
    let set = places(&node.params).into_iter().filter(|&(param, _)| shown(param));
    set.filter_map(|(param, set)| {
        let (_, live) = moved.iter().find(|knob| knob.0 == param)?;
        let (set, live) = (set / window, live / window);
        ((set - live).abs() > APART).then_some([live, 0.0])
    })
    .collect()
}

/// The picture one lane face shows, held between its steps.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LaneStep {
    gate: Gate,
    /// What the module published at the last read.
    read: Option<LaneState>,
    /// What the face shows.
    shown: LaneState,
    /// Until when the last gate shows, however short it was.
    until: Option<Instant>,
    /// True while what the face shows is not what the module says.
    behind: bool,
}

impl LaneStep {
    /// The state to show at `at`, after a read of `now`. A gate that started
    /// since the last read shows for [`FLASH`] at least. With reduced motion
    /// what is white changes at most every 250 ms, to the newest.
    fn take(&mut self, now: LaneState, reduced: bool, at: Instant) -> LaneState {
        // A count back at 0 is a module that was reset.
        let started = self.read.is_some_and(|read| read.starts != now.starts) && now.starts != 0;
        self.read = Some(now);
        let flash = if reduced { STEP } else { FLASH };
        if started {
            self.until = Some(at + flash);
        }
        let held = self.until.is_some_and(|until| at < until);
        if !held {
            self.until = None;
        }
        let lit = LaneState {
            high: now.high || held,
            ..now
        };
        self.shown = if !reduced || self.gate.open(at, STEP) {
            lit
        } else {
            LaneState {
                times: now.times,
                ..self.shown
            }
        };
        self.behind = held || self.shown.high != now.high;
        self.shown
    }
}

/// Every lane face's step, by (module, widget).
pub(crate) type LaneSteps = BTreeMap<(u32, usize), LaneStep>;

/// Each lane face of the patch: its module and widget.
fn faces(controller: &Controller) -> impl Iterator<Item = (ModuleId, usize, LaneDraw, &'static FaceSpec)> + '_ {
    controller.graph().nodes().filter_map(|(id, node)| {
        let (widget, face) = node.descriptor.face()?;
        Some((id, widget, draw_of(face)?, face))
    })
}

impl crate::App {
    /// True while a lane face on screen moves: a gate plays, or what the
    /// face shows is behind.
    pub(crate) fn a_lane_moves(&self) -> bool {
        let shown = self.session.seen.controls();
        let scope = crate::scene::LiveScope::of(shown.as_deref());
        faces(&self.session.controller).any(|(id, widget, draw, face)| {
            let plays = || {
                let read = face.reads.iter().position(|read| *read == draw.moving);
                read.and_then(|read| self.session.lights.get(&(id.0, widget, read)))
                    .is_some_and(|moving| *moving > 0.0)
            };
            let behind = || {
                let step = self.session.read_out_steps.lane.get(&(id.0, widget));
                step.is_some_and(|s| s.behind)
            };
            scope.takes(id, &self.session.hierarchy) && (plays() || behind())
        })
    }

    /// Reads every lane face's state, and gives what each shows at `now`.
    pub(crate) fn step_lanes(&mut self, now: Instant) -> BTreeMap<(u32, usize), LaneState> {
        let reduced = self.motion_reduced();
        let controller = &self.session.controller;
        let read: Vec<_> = faces(controller)
            .map(|(id, widget, ..)| ((id.0, widget), state_now(controller, id)))
            .collect();
        let steps = &mut self.session.read_out_steps.lane;
        steps.retain(|key, _| read.iter().any(|(face, _)| face == key));
        read.into_iter()
            .map(|(key, state)| (key, steps.entry(key).or_default().take(state, reduced, now)))
            .collect()
    }

    /// Moves the lane faces on a live frame, with nothing else filled.
    pub(crate) fn update_lanes(&mut self, now: Instant) {
        for ((module, widget), state) in self.step_lanes(now) {
            let session = &mut self.session;
            let id = ModuleId(module);
            let Some(node) = session.controller.graph().node(id) else {
                continue;
            };
            let Some(face) = node.descriptor.panel.widgets.get(widget).and_then(|w| w.face_spec()) else {
                continue;
            };
            let asked = Asked {
                state,
                tempo: crate::scene::tempo_now(&session.controller),
                held: session.gestures.held_axes().get(&(module, widget)).copied(),
            };
            crate::scene::fill_lane(
                &mut session.values,
                &session.hierarchy,
                (id, node, widget, face),
                &asked,
            );
        }
    }
}

#[cfg(test)]
mod tests;
