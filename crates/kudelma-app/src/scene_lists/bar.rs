//! The bar of a Scene in the app: From, Position, and To
//! (`docs/design/scene.md`, The bar on the tile and The bar).
//!
//! The engine moves the bar. Here is what the three controls say, which edits
//! they take, and where the bar will be after a press or "+", for the undo
//! step.

use super::{scene_name, stored};
use crate::App;
use kudelma_canvas::WidgetValue;
use kudelma_core::{
    Controller, Graph, InputRef, ModuleId, Node, SCENE_ENDS, SceneBar, SceneControl, SceneCurve, SceneDoing, SceneList,
    SceneParams, display, input,
};
use kudelma_modules::ui::SCENE;

/// Why the bar and To do nothing with one scene.
const ONE_SCENE: &str = "Add a second scene first";
/// Why the bar takes no hand.
const CABLED: &str = "Position comes from its cable";
/// What the words say of a scene that waits for a cable to bring the bar to an
/// end.
pub(super) const WAITS: &str = ": waits for the bar to reach an end";
/// Why From or To takes no other scene at the end that the bar is at.
const HERE: &str = "This scene is there now. Press a letter to change it.";
/// The same between the ends.
const BETWEEN: &str = "Both scenes are heard now. Go to an end first.";

/// The scene that a From or To parameter names, or `None` for "Now".
pub(super) fn end(value: f32) -> Option<usize> {
    (value.round().max(0.0) as usize).checked_sub(1)
}

/// The name of `end`: the scene's, or "Now".
pub(super) fn end_name(list: &SceneList, end: Option<usize>) -> String {
    end.map_or_else(|| SCENE_ENDS[0].to_owned(), |scene| scene_name(list, scene))
}

/// Writes the names of the scenes into `options`, the choices of From or To of
/// the Scene `id`: "Now", then each scene (scene.md, On the front panel).
pub(crate) fn name_options(graph: &Graph, id: ModuleId, options: &mut [String]) {
    let list = graph.scenes(id).cloned().unwrap_or_default();
    for (choice, option) in options.iter_mut().enumerate() {
        *option = end_name(&list, end(choice as f32));
    }
}

/// Writes the name of its scene into `value`, when parameter `index` of the
/// Scene `id` is From or To.
pub(crate) fn name_end(graph: &Graph, id: ModuleId, index: usize, value: &mut WidgetValue) {
    let Some(this) = Scene::of(graph, id) else {
        return;
    };
    if let Some(side) = [this.own.from, this.own.to].iter().position(|&end| end == index) {
        value.text = this.end_name(side);
        // The box can cut the name, and the hover text never does.
        value.words = Some(value.text.clone());
    }
}

/// The Scene `id`: its node, its own parameters, and what it stores.
struct Scene<'a> {
    graph: &'a Graph,
    id: ModuleId,
    node: &'a Node,
    own: SceneParams,
    list: SceneList,
}

impl<'a> Scene<'a> {
    /// The Scene `id` of `graph`, or `None` for another module.
    fn of(graph: &'a Graph, id: ModuleId) -> Option<Self> {
        let node = graph.node(id)?;
        Some(Self {
            graph,
            id,
            node,
            own: node.descriptor.role.scene_params()?,
            list: graph.scenes(id).cloned().unwrap_or_default(),
        })
    }

    /// The end at `side`.
    fn end(&self, side: usize) -> Option<usize> {
        end(self.node.params[[self.own.from, self.own.to][side]])
    }

    /// The end the bar is at, or `None` between them.
    fn at(&self) -> Option<usize> {
        self.bar().state().at
    }

    /// True while a cable holds the bar.
    fn cabled(&self) -> bool {
        let port = input!(SCENE, "position").index();
        self.graph.source_of(InputRef { module: self.id, port }).is_some()
    }

