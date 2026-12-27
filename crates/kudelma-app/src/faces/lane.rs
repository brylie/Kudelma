//! A lane face's picture and words, from its module's own sums and its
//! read-out (module-faces.md, The lane form; telemetry.md, Module
//! read-outs). Repeater, Gate Shaper, the Clock, and Clock Quantise draw it.

use crate::motion::{Gate, STEP};
use kudelma_canvas::{FacePicture, FaceValue, HandlePlace, LaneLayout, LaneLive, LaneLook, LaneMark, LanePicture};
use kudelma_core::{
    Controller, FaceDraw, FaceSpec, LaneAsk, LaneDraw, LaneGate, LaneRows, LaneScene, LaneState, ModuleDescriptor,
    ModuleId, Node, Tempo,
};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// How long a gate shows white at least, so one of a few samples is seen.
const FLASH: Duration = Duration::from_millis(100);

/// How many places a handle's track has across the plot.
const TRACK: usize = 128;

/// How far apart, as a share of the axis, a handle and its modulated place
/// stand before the dashed line shows.
const APART: f32 = 0.002;

/// What a lane face is worked out from beside its module's parameters.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Asked {
    /// What the module published.
    pub(crate) state: LaneState,
    /// The transport's tempo.
    pub(crate) tempo: Tempo,
    /// The axis in seconds that a drag holds.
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
    /// the axis a drag holds, or else what the module publishes now.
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

    /// The module's picture at `params`, on the axis a drag holds or its
    /// own.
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

/// How long the axis is now, in seconds, for a drag to hold.
pub(crate) fn axis(controller: &Controller, (id, node): (ModuleId, &Node), draw: &LaneDraw) -> f32 {
    asked_now(controller, id).scene(draw, &node.params).window
}

/// How high the second handle of a face with one row stands, as a share of
/// the plot: near the top, with room over it for its focus ring.
const ONE_ROW_TOP: f32 = 0.88;

/// How high handle `index` stands: on the lower row's middle, or, where
/// `both` ends of a gate have one, the start over it and the end under it.
/// On a face with one row the first stands on its middle, and the second near
/// its top, so the two are clear of each other at every setting.
fn height(rows: LaneRows, index: usize, both: bool) -> f32 {
    use kudelma_canvas::{ROW_APART, ROW_MIDDLE};
    match (rows, both, index) {
        (LaneRows::Two, false, _) => ROW_MIDDLE,
        (LaneRows::Two, true, 0) => ROW_MIDDLE + ROW_APART,
        (LaneRows::Two, true, _) => ROW_MIDDLE - ROW_APART,
        (_, _, 0) => 0.5,
        _ => ONE_ROW_TOP,
    }
}

/// True where the length that the handles divide is wide enough on the tile
/// to drag in. Under that one pixel is a large step, and the knobs set the
/// values.
fn room_to_drag(d: &ModuleDescriptor, face: &FaceSpec, scene: &LaneScene) -> bool {
    let style = &kudelma_style::DARK;
    let widget = d.panel.widgets.iter().find(|w| w.face_spec() == Some(face));
    let (Some(cycle), Some(widget)) = (scene.cycle, widget) else {
        return true;
    };
    let plot = f32::from(widget.kind.size().0) * style.canvas.tile.grid - 2.0 * style.faces.well.padding;
    cycle / scene.window * plot >= style.faces.lane.handle_cycle
}

/// The still part of the face: its handles and its words in sentences.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, asked: &Asked) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let Some(draw) = draw_of(face) else {
        return FaceValue::default();
    };
    let params = &node.params;
    let ask = asked.ask(params);
    let scene = asked.scene(&draw, params);
    let room = room_to_drag(d, face, &scene);
    let mut handles = Vec::new();
    let mut tracks = Vec::new();
    let mut readouts = Vec::new();
    for (index, handle) in face.handles.iter().enumerate() {
        let Some(param) = d.param_index(handle.along) else {
            continue;
        };
        let spec = &d.params[param];
        let place = scene.handles.get(index).copied().flatten();
        handles.push(HandlePlace {
            x: place.unwrap_or(0.0) / scene.window,
            y: height(draw.rows, index, face.handles.len() > 1),
            shown: room && place.is_some() && d.is_shown(param, params),
            lifted: None,
        });
        let position = |step: usize| {
            let at = step as f32 / TRACK as f32 * scene.window;
            spec.normalize((draw.value_at)(&ask, index, at).clamp(spec.min, spec.max))
        };
        tracks.push((0..=TRACK).map(position).collect());
        // The words under the rows say every handle's value, so a readout
        // would say it twice.
        readouts.push((String::new(), String::new()));
    }
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    parts.extend(scene.settings);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    scene.window.to_bits().hash(&mut hasher);
    for handle in &handles {
        (handle.x.to_bits(), handle.shown).hash(&mut hasher);
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles,
        tracks,
        readouts,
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
/// lasted 84.0 ms."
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
            LaneGate::Unplayed => LaneLook::Unplayed,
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

/// Where each handle would stand at the modulated parameters `live`, on an
/// axis of `window` seconds: none for one that a cable does not move, and
/// past 1 for one past the axis's end.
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
    let places = |params: &[f32]| asked.scene(&draw, params).handles;
    let d = node.descriptor;
    if !room_to_drag(d, face, &asked.scene(&draw, &node.params)) {
        return Vec::new();
    }
    let pairs = places(&node.params).into_iter().zip(places(live)).enumerate();
    pairs
        .filter_map(|(index, (set, live))| {
            let shown = d
                .param_index(face.handles.get(index)?.along)
                .is_some_and(|param| d.is_shown(param, &node.params));
            let (set, live) = (set? / window, live? / window);
            (shown && (set - live).abs() > APART).then_some([live, height(draw.rows, index, face.handles.len() > 1)])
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
            let behind = || self.session.lane_steps.get(&(id.0, widget)).is_some_and(|s| s.behind);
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
        let steps = &mut self.session.lane_steps;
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
