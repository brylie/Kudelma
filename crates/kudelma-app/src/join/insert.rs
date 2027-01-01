//! Inserting a module on a cable (`docs/design/insert-on-cable.md`): which
//! cables a module could go into, rewiring as one edit, and the words for
//! it. The canvas finds the cable and shows what would happen
//! (`kudelma-canvas`, `input/join/insert.rs`).

use super::*;
use kudelma_canvas::INSERT_ZOOM;
use kudelma_core::{Carried, ModuleDescriptor, SignalType, Through, through_ports};
use kudelma_ui_core::{Point, Vector};

/// What the status line says when the tile fits on no cable.
const NO_CABLE: &str = "No cable to insert on";
/// What it says where the names of the ports cannot be read.
const ZOOM_IN: &str = "Zoom in to insert on a cable";
/// What it says when the cable went while the browser was open.
const GONE: &str = "Cannot insert: the cable is gone";

/// An item that puts a module into a cable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum InsertItem {
    /// "Insert on cable…" of this tile's menu: what Shift+J does, for it.
    Tile(u32),
    /// "Insert module…" in the list of this connected input: opens the
    /// browser for the cable into it.
    Module(PortRef),
}

/// The core's kind of signal for the one that a port shows.
fn signal_of(role: SignalRole) -> SignalType {
    match role {
        SignalRole::Audio => SignalType::Audio,
        SignalRole::Modulation => SignalType::Modulation,
        SignalRole::Pitch => SignalType::Pitch,
        SignalRole::Gate => SignalType::Gate,
        SignalRole::Phase => SignalType::Phase,
    }
}

/// The cables that run between the same two tiles, and the one asked about.
struct Bundle {
    /// The ends of each.
    ends: Vec<(PortRef, PortRef)>,
    /// What each carries.
    carried: Vec<Carried>,
    /// The place of the one asked about.
    at: usize,
}

impl Bundle {
    /// The cables into module `id` and on from it, one pair for each side.
    fn pairs(&self, id: u32, ways: &[Through]) -> Vec<JoinPair> {
        let (source, target) = self.ends[self.at];
        let side = |from, to, cables| JoinPair { from, to, cables };
        let into = ways.iter().map(|way| (self.ends[way.cable].0.index, way.input));
        let on = ways.iter().map(|way| (way.output, self.ends[way.cable].1.index));
        vec![
            side(source.module, id, into.collect()),
            side(id, target.module, on.collect()),
        ]
    }
}

/// Every cable of `pairs`, as its two ends.
fn cables_of(pairs: &[JoinPair]) -> Vec<(PortRef, PortRef)> {
    let ends = |pair: &JoinPair, (output, input): (usize, usize)| {
        let port = |module, output, index| PortRef { module, output, index };
        (port(pair.from, true, output), port(pair.to, false, input))
    };
    pairs
        .iter()
        .flat_map(|pair| pair.cables.iter().map(move |cable| ends(pair, *cable)))
        .collect()
}

/// The ports of a module that is not in the patch yet, all free.
fn free_ports(marks: Vec<JoinMark>) -> Vec<JoinPort> {
    let port = |(index, mark)| JoinPort {
        index,
        mark,
        taken: false,
    };
    marks.into_iter().enumerate().map(port).collect()
}

impl App {
    /// The cable into `input` on the level shown, with those beside it that
    /// run between the same two tiles. `None` with no cable there.
    fn bundle(&self, input: PortRef) -> Option<Bundle> {
        let scene = &self.session.scene;
        let hit = (scene.cables().iter()).find(|cable| cable.to == (input.module, input.index))?;
        let (source, target) = (hit.from.0, hit.to.0);
        let (outputs, inputs) = (self.join_ports(source, true), self.join_ports(target, false));
        let mut bundle = Bundle {
            ends: Vec::new(),
            carried: Vec::new(),
            at: 0,
        };
        for cable in scene.cables() {
            if (cable.from.0, cable.to.0) != (source, target) {
                continue;
            }
            if cable.to == hit.to {
                bundle.at = bundle.ends.len();
            }
            let mark = |ports: &[JoinPort], index: usize| ports.get(index).map_or(JoinMark::None, |port| port.mark);
            bundle.carried.push(Carried::new(
                mark(&outputs, cable.from.1),
                mark(&inputs, cable.to.1),
                signal_of(cable.signal),
            ));
            let port = |(module, index), output| PortRef { module, output, index };
            bundle.ends.push((port(cable.from, true), port(cable.to, false)));
        }
        Some(bundle)
    }