    /// The bar as the module has it at rest.
    fn bar(&self) -> SceneBar {
        let mut bar = SceneBar::default();
        bar.set_count(self.list.count());
        for (own, index) in self.own.all().into_iter().enumerate() {
            bar.put(own, self.node.params[index]);
        }
        if self.cabled() {
            bar.read_cable(Some(self.node.params[self.own.position]));
        }
        step(&mut bar);
        bar
    }

    /// The name of an end, as the words say it.
    fn end_name(&self, side: usize) -> String {
        end_name(&self.list, self.end(side))
    }
}

/// What a press on the letter of `scene` says while a cable holds the bar of
/// the Scene `id`: `None` with no cable, and nothing for a scene that is at an
/// end already.
pub(super) fn cabled_press(graph: &Graph, id: ModuleId, scene: usize) -> Option<Option<&'static str>> {
    let this = Scene::of(graph, id).filter(Scene::cabled)?;
    let known = [0, 1].iter().any(|&side| this.end(side) == Some(scene));
    Some(match this.at() {
        _ if known => None,
        Some(_) => Some(": at the other end of the bar"),
        None => Some(WAITS),
    })
}

/// One step of a bar with no time.
fn step(bar: &mut SceneBar) {
    let mut step = bar.begin_step(SceneCurve::Even);
    bar.end_step(false, &mut step);
}

/// The value of `control` at `end` of the bar.
pub(crate) fn value_at(control: &SceneControl, spec: &kudelma_core::ParamSpec, end: Option<usize>) -> Option<f32> {
    match end {
        Some(scene) => stored(control, spec, scene),
        None => Some(spec.clamp(spec.read_saved(control.now.as_ref()?).ok()?)),
    }
}

/// Where a press on a letter brings the bar.
pub(crate) struct Pressed {
    /// The Scene's own parameters after it, in the order of
    /// [`SceneParams::all`].
    pub(crate) own: [f32; 4],
    /// True when an end holds the values as they were before the press.
    pub(crate) holds: bool,
    /// True when the controls go to the scene. With a cable they do not.
    pub(crate) arrives: bool,
}

/// Where a press on the letter of `scene` brings the bar of the Scene `id`.
pub(crate) fn pressed(graph: &Graph, id: ModuleId, scene: usize) -> Option<Pressed> {
    let this = Scene::of(graph, id)?;
    let mut bar = this.bar();
    let near = this.at().map(|side| this.end(side));
    let changed = near.is_some_and(|near| {
        this.list.controls.iter().any(|control| {
            let node = graph.node(control.target);
            let spec = node.and_then(|node| node.spec(control.param));
            let now = node.and_then(|node| node.params.get(control.param).copied());
            spec.is_some_and(|spec| value_at(control, &spec, near).is_some_and(|value| Some(value) != now))
        })
    });
    bar.ask(scene);
    let mut step = bar.begin_step(SceneCurve::Even);
    let arrives = bar.waiting().is_some();
    if arrives {
        bar.start(changed, &mut step);
        bar.travel(1.0, true, &mut step);
    }
    bar.end_step(changed, &mut step);
    Some(Pressed {
        own: bar.state().own(),
        holds: step.hold.is_some(),
        arrives,
    })
}

/// True when a press on the letter of `scene` changes nothing in the patch yet:
/// a cable holds the bar of the Scene `id` between its ends, and the scene
/// waits until it comes to one.
pub(crate) fn waits(graph: &Graph, id: ModuleId, scene: usize) -> bool {
    cabled_press(graph, id, scene) == Some(Some(WAITS))
}

/// What a hand on the bar does, for a move that the engine has not heard of.
/// `own` has the bar before the move, and it goes to `place`, in a Scene of
/// `count` scenes. `changed` says whether a control differs from an end. Gives
/// the own parameters after the move, and what the engine is asked for.
pub(crate) fn moved(
    own: [f32; 4],
    count: usize,
    place: f32,
    changed: impl Fn(Option<usize>) -> bool,
) -> ([f32; 4], kudelma_core::SceneStep) {
    let mut bar = SceneBar::default();
    bar.set_count(count);
    for (own, value) in own.into_iter().enumerate() {
        bar.put(own, value);
    }
    step(&mut bar);
    let state = bar.state();
    let changed = state.at.is_some_and(|side| changed(state.ends[side]));
    bar.hold(place);
    let mut step = bar.begin_step(SceneCurve::Even);
    bar.end_step(changed, &mut step);
    (bar.state().own(), step)
}

