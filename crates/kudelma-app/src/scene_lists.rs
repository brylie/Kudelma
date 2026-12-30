//! A Scene's list in the app (`docs/design/scene.md`): what it shows, and what
//! a press on a letter, "+", Store, or a line does.
//!
//! The controller holds what each Scene stores. The list has a still part and a
//! live part, so a morph changes only dots, values, and words.

pub(crate) mod bar;

use crate::App;
use crate::menus::MenuItem;
use kudelma_canvas::{
    SceneAction, SceneBetween, SceneCurves, SceneLine, SceneListStill, SceneListValue, SceneLive, SceneMark, ScenePart,
    SceneTrack, WidgetValue, scene_letter, unnamed_scene,
};
use kudelma_core::{
    Controller, ModuleId, Node, ParamSpec, SavedValue, SceneControl, SceneCurve, SceneDoing, SceneList, WidgetKind,
    display, param,
};
use kudelma_modules::ui::SCENE;
use kudelma_patch::Hierarchy;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

/// Which line each list has first, by tile and widget. View state: it is in no
/// file and in no undo step.
#[derive(Debug, Default)]
pub(crate) struct SceneLists {
    first: BTreeMap<(u32, usize), usize>,
    /// When the moving part was last drawn, and at which beat of the change,
    /// by tile and widget. With motion reduced it takes a step a beat.
    drawn: BTreeMap<(u32, usize), (Instant, u64)>,
    /// The values of Copy scene.
    copied: Vec<SceneValue>,
}

#[cfg(test)]
impl SceneLists {
    /// True with no scrolled list and no copied scene.
    pub(crate) fn is_empty(&self) -> bool {
        self.first.is_empty() && self.copied.is_empty()
    }
}

/// A value of a copied scene, and the control it is for.
type SceneValue = ((ModuleId, usize), SavedValue);

/// An item of a letter's menu, less Rename, which opens the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPick {
    /// Keep the scene's values for Paste.
    Copy,
    /// Put the kept values into the scene.
    Paste,
    /// Take the scene away.
    Remove,
}

/// Why the only scene cannot be removed.
const ONLY_SCENE: &str = "A Scene has at least one scene.";
/// Why a scene cannot be removed during a change.
const WAIT: &str = "Wait until the scene has arrived.";
/// Why Paste is off.
const NO_COPY: &str = "Copy a scene first.";

/// The parts of a list that a screen reader finds: each line with its curve
/// after it, and then the row, as they are drawn.
pub(crate) fn pieces(list: &SceneListValue) -> Vec<crate::a11y::tree::Piece> {
    let lines = (0..list.still.lines.len()).flat_map(|line| {
        [ScenePart::Line(line), ScenePart::Curve(line)]
            .into_iter()
            .filter_map(|part| list.cell(part).filter(|&cell| list.part(cell).is_some()))
    });
    let row = (0..list.row().len()).map(|step| (0, step));
    lines
        .chain(row)
        .map(|(lane, step)| crate::a11y::tree::Piece::Cell { lane, step })
        .collect()
}

/// The choices of the lists on the lines, as pieces. Only an open list has
/// their nodes.
pub(crate) fn curve_options(list: &SceneListValue) -> impl Iterator<Item = crate::a11y::tree::Piece> {
    let choices = list.still.curves.names.len();
    (0..list.still.lines.len())
        .filter(|&line| list.curve(line).is_some())
        .flat_map(move |line| (0..choices).map(move |choice| crate::a11y::tree::Piece::CurveOption { line, choice }))
}

/// What the list on a line's icon offers, in a Scene at `curve`.
fn curves(curve: SceneCurve) -> SceneCurves {
    let follow = ["As the Scene".to_string()];
    let names = SceneCurve::ALL.map(|curve| curve.name().to_string());
    let icons = SceneCurve::ALL.map(crate::param::curve_icon);
    SceneCurves {
        names: follow.into_iter().chain(names).collect(),
        icons: [crate::param::curve_icon(curve)].into_iter().chain(icons).collect(),
        notes: vec![curve.name()],
    }
}

/// The curve that the Scene `node` is at.
fn scene_curve(node: &Node) -> SceneCurve {
    curve_in(&node.params)
}