    /// The cables that tile `id` would have if it went into the cable into
    /// `input`: one pair into the tile, and one on from it. Empty when it
    /// does not fit. The one place that decides it: the preview shows
    /// these, and letting go makes them.
    pub(crate) fn insert_check(&self, id: u32, input: PortRef) -> Vec<JoinPair> {
        let session = &self.session;
        if session.hierarchy.level_refusal(&session.level).is_some() {
            return Vec::new();
        }
        let Some(bundle) = self.bundle(input) else {
            return Vec::new();
        };
        let (source, target) = bundle.ends[bundle.at];
        if [source.module, target.module].contains(&id) {
            return Vec::new();
        }
        let (inputs, outputs) = (self.join_ports(id, false), self.join_ports(id, true));
        let ways = through_ports(&bundle.carried, bundle.at, &inputs, &outputs);
        if ways.is_empty() {
            return Vec::new();
        }
        let pairs = bundle.pairs(id, &ways);
        // Each side by itself: both together come round wherever the cable
        // is in a feedback loop already, and a filter goes there often.
        let fits = |pair| self.join_together(std::slice::from_ref(pair));
        if pairs.iter().all(fits) { pairs } else { Vec::new() }
    }

    /// True for an output of the level shown that feeds something: a cable,
    /// or a control that it is assigned to.
    pub(super) fn output_is_taken(&self, output: PortRef) -> bool {
        let session = &self.session;
        let from = (output.module, output.index);
        let graph = session.controller.graph();
        session.scene.cables().iter().any(|cable| cable.from == from)
            || graph.assignments().next().is_some()
                && self
                    .level_end(output)
                    .and_then(|end| session.hierarchy.source_behind(graph, &session.level, &end))
                    .is_some_and(|(id, name)| {
                        graph.assignments().any(|(_, assigned)| {
                            let source = assigned.source;
                            let port = graph.node(id).and_then(|node| node.descriptor.outputs.get(source.port));
                            source.module == id && port.is_some_and(|port| port.name == name)
                        })
                    })
    }