/// The own parameters of the Scene `id` once "+" has added a scene. With a
/// cable between two scenes, nothing but the list changes.
pub(super) fn added(graph: &Graph, id: ModuleId) -> Option<[f32; 4]> {
    let this = Scene::of(graph, id)?;
    let new = this.list.count();
    let state = this.bar().state();
    let value = |scene: usize| (scene + 1) as f32;
    if !this.cabled() {
        return Some([new as f32, value(state.there), 1.0, value(new)]);
    }
    let mut own = state.own();
    if let Some(side) = state.at {
        own[0] = new as f32;
        own[[1, 3][side]] = value(new);
    }
    Some(own)
}

/// The own parameters of the Scene `id` once `scene` is taken away, with the
/// bar at an end.
pub(super) fn removed(graph: &Graph, id: ModuleId, scene: usize) -> Option<[f32; 4]> {
    let this = Scene::of(graph, id)?;
    let state = this.bar().state();
    let there = if scene <= state.there {
        state.there.saturating_sub(1)
    } else {
        state.there
    };
    let moved = |side: usize| match state.ends[side] {
        // The scene before it takes the letter, and so its end.
        Some(_) if state.at == Some(side) => (there + 1) as f32,
        Some(end) if end > scene => end as f32,
        Some(end) => (end + 1) as f32,
        None => 0.0,
    };
    let mut bar = SceneBar::default();
    bar.set_count(this.list.count() - 1);
    for (own, value) in [there as f32, moved(0), state.base, moved(1)].into_iter().enumerate() {
        bar.put(own, value);
    }
    step(&mut bar);
    Some(bar.state().own())
}

/// Writes into `value`, of the control on parameter `index` of the Scene `id`,
/// what only the bar's three controls say: why one takes no edit, the choices
/// it leaves out, and the words of the place.
pub(crate) fn dress(graph: &Graph, id: ModuleId, index: usize, value: &mut WidgetValue) {
    let Some(this) = Scene::of(graph, id) else {
        return;
    };
    let (one, at) = (this.list.count() < 2, this.at());
    if index == this.own.position {
        value.veiled = one;
        value.driven = if one {
            Some(ONE_SCENE.to_owned())
        } else {
            this.cabled().then(|| CABLED.to_owned())
        };
        value.words = (!one).then(|| format!("{} from {} to {}", value.text, this.end_name(0), this.end_name(1)));
        return;
    }
    let Some(side) = [this.own.from, this.own.to].iter().position(|&end| end == index) else {
        return;
    };
    let why = match at {
        _ if one => Some(ONE_SCENE),
        Some(at) if at != side => None,
        Some(_) => Some(HERE),
        None => Some(BETWEEN),
    };
    value.veiled = why.is_some();
    value.driven = why.map(str::to_owned);
    if one && side == 1 {
        value.text = "\u{2013}".to_owned();
    }
    value.left_out = (0..SCENE_ENDS.len())
        .filter(|&choice| !this.takes(side, choice))
        .fold(0, |mask, choice| mask | 1 << choice);
}

/// True for the Position of a Scene in a timed morph. With motion reduced it
/// then takes its steps with the Scene list.
pub(crate) fn moves_by_itself(controller: &Controller, id: ModuleId, index: usize) -> bool {
    let own = controller
        .graph()
        .node(id)
        .and_then(|node| node.descriptor.role.scene_params());
    own.is_some_and(|own| own.position == index)
        && controller
            .display(id, display!(SCENE, "doing").index())
            .is_some_and(|doing| SceneDoing::ALL.get(doing.round().max(0.0) as usize) == Some(&SceneDoing::Morphs))
}