/// The curve in the parameters `values` of a Scene.
pub(crate) fn curve_in(values: &[f32]) -> SceneCurve {
    let at = values[param!(SCENE, "curve").index()].round().max(0.0) as usize;
    SceneCurve::ALL.get(at).copied().unwrap_or_default()
}

/// The choice of [`curves`] that `control` is at: 0 follows the Scene.
fn curve_choice(control: &SceneControl) -> usize {
    control.curve.map_or(0, |curve| curve as usize + 1)
}

/// What wakes the list `at` of the Scene `id`: which scene is there, which
/// comes, and how far it is.
pub(crate) fn live_reads(
    at: (u32, usize),
    id: ModuleId,
    d: &kudelma_core::ModuleDescriptor,
) -> Vec<crate::subscriptions::Wanted> {
    let reads = [
        display!(SCENE, "there"),
        display!(SCENE, "coming"),
        display!(SCENE, "travel"),
        display!(SCENE, "doing"),
    ];
    let read = |key: kudelma_core::DisplayKey| {
        let index = key.index();
        let range = Some(d.displays[index].range);
        ((at.0, at.1, index), (id, index), range, None, false)
    };
    reads.map(read).to_vec()
}

/// How many beats of the change are done, or seconds for a morph in seconds.
fn beats_done(controller: &Controller, node: &Node, now: Now) -> u64 {
    let value = |key: kudelma_core::ParamKey| node.params[key.index()];
    let each = match value(param!(SCENE, "unit")).round() as i32 {
        1 => crate::scene::played_signature(controller).numerator as f32,
        _ => 1.0,
    };
    (value(param!(SCENE, "morph")) * now.travel * each) as u64
}

/// What a Scene does now.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Now {
    /// The scene that is there.
    there: usize,
    /// The scene at each end of the bar, or `None` for "Now".
    ends: [Option<usize>; 2],
    /// Where the bar is.
    place: f32,
    /// What the bar does.
    doing: SceneDoing,
    /// The scene that comes.
    coming: Option<usize>,
    /// How much of the change is done, from 0 to 1.
    travel: f32,
}

/// What the Scene `node`, which holds `count` scenes, does now.
fn now(controller: &Controller, id: ModuleId, node: &Node, count: usize) -> Now {
    let read = |key: kudelma_core::DisplayKey| controller.display(id, key.index()).unwrap_or(0.0);
    // The displays count from 1, and 0 is none.
    let scene = |value: f32| (value.round() as usize).checked_sub(1).filter(|&scene| scene < count);
    let value = |key: kudelma_core::ParamKey| node.params[key.index()];
    let there = (value(param!(SCENE, "scene")).round().max(0.0) as usize).min(count - 1);
    let doing = read(display!(SCENE, "doing")).round().max(0.0) as usize;
    Now {
        there,
        ends: [param!(SCENE, "from"), param!(SCENE, "to")].map(|key| bar::end(value(key))),
        place: value(param!(SCENE, "position")),
        doing: SceneDoing::ALL.get(doing).copied().unwrap_or_default(),
        coming: scene(read(display!(SCENE, "coming"))),
        travel: read(display!(SCENE, "travel")).clamp(0.0, 1.0),
    }
}

/// The name that the player gave a scene, if any.
fn own_name(list: &SceneList, scene: usize) -> Option<String> {
    list.names.get(scene).filter(|name| !name.is_empty()).cloned()
}

/// The name of a scene: the player's, or "Scene A". A letter alone, under a
/// button with the same letter, looks like a mistake.
fn scene_name(list: &SceneList, scene: usize) -> String {
    own_name(list, scene).unwrap_or_else(|| unnamed_scene(scene))
}

/// A scene's name in the name of a step, where "scene" stands before it: the
/// player's, or its letter.
fn step_name(list: &SceneList, scene: usize) -> String {
    own_name(list, scene).unwrap_or_else(|| scene_letter(scene).to_string())
}

/// Where a hand or a cable holds the bar, and between which two scenes.
fn between(list: &SceneList, now: Now) -> SceneBetween {
    SceneBetween {
        place: format!("{:.2}", now.place),
        ends: now.ends.map(|end| bar::end_name(list, end)),
    }
}