    /// The modules that could go into the cable into `input`, of those the
    /// browser lists.
    pub(crate) fn modules_for_cable(&self, input: PortRef) -> Vec<&'static ModuleDescriptor> {
        let session = &self.session;
        let bundle = self.bundle(input);
        let Some(bundle) = bundle.filter(|_| session.hierarchy.level_refusal(&session.level).is_none()) else {
            return Vec::new();
        };
        let fits = |module: &ModuleDescriptor| !self.ways_through(module, &bundle).is_empty();
        (self.modules.iter().copied())
            .filter(|module| fits(module) && self.refuses(module).is_none())
            .collect()
    }

    /// How the cables of `bundle` go through a new `module`.
    fn ways_through(&self, module: &ModuleDescriptor, bundle: &Bundle) -> Vec<Through> {
        let registry = self.session.controller.registry();
        let inputs = free_ports(registry.input_marks(module));
        let outputs = free_ports(registry.output_marks(module));
        through_ports(&bundle.carried, bundle.at, &inputs, &outputs)
    }

    /// The name of the browser that opens for the cable into `input`:
    /// "Insert between Oscillator Out and Amplifier In".
    pub(crate) fn insert_name(&self, input: PortRef) -> Option<String> {
        let bundle = self.bundle(input)?;
        let (source, target) = bundle.ends[bundle.at];
        let structure = &self.session.patch_map.structure;
        Some(format!(
            "Insert between {} and {}",
            structure.named_port(source),
            structure.named_port(target)
        ))
    }

    /// "Insert module…" for the cable into `input`: asks the canvas, which
    /// knows where the cable is, to open the browser for it. `world` is the
    /// point that was clicked, or `None` from the keys.
    pub(crate) fn open_insert_browser(&mut self, input: PortRef, world: Option<Point>) {
        self.join.browser = (self.join.browser.0 + 1, Some((input, world)));
        self.effect(kudelma_ui::Effects::redraw());
    }

    /// Shift+J and the tile menu's "Insert on cable…": asks the canvas for
    /// the cables the selected tile could go into. Returns false, so the key
    /// goes on, with no tile selected.
    pub(crate) fn open_insert(&mut self) -> bool {
        if self.session.selection.is_empty() {
            return false;
        }
        let camera = self.session.cameras.get(&self.session.level);
        if let Some(why) = self.session.hierarchy.level_refusal(&self.session.level) {
            self.alerts.warn(why);
        } else if camera.is_some_and(|camera| camera.zoom < INSERT_ZOOM) {
            self.alerts.announce(ZOOM_IN);
        } else if self.session.selection.len() > 1 {
            self.alerts.announce(NO_CABLE);
        } else {
            self.join.insert_request += 1;
            self.effect(kudelma_ui::Effects::redraw());
        }
        true
    }

    /// Does what an item that puts a module into a cable says.
    pub(crate) fn insert_on_cable(&mut self, item: InsertItem) {
        match item {
            InsertItem::Tile(id) => self.open_insert_on(id),
            InsertItem::Module(input) => self.insert_from_list(input),
        }
    }

    /// "Insert on cable…" of tile `id`'s menu: Shift+J for this tile, which
    /// it selects.
    fn open_insert_on(&mut self, id: u32) {
        if self.session.selection != BTreeSet::from([id]) {
            self.canvas_event(CanvasEvent::Select(vec![id]));
        }
        self.open_insert();
    }

    /// Says that no cable fits.
    pub(super) fn say_no_cable(&mut self) {
        self.alerts.announce(NO_CABLE);
    }

    /// The two ends of the cable that `pairs` go into, and the module's
    /// name between them. The first cable stands for all.
    fn insert_ends(&self, pairs: &[JoinPair]) -> Option<(String, String, String)> {
        let [into, on] = pairs else { return None };
        let structure = &self.session.patch_map.structure;
        let port = |module, output, index| structure.named_port(PortRef { module, output, index });
        Some((
            port(into.from, true, into.cables.first()?.0),
            port(on.to, false, on.cables.first()?.1),
            structure.name(into.to).to_string(),
        ))
    }

    /// What the choice `offer` would do: "Oscillator Out to Amplifier In, 1
    /// of 3: through In and Low-pass". The parts of a note are named once.
    pub(super) fn insert_choice_words(&self, offer: &JoinOffer, place: &str) -> Option<String> {
        let [into, on] = offer.pairs.as_slice() else {
            return None;
        };
        let (source, target, _) = self.insert_ends(&offer.pairs)?;
        let structure = &self.session.patch_map.structure;
        let output = |index| {
            structure.port_label(PortRef {
                module: on.from,
                output: true,
                index,
            })
        };
        let inputs = self.join_parts(into);
        let outputs: Vec<&str> = on.cables.iter().map(|cable| output(cable.0)).collect();
        let outputs = outputs.join(", ");
        let through = if inputs == outputs {
            inputs
        } else {
            format!("{inputs} and {outputs}")
        };
        Some(format!("{source} to {target}, {place}: through {through}"))
    }

    /// The name of the Insert button: "Insert Multimode Filter between
    /// Oscillator Out and Amplifier In".
    pub(super) fn insert_button_name(&self, offer: &JoinOffer) -> Option<String> {
        let (source, target, module) = self.insert_ends(&offer.pairs)?;
        Some(format!("Insert {module} between {source} and {target}"))
    }

    /// Puts a tile into the cable into `input`, as `offer` shows it. A cable
    /// that has changed since stays as it is.
    pub(super) fn make_insert(&mut self, offer: &JoinOffer, input: PortRef) {
        let tile = offer.pairs.first().map(|pair| pair.to);
        if tile.is_none_or(|tile| self.insert_check(tile, input) != offer.pairs) {
            return;
        }
        let ends = self.insert_ends(&offer.pairs);
        if !self.rewire(&cables_of(&offer.pairs)) {
            return;
        }
        if let Some((_, _, module)) = &ends {
            self.session.step_name = Some(format!("insert {module}"));
        }
        if self.commit() {
            self.say_inserted(&offer.pairs, ends);
        }
    }

    /// Lets the module use its new inputs, as a cable plugged in by hand
    /// does, and says what was done.
    fn say_inserted(&mut self, pairs: &[JoinPair], ends: Option<(String, String, String)>) {
        let Some((source, target, module)) = ends else { return };
        let mut words = format!("Inserted {module} between {source} and {target}");
        for (_, input) in cables_of(&pairs[..1]) {
            if let Some(more) = self.plugged_by_hand(input.module, input.index) {
                words = format!("{words}. {more}");
            }
        }
        self.alerts.announce(words);
    }

    /// Adds a new `module` in the cable into `input`, at the free place
    /// nearest to `world`, as one undo step.
    pub(crate) fn insert_new(&mut self, module: &'static ModuleDescriptor, input: PortRef, world: Point) {
        self.close_slider_gesture();
        let fits = self.bundle(input).map(|bundle| {
            let ways = self.ways_through(module, &bundle);
            (bundle, ways)
        });
        let Some((bundle, ways)) = fits.filter(|(_, ways)| !ways.is_empty()) else {
            self.alerts.warn(GONE.to_string());
            return;
        };
        if let Some(why) = self.refuses(module).or_else(|| self.module_past(module)) {
            self.alerts.warn(format!("Cannot add {}: {why}", module.name));
            return;
        }
        self.session.step_name = Some(format!("insert {}", module.name));
        self.edit(|app| {
            let id = match app.session.new_module(module) {
                Ok(id) => id,
                Err(why) => {
                    app.alerts.warn(format!("Could not add {}: {why}", module.name));
                    return;
                }
            };
            crate::seeds::fresh_seeds(&mut app.session.controller, &[id]);
            crate::chord_lists::first_chord(&mut app.session.controller, id);
            let pairs = bundle.pairs(id.0, &ways);
            if !app.rewire(&cables_of(&pairs)) {
                // Take it back, so the edit makes no step.
                let _ = app.session.controller.remove_module(id);
                app.commit();
                return;
            }
            let corner = kudelma_canvas::snap(world);
            app.session.positions.insert(id.0, (corner.x, corner.y));
            app.session.selection = BTreeSet::from([id.0]);
            let sent = app.commit();
            // The middle of the tile goes on the cable: its size is known
            // now.
            if let Some(tile) = app.session.scene.module(id.0).map(|tile| tile.bounds()) {
                let middle = tile.center();
                let to = kudelma_canvas::snap(corner + (world - middle));
                let by: Vector = to - corner;
                app.shift_positions(&[id.0], by);
                app.session.scene.move_modules(&[id.0], by);
            }
            app.move_to_free_place(&[id.0], None);
            if sent {
                let ends = app.insert_ends(&pairs);
                app.say_inserted(&pairs, ends);
            }
        });
        self.session.step_name = None;
    }

    /// Makes the cables `cables`, each in place of the one into its input,
    /// and sends nothing yet: the caller's one commit takes the patch from
    /// the old path to the whole new one. All or none: a refusal puts the
    /// old cables back, and is in the status line.
    fn rewire(&mut self, cables: &[(PortRef, PortRef)]) -> bool {
        let graph = self.session.controller.graph();
        let in_graph = |port: PortRef| graph.node(ModuleId(port.module)).is_some();
        let (direct, records): (Vec<_>, Vec<_>) =
            (cables.iter().copied()).partition(|(from, to)| in_graph(*from) && in_graph(*to));
        let direct: Vec<(OutputRef, InputRef, PortRef)> = direct
            .into_iter()
            .map(|(from, to)| {
                let output = OutputRef {
                    module: ModuleId(from.module),
                    port: from.index,
                };
                let input = InputRef {
                    module: ModuleId(to.module),
                    port: to.index,
                };
                (output, input, to)
            })
            .collect();
        let before: Vec<(InputRef, Option<OutputRef>)> = (direct.iter())
            .map(|(_, input, _)| (*input, graph.source_of(*input)))
            .collect();
        // A cable from a port of the sub-patch is a record of the level,
        // which goes when a direct cable takes its input.
        let replaced: Vec<_> = (direct.iter())
            .filter(|(_, _, to)| self.link_into_shown(*to))
            .filter_map(|&(output, input, to)| Some((self.level_end(to)?, output, input)))
            .collect();
        let linked: Option<Vec<_>> = (records.iter())
            .map(|(from, to)| self.level_end(*from).zip(self.level_end(*to)))
            .collect();
        let Some(linked) = linked else {
            self.alerts.warn("Cannot connect: the port is gone".to_string());
            return false;
        };
        for (output, input, _) in &direct {
            if let Err(why) = self.session.controller.connect(*output, *input) {
                self.put_back(&before);
                self.alerts.warn(why.to_string());
                return false;
            }
        }
        if replaced.is_empty() && linked.is_empty() {
            return true;
        }
        let level = self.session.level.clone();
        let done = self.change_hierarchy("connect", |h, graph| {
            for (end, output, input) in replaced {
                h.disconnect(&level, &end);
                h.keep_direct_cable(graph, output, input);
            }
            for (from, to) in linked {
                h.connect(&level, from, to);
            }
            Ok(())
        });
        if !done {
            self.put_back(&before);
        }
        done
    }

    /// Gives each input the cable it had.
    fn put_back(&mut self, before: &[(InputRef, Option<OutputRef>)]) {
        for (input, source) in before {
            let _ = match source {
                Some(source) => self.session.controller.connect(*source, *input).map(|_| ()),
                None => self.session.controller.disconnect(*input).map(|_| ()),
            };
        }
    }
}

#[cfg(test)]
mod tests;