/// Keeps the place that the bar `old` shows in `new`.
pub(crate) fn keep(old: Option<&WidgetValue>, new: &mut WidgetValue) {
    if let Some(old) = old {
        new.position = old.position;
        new.text.clone_from(&old.text);
        new.words.clone_from(&old.words);
    }
}

/// Brings the bar of the Scene `id` to its place now, on every tile that `old`
/// is of.
pub(super) fn step_to_now(controller: &Controller, id: ModuleId, old: &WidgetValue) -> Option<WidgetValue> {
    let this = Scene::of(controller.graph(), id)?;
    let (index, mut value) = (this.own.position, old.clone());
    let place = this.node.params[index];
    value.position = place;
    value.text = crate::param::format(&this.node.descriptor.params[index], place);
    dress(controller.graph(), id, index, &mut value);
    Some(value)
}

impl Scene<'_> {
    /// True when the list of the end at `side` has `choice`: a scene that is
    /// not at the other end.
    fn takes(&self, side: usize, choice: usize) -> bool {
        end(choice as f32).is_some_and(|scene| scene < self.list.count() && Some(scene) != self.end(1 - side))
    }
}

/// What an edit of one of a Scene's own parameters does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum OwnEdit {
    /// It is not one of them.
    Other,
    /// Nothing: the control takes no edit now.
    Refused,
    /// An end gets this value.
    End(f32),
    /// A hand moves the bar.
    Move,
}

impl App {
    /// What setting parameter `index` of `module` to `value` does, for a
    /// control of a Scene's bar.
    pub(crate) fn own_edit(&self, module: ModuleId, index: usize, value: f32) -> OwnEdit {
        let Some(this) = Scene::of(self.session.controller.graph(), module) else {
            return OwnEdit::Other;
        };
        let one = this.list.count() < 2;
        if index == this.own.position {
            return if one || this.cabled() {
                OwnEdit::Refused
            } else {
                OwnEdit::Move
            };
        }
        let Some(side) = [this.own.from, this.own.to].iter().position(|&end| end == index) else {
            return OwnEdit::Other;
        };
        if one || this.at() != Some(1 - side) {
            return OwnEdit::Refused;
        }
        // An arrow key that comes to a choice the list leaves out goes past it.
        let (now, asked) = (this.node.params[index] as usize, value.round().max(0.0) as usize);
        let found = if asked < now {
            (0..=asked).rev().find(|&choice| this.takes(side, choice))
        } else {
            (asked..SCENE_ENDS.len()).find(|&choice| this.takes(side, choice))
        };
        found.map_or(OwnEdit::Refused, |choice| OwnEdit::End(choice as f32))
    }

    /// Before the step of a drag of a bar is recorded: the values that the
    /// engine has set are the step's.
    pub(crate) fn settle_moved_scene(&mut self) {
        let Some(id) = self.session.edits.moved_scene() else {
            return;
        };
        self.sync_midi_values();
        self.touch_scene(id);
        let waits = self.session.controller.scene_move_waits(id);
        self.session.edits.note_move_waits(waits);
        if self.session.step_name.is_none() {
            self.session.step_name = Some("move Scene".to_owned());
        }
    }

    /// Makes the controls of the Scene `id` and its own parameters part of the
    /// edit in progress.
    pub(crate) fn touch_scene(&mut self, id: ModuleId) {
        let graph = self.session.controller.graph();
        let held = graph.scenes(id).into_iter().flat_map(|list| &list.controls);
        let own = graph.node(id).and_then(|node| node.descriptor.role.scene_params());
        let moved: Vec<(u32, usize)> = held
            .map(|control| (control.target.0, control.param))
            .chain(own.into_iter().flat_map(|own| own.all().map(|index| (id.0, index))))
            .collect();
        for (module, param) in moved {
            self.session.edits.touch(module, param);
        }
    }
}

#[cfg(test)]
mod tests;