/// What the words say after the scene's name: when it comes. A time is rounded
/// up, so it never says 0.
fn when(node: &Node, now: Now) -> String {
    match now.doing {
        SceneDoing::WaitsForEnd => return bar::WAITS.to_string(),
        SceneDoing::WaitsForLine | SceneDoing::Morphs => {}
        SceneDoing::Rests | SceneDoing::Held => return String::new(),
    }
    let value = |key: kudelma_core::ParamKey| node.params[key.index()];
    if now.travel <= 0.0 {
        return match value(param!(SCENE, "start_at")).round() as i32 {
            0 => String::new(),
            1 => ": starts at the next beat".to_string(),
            _ => ": starts at the next bar".to_string(),
        };
    }
    let left = (value(param!(SCENE, "morph")) * (1.0 - now.travel)).ceil().max(1.0);
    match value(param!(SCENE, "unit")).round() as i32 {
        0 if left == 1.0 => " in 1 beat".to_string(),
        0 => format!(" in {left} beats"),
        1 if left == 1.0 => " in 1 bar".to_string(),
        1 => format!(" in {left} bars"),
        _ => format!(" in {left} s"),
    }
}

/// True for a control that a morph moves over its knob's travel. A choice, a
/// switch, and a whole number change at the end.
fn travels(spec: &ParamSpec) -> bool {
    !spec.options.integer
}

/// The value that `control` has stored for `scene`, as its parameter has it.
fn stored(control: &SceneControl, spec: &ParamSpec, scene: usize) -> Option<f32> {
    let value = spec.read_saved(control.values.get(scene)?).ok()?;
    Some(spec.clamp(value))
}

/// Marks or words for `control` at the two `ends` of the bar. One scene has one
/// mark, its own. The two words are there only while the bar is on its way: first
/// that of the end where `there` stands, and then the one that comes.
fn track(
    control: &SceneControl,
    spec: Option<&ParamSpec>,
    ends: [Option<usize>; 2],
    there: Option<usize>,
    one: bool,
) -> SceneTrack {
    let Some(spec) = spec else {
        return SceneTrack::Missing;
    };
    let [from, to] = ends;
    let value = |end| bar::value_at(control, spec, end).unwrap_or(spec.default);
    if travels(spec) {
        let mark = |scene| SceneMark {
            scene,
            at: crate::scene::control_position(WidgetKind::Knob, spec, value(scene)),
        };
        SceneTrack::Travel {
            from: (!one).then(|| mark(from)),
            to: mark(if one { Some(0) } else { to }),
        }
    } else if let Some(there) = there {
        let (from, to) = if to == Some(there) { (to, from) } else { (from, to) };
        let words = |scene| crate::param::format(spec, value(scene));
        SceneTrack::Words {
            from: words(from),
            to: words(to),
        }
    } else {
        SceneTrack::Rest
    }
}

/// The tile that shows `control`: its own, or the one of the sub-patch on this
/// level that shows it.
fn shown_on(hierarchy: &Hierarchy, control: ModuleId) -> u32 {
    crate::surface::drawn_tile(hierarchy, control.0)
}

/// All that the list of the Scene `id` shows, with `first` as its first line.
fn value(
    controller: &Controller,
    hierarchy: &Hierarchy,
    (id, node): (ModuleId, &Node),
    first: usize,
) -> SceneListValue {
    let graph = controller.graph();
    let new = SceneList::default();
    let list = graph.scenes(id).unwrap_or(&new);
    let now = now(controller, id, node, list.count());
    let one = list.count() < 2;
    let there = now.coming.filter(|_| !one).map(|_| now.there);
    let mut lines = Vec::with_capacity(list.controls.len());
    let mut live = Vec::with_capacity(list.controls.len());
    let mut changed = false;
    for control in &list.controls {
        let target = graph.node(control.target);
        let spec = target.and_then(|target| target.spec(control.param));
        lines.push(SceneLine {
            name: crate::learn::param_name(controller, hierarchy, (control.target.0, control.param)),
            control: spec.as_ref().map_or_else(String::new, |spec| spec.label.to_owned()),
            tile: Some(shown_on(hierarchy, control.target)),
            track: track(control, spec.as_ref(), now.ends, there, one),
            curve: spec
                .as_ref()
                .filter(|spec| travels(spec))
                .map(|_| curve_choice(control)),
        });
        let value = target.and_then(|target| target.params.get(control.param).copied());
        live.push(match (spec.as_ref(), value) {
            (Some(spec), Some(value)) => {
                changed |= stored(control, spec, now.there).is_some_and(|stored| stored != value);
                SceneLive {
                    at: crate::scene::control_position(WidgetKind::Knob, spec, value),
                    text: crate::param::format(spec, value),
                }
            }
            _ => SceneLive::default(),
        });
    }
    SceneListValue {
        still: Arc::new(SceneListStill {
            lines,
            names: (0..list.count()).map(|scene| scene_name(list, scene)).collect(),
            curves: curves(scene_curve(node)),
            there: now.there,
            coming: now.coming,
            adds: matches!(
                now.doing,
                SceneDoing::Rests | SceneDoing::Held | SceneDoing::WaitsForEnd
            ),
            picking: false,
            on_surface: false,
        }),
        live,
        name: scene_name(list, now.coming.unwrap_or(now.there)),
        between: (now.doing == SceneDoing::Held).then(|| between(list, now)),
        when: when(node, now),
        // During a change every control differs, which says nothing.
        changed: changed && now.coming.is_none(),
        first,
    }
}

/// What the scenes of the Scene `scene` show on a surface: the names and the
/// words. Those say when a control was turned, and the lines are left out.
fn value_on_surface(controller: &Controller, hierarchy: &Hierarchy, scene: (ModuleId, &Node)) -> SceneListValue {
    let mut value = value(controller, hierarchy, scene, 0);
    let still = Arc::make_mut(&mut value.still);
    still.on_surface = true;
    still.lines.clear();
    still.curves = SceneCurves::default();
    value.live.clear();
    value
}

/// What the list of the Scene `scene` shows at `place`, with `first` as its
/// first line.
fn value_at(
    controller: &Controller,
    hierarchy: &Hierarchy,
    (place, scene): (Place, (ModuleId, &Node)),
    first: usize,
) -> SceneListValue {
    if place.on_surface {
        value_on_surface(controller, hierarchy, scene)
    } else {
        value(controller, hierarchy, scene, first)
    }
}

/// Where a Scene list is drawn.
#[derive(Debug, Clone, Copy)]
struct Place {
    /// The tile, or the front panel.
    tile: u32,
    /// Its widget there.
    widget: usize,
    /// The widget of Position there.
    bar: Option<usize>,
    /// True on a surface, and false on the Scene's own tile.
    on_surface: bool,
}

/// Every Scene list of the patch, on the tiles and on the surfaces, and its
/// Scene.
fn every_list<'a>(
    controller: &'a Controller,
    hierarchy: &'a Hierarchy,
) -> impl Iterator<Item = (Place, (ModuleId, &'a Node))> {
    let graph = controller.graph();
    let on_surfaces = crate::surface::scenes_on_surfaces(graph, hierarchy).into_iter();
    let on_surfaces = on_surfaces.filter_map(move |(tile, widget, id)| {
        let place = Place {
            tile,
            widget,
            // The parts stand one after the other: the buttons, From, Position.
            bar: Some(widget + 2),
            on_surface: true,
        };
        Some((place, (id, graph.node(id)?)))
    });
    let on_tiles = graph.nodes().flat_map(move |(id, node)| {
        let widgets = node.descriptor.panel.widgets.iter().enumerate();
        widgets
            .filter(|(_, widget)| matches!(widget.kind, WidgetKind::Scenes))
            .map(move |(widget, _)| {
                let place = Place {
                    tile: crate::surface::drawn_tile(hierarchy, id.0),
                    widget,
                    bar: (node.descriptor.panel.widgets.iter()).position(|w| w.binds(param!(SCENE, "position").name())),
                    on_surface: false,
                };
                (place, (id, node))
            })
    });
    on_tiles.chain(on_surfaces)
}

/// Writes what every Scene list shows from its first line, for a picture with
/// no window behind it.
pub(crate) fn fill_still(values: &mut kudelma_canvas::PanelValues, controller: &Controller, hierarchy: &Hierarchy) {
    for (place, scene) in every_list(controller, hierarchy) {
        let (tile, widget) = (place.tile, place.widget);
        let scenes = Some(value_at(controller, hierarchy, (place, scene), 0));
        let old = values.get(tile, widget).cloned().unwrap_or_default();
        values.refresh(tile, widget, WidgetValue { scenes, ..old });
    }
}

impl App {
    /// Writes what every Scene list shows into the panel values. One that did
    /// not change is left, so the canvas uploads nothing new.
    pub(crate) fn fill_scene_lists(&mut self) {
        let reduced = self.motion_reduced();
        let clock = self.clock.now();
        let mut shown = Vec::new();
        let controller = &self.session.controller;
        let hierarchy = &self.session.hierarchy;
        for (place, (id, node)) in every_list(controller, hierarchy) {
            let first = self.session.scene_lists.first.get(&(place.tile, place.widget));
            let first = first.copied().unwrap_or(0);
            let mut next = value_at(controller, hierarchy, (place, (id, node)), first);
            if !place.on_surface && self.session.picking.scene() == Some(id) {
                Arc::make_mut(&mut next.still).picking = true;
            }
            let beat = beats_done(controller, node, now(controller, id, node, kudelma_core::MAX_SCENES));
            shown.push((place, id, next, beat));
        }
        for (Place { tile, widget, bar, .. }, id, mut next, beat) in shown {
            let old = self.session.values.get(tile, widget);
            if let Some(was) = old.and_then(|value| value.scenes.as_ref()) {
                if *was == next {
                    continue;
                }
                if was.still == next.still {
                    // Nothing that stands still is new, so its parts stay.
                    next.still = Arc::clone(&was.still);
                    // With motion reduced the moving part takes steps. What
                    // stands still, and so the arrival, always shows at once.
                    let due = (self.session.scene_lists.drawn.get(&(tile, widget))).is_none_or(|(drawn, at)| {
                        *at != beat && clock.saturating_duration_since(*drawn) >= crate::motion::STEP
                    });
                    if reduced && next.still.coming.is_some() && was.first == next.first && !due {
                        continue;
                    }
                }
            }
            self.session.scene_lists.drawn.insert((tile, widget), (clock, beat));
            let scenes = Some(next);
            let value = WidgetValue {
                scenes,
                ..old.cloned().unwrap_or_default()
            };
            self.session.values.refresh(tile, widget, value);
            // The bar takes its steps with the dots.
            if reduced
                && let Some(bar) = bar
                && let Some(old) = self.session.values.get(tile, bar)
                && let Some(value) = bar::step_to_now(&self.session.controller, id, old)
            {
                self.session.values.refresh(tile, bar, value);
            }
        }
    }

    /// The Scene behind the list `widget` of `tile`, and what it stores.
    fn stored_scenes(&self, tile: u32) -> Option<(ModuleId, SceneList)> {
        let id = ModuleId(crate::surface::part_tile(&self.session.hierarchy, tile));
        let graph = self.session.controller.graph();
        graph.node(id)?.descriptor.role.scene_param()?;
        Some((id, graph.scenes(id).cloned().unwrap_or_default()))
    }

    /// What a gesture on the list `widget` of `tile` asks for.
    pub(crate) fn scene_action(&mut self, tile: u32, widget: usize, action: SceneAction) {
        // On a surface a press on a button is all there is, and the Scene is
        // the one behind it.
        let graph = self.session.controller.graph();
        let on_tile = graph.node(ModuleId(crate::surface::part_tile(&self.session.hierarchy, tile)));
        let tile = match crate::surface::scene_behind(graph, &self.session.hierarchy, tile, widget) {
            _ if on_tile.is_some() => tile,
            Some(scene) if matches!(action, SceneAction::Press(ScenePart::Letter(_))) => scene.0,
            _ => return,
        };
        match action {
            SceneAction::Scroll(first) => {
                self.session.scene_lists.first.insert((tile, widget), first);
                self.fill_scene_lists();
            }
            SceneAction::Curve { line, choice } => self.set_line_curve(tile, line, choice),
            SceneAction::Rename { scene, name } => self.rename_scene(tile, scene, name),
            // In learn mode and in Pick mode nothing on screen changes a value
            // (midi-learn.md; scene.md, Picking on the canvas).
            SceneAction::Press(ScenePart::Letter(_)) if self.touch_is_safe() => {}
            SceneAction::Press(ScenePart::Letter(scene)) => self.press_scene(tile, scene),
            SceneAction::Press(ScenePart::Add) => self.add_scene(tile),
            SceneAction::Press(ScenePart::Pick) => self.press_pick(tile),
            SceneAction::Press(ScenePart::Store) => self.store_scene(tile),
            SceneAction::Press(ScenePart::Line(line)) => {
                let target = self
                    .stored_scenes(tile)
                    .and_then(|(_, list)| Some(list.controls.get(line)?.target));
                if let Some(target) = target {
                    self.centre_tile(shown_on(&self.session.hierarchy, target));
                }
            }
            // The canvas opens the list of a curve itself.
            SceneAction::Press(ScenePart::Curve(_)) => {}
        }
    }

    /// Gives the control of a line the curve `choice` of [`curves`], as one
    /// step. The same choice again is none.
    fn set_line_curve(&mut self, tile: u32, line: usize, choice: usize) {
        let Some((_, list)) = self.stored_scenes(tile) else {
            return;
        };
        let Some(control) = list.controls.get(line) else {
            return;
        };
        if choice > SceneCurve::ALL.len() || curve_choice(control) == choice {
            return;
        }
        let curve = choice.checked_sub(1).map(|curve| SceneCurve::ALL[curve]);
        let at = (control.target.0, control.param);
        let name = crate::learn::param_name(&self.session.controller, &self.session.hierarchy, at);
        self.edit_scenes(tile, format!("set the curve of {name}"), None, |_, list| {
            list.controls[line].curve = curve;
        });
    }

    /// A press on a letter: asks the engine for the scene, and records the
    /// values it will reach as one step, "change scene to Loud chorus". The
    /// step has the values from the file and not from the engine, because the
    /// change is still to come.
    pub(crate) fn press_scene(&mut self, tile: u32, scene: usize) {
        let Some((id, list)) = self.stored_scenes(tile).filter(|(_, list)| scene < list.count()) else {
            return;
        };
        self.close_slider_gesture();
        // The values that a trigger or MIDI set are not part of the step.
        self.sync_midi_values();
        self.begin_edit();
        if let Err(error) = self.session.controller.ask_scene(id, scene) {
            self.alerts.warn(error.to_string());
            self.record();
            return;
        }
        let name = scene_name(&list, scene);
        self.record_scene_press(id, scene, format!("change scene to {}", step_name(&list, scene)));
        self.fill_scene_lists();
        self.say_scene(tile, scene, &name);
    }

    /// Says once that a scene comes, and when. The arrival is silent, so that
    /// speech does not cover the music.
    fn say_scene(&mut self, tile: u32, scene: usize, name: &str) {
        let Some((id, _)) = self.stored_scenes(tile) else {
            return;
        };
        let Some(node) = self.session.controller.graph().node(id) else {
            return;
        };
        // With a cable no time passes: the scene is at the far end now, or it
        // waits for the cable to bring the bar to an end.
        if let Some(goes) = bar::cabled_press(self.session.controller.graph(), id, scene) {
            if let Some(words) = goes {
                self.alerts.announce(format!("{name}{words}"));
            }
            return;
        }
        let start = Now {
            there: 0,
            ends: [None; 2],
            place: 0.0,
            doing: SceneDoing::Morphs,
            coming: Some(0),
            travel: f32::MIN_POSITIVE,
        };
        let controller = &self.session.controller;
        let value = |key: kudelma_core::ParamKey| node.params[key.index()];
        // Beats and bars do not pass while the transport stands, and no line
        // comes to wait for.
        let runs = crate::transport_running(controller).unwrap_or(controller.transport().running);
        let cut = (!runs && value(param!(SCENE, "unit")).round() < 2.0) || value(param!(SCENE, "morph")) <= 0.0;
        let line = match value(param!(SCENE, "start_at")).round() as i32 {
            _ if !runs => None,
            0 => None,
            1 => Some("the next beat"),
            _ => Some("the next bar"),
        };
        let when = match (cut, line) {
            (true, None) => String::new(),
            (true, Some(line)) => format!(": starts at {line}"),
            (false, None) => when(node, start),
            (false, Some(line)) => format!("{}, from {line}", when(node, start)),
        };
        self.alerts.announce(format!("{name}{when}"));
    }

    /// Changes what the Scene of `tile` stores, as one undo step called `name`,
    /// and gives the Scene's own parameters the values in `own`, in the order
    /// of [`kudelma_core::SceneParams::all`], with no change of any control.
    pub(crate) fn edit_scenes(
        &mut self,
        tile: u32,
        name: String,
        own: Option<[f32; 4]>,
        change: impl FnOnce(&Controller, &mut SceneList),
    ) -> bool {
        self.close_slider_gesture();
        // The latest values, so that Store has what is heard.
        self.sync_midi_values();
        let Some((id, mut list)) = self.stored_scenes(tile) else {
            return false;
        };
        let before = list.clone();
        change(&self.session.controller, &mut list);
        let mut done = false;
        self.edit(|app| {
            app.session.step_name = Some(name);
            let mut set = app.session.controller.set_scenes(id, list);
            let params = SCENE.role.scene_params().map(kudelma_core::SceneParams::all);
            if let (Ok(()), Some(own), Some(params)) = (&set, own, params) {
                for param in params {
                    app.session.edits.touch(id.0, param);
                }
                // All of them or none, so the list and the bar stay a pair.
                let changes: Vec<(usize, f32)> = params.into_iter().zip(own).collect();
                set = app.session.controller.set_params(id, &changes);
                // The engine never heard of the new list, so the patch must
                // not keep it.
                if set.is_err()
                    && let Err(error) = app.session.controller.set_scenes(id, before)
                {
                    app.alerts.warn(error.to_string());
                }
            }
            match set {
                Ok(()) => {
                    app.commit();
                    done = true;
                }
                Err(error) => app.alerts.warn(error.to_string()),
            }
        });
        self.refresh_values();
        done
    }

    /// Store: the present values go into the scene that is there.
    fn store_scene(&mut self, tile: u32) {
        let Some((there, list)) = self.scene_at_rest(tile) else {
            return;
        };
        let name = scene_name(&list, there);
        let stored = self.edit_scenes(
            tile,
            format!("store scene {}", step_name(&list, there)),
            None,
            |controller, list| {
                for control in &mut list.controls {
                    if let (Some(now), Some(value)) = (saved_now(controller, control), control.values.get_mut(there)) {
                        *value = now;
                    }
                }
            },
        );
        if stored {
            self.alerts.announce(format!("Stored {name}"));
        }
    }

    /// "+": a scene more at the end, with the present values, and it is there.
    fn add_scene(&mut self, tile: u32) {
        let Some((id, list)) = self.stored_scenes(tile) else {
            return;
        };
        if self
            .scene_now(id)
            .is_none_or(|now| matches!(now.doing, SceneDoing::WaitsForLine | SceneDoing::Morphs))
        {
            return;
        }
        self.close_slider_gesture();
        self.sync_midi_values();
        let scene = list.count();
        if scene >= kudelma_core::MAX_SCENES {
            return;
        }
        let letter = scene_letter(scene);
        let own = bar::added(self.session.controller.graph(), id);
        let added = self.edit_scenes(tile, format!("add scene {letter}"), own, |controller, list| {
            list.names.push(String::new());
            for control in &mut list.controls {
                let now = saved_now(controller, control).or_else(|| control.values.last().cloned());
                control.values.extend(now);
            }
        });
        if added {
            self.alerts.announce(format!("Added scene {letter}"));
        }
    }

    /// Gives a scene a name, or its letter for an empty one.
    fn rename_scene(&mut self, tile: u32, scene: usize, name: String) {
        let Some((_, list)) = self.stored_scenes(tile).filter(|(_, list)| scene < list.count()) else {
            return;
        };
        // "Scene A" and the letter itself are no name, so a later scene that
        // moves up to it does not keep the old one.
        let name = if name == unnamed_scene(scene) || name == scene_letter(scene).to_string() {
            String::new()
        } else {
            name
        };
        if list.names[scene] == name {
            return;
        }
        let step = format!("rename scene {}", scene_letter(scene));
        self.edit_scenes(tile, step, None, |_, list| list.names[scene] = name);
    }

    /// The items of the menu of a letter. `None` for a cell that is no letter
    /// of a Scene list.
    pub(crate) fn scene_menu_items(&self, tile: u32, widget: usize, cell: (usize, usize)) -> Option<Vec<MenuItem>> {
        let shown = self.session.values.get(tile, widget)?.scenes.as_ref()?;
        let Some(ScenePart::Letter(scene)) = shown.part(cell) else {
            return Some(Vec::new());
        };
        let item = |key: &'static str, label: &str, off: Option<&str>, message: crate::Message| MenuItem {
            id: crate::menus::tile_id(tile).with(key),
            label: label.to_string(),
            description: off.map(str::to_string),
            key: None,
            checked: None,
            parted: false,
            message: off.is_none().then_some(message),
        };
        let pick = |item| crate::Message::SceneMenu { tile, scene, item };
        let rename = crate::Message::GridSetValue {
            tile,
            widget,
            lane: cell.0,
            step: cell.1,
        };
        let kept = if shown.still.names.len() < 2 {
            Some(ONLY_SCENE)
        } else {
            shown.still.coming.map(|_| WAIT)
        };
        let empty = self.session.scene_lists.copied.is_empty().then_some(NO_COPY);
        Some(vec![
            item("rename_scene", "Rename scene\u{2026}", None, rename),
            item("copy_scene", "Copy scene", None, pick(MenuPick::Copy)),
            item("paste_scene", "Paste scene", empty, pick(MenuPick::Paste)),
            item("remove_scene", "Remove scene", kept, pick(MenuPick::Remove)),
        ])
    }

    /// Does an item of the menu of a letter.
    pub(crate) fn scene_menu(&mut self, tile: u32, scene: usize, item: MenuPick) {
        self.overlays.close_tile_menu();
        let Some((_, list)) = self.stored_scenes(tile).filter(|(_, list)| scene < list.count()) else {
            return;
        };
        let name = scene_name(&list, scene);
        match item {
            MenuPick::Copy => {
                self.session.scene_lists.copied = list
                    .controls
                    .iter()
                    .filter_map(|control| Some(((control.target, control.param), control.values.get(scene)?.clone())))
                    .collect();
                self.alerts.announce(format!("Copied {name}"));
            }
            MenuPick::Paste => {
                let copied = self.session.scene_lists.copied.clone();
                let pasted = self.edit_scenes(
                    tile,
                    format!("paste scene {}", step_name(&list, scene)),
                    None,
                    |_, list| {
                        for (at, value) in copied {
                            let control =
                                (list.controls.iter_mut()).find(|control| (control.target, control.param) == at);
                            if let Some(stored) = control.and_then(|control| control.values.get_mut(scene)) {
                                *stored = value;
                            }
                        }
                    },
                );
                if pasted {
                    self.alerts.announce(format!("Pasted into {name}"));
                }
            }
            MenuPick::Remove => self.remove_scene(tile, scene, &name),
        }
    }

    /// Takes a scene away. The later ones move up a letter, and no control
    /// moves. If it was the one that is there, the one before it is there now.
    fn remove_scene(&mut self, tile: u32, scene: usize, name: &str) {
        let Some((_, list)) = self.scene_at_rest(tile).filter(|(_, list)| list.count() > 1) else {
            return;
        };
        debug_assert!(scene < list.count(), "the caller checked it");
        let own =
            (self.stored_scenes(tile)).and_then(|(id, _)| bar::removed(self.session.controller.graph(), id, scene));
        let removed = self.edit_scenes(
            tile,
            format!("remove scene {}", step_name(&list, scene)),
            own,
            |_, list| {
                list.names.remove(scene);
                for control in &mut list.controls {
                    control.values.remove(scene);
                }
            },
        );
        if removed {
            self.alerts.announce(format!("Removed {name}"));
        }
    }

    /// The scene that is there and the list, or `None` while a scene comes:
    /// the values are then half way.
    ///
    /// It asks whether one comes before it copies what the engine set. So when
    /// none comes, the patch already has the letter that arrived.
    fn scene_at_rest(&mut self, tile: u32) -> Option<(usize, SceneList)> {
        let (id, list) = self.stored_scenes(tile)?;
        if self.scene_now(id)?.coming.is_some() {
            return None;
        }
        self.close_slider_gesture();
        self.sync_midi_values();
        let there = self.scene_now(id)?.there;
        Some((there, list))
    }

    /// What the Scene `id` does now.
    fn scene_now(&self, id: ModuleId) -> Option<Now> {
        let graph = self.session.controller.graph();
        let count = graph.scenes(id).map_or(1, SceneList::count);
        Some(now(&self.session.controller, id, graph.node(id)?, count))
    }
}

/// The value that a control has now, as a scene stores it: a choice by its
/// name. `None` for one whose module is missing.
pub(crate) fn saved_now(controller: &Controller, control: &SceneControl) -> Option<SavedValue> {
    let node = controller.graph().node(control.target)?;
    Some(node.spec(control.param)?.saved(*node.params.get(control.param)?))
}

#[cfg(test)]
mod surface_tests;
#[cfg(test)]
pub(crate) mod tests;
