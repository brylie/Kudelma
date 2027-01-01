//! Joining two modules with one click (`docs/design/join.md`): which
//! cables two tiles could have, making them as one edit, and the words for
//! the status line and a screen reader. The canvas finds the two tiles and
//! shows the suggestion (`kudelma-canvas`, `input/join.rs`).

use crate::App;
use crate::canvas::canvas_id;
use crate::scene::signal_role;
use kudelma_canvas::{CanvasEvent, JOIN_ZOOM, JoinEvent, JoinOffer, JoinPair, PortRef};
use kudelma_core::roles::VOICE;
use kudelma_core::{InputRef, JoinMark, JoinPort, ModuleId, OutputRef, RolePort, join_cables};
use kudelma_patch::Tile;
use kudelma_style::SignalRole;
use kudelma_ui_core::UiId;
use std::collections::BTreeSet;

mod insert;
pub(crate) use insert::InsertItem;

/// What the status line says when nothing fits.
const NOTHING: &str = "Nothing to join";
/// What it says where the names of the ports cannot be read.
const ZOOM_IN: &str = "Zoom in to join modules";

/// The suggestion as the app knows it.
#[derive(Debug, Default)]
pub(crate) struct Join {
    /// Goes up each time the player asks for one by J or the tile's menu.
    pub(crate) request: u64,
    /// Goes up each time the player asks by Shift+J or the tile's menu for
    /// a cable to insert the tile on.
    pub(crate) insert_request: u64,
    /// Goes up each time the browser is asked for with a cable, with the
    /// cable's input and the point clicked on it.
    pub(crate) browser: (u64, Option<(PortRef, Option<kudelma_ui_core::Point>)>),
    /// The one that shows, for the button's node.
    pub(crate) shown: Option<JoinOffer>,
    /// Goes up with each change of `shown`.
    pub(crate) version: u64,
}

/// The UI ID of the Join button on the canvas.
pub(crate) fn join_id() -> UiId {
    canvas_id().with("join")
}

/// Gives the Voice role's names their marks on one side of a sub-patch,
/// whose `jacks` have these names and signals: only where the side has both
/// a pitch and a gate, and only on jacks with no mark of their own. An
/// effect with a pitch alone follows a note, and does not play it.
fn mark_by_voice_names(jacks: &[(String, SignalRole)], marks: &mut [JoinMark]) {
    let [pitch, gate, velocity] = VOICE.inputs else { return };
    // A jack in front of a module that takes any number shows as
    // modulation, so that says nothing about what the jack is for.
    let place = |port: &RolePort| {
        jacks.iter().position(|(name, signal)| {
            name == port.name && (*signal == SignalRole::Modulation || *signal == signal_role(port.signal))
        })
    };
    let (Some(pitch), Some(gate)) = (place(pitch), place(gate)) else {
        return;
    };
    let parts = [
        (Some(pitch), JoinMark::NotePitch),
        (Some(gate), JoinMark::NoteGate),
        (place(velocity), JoinMark::NoteVelocity),
    ];
    for (jack, part) in parts {
        if let Some(mark) = jack.map(|jack| &mut marks[jack])
            && !mark.joins()
        {
            *mark = part;
        }
    }
}

/// The modules that the cables of a pair leave and go into.
struct JoinWay {
    sources: BTreeSet<ModuleId>,
    targets: BTreeSet<ModuleId>,
    /// True when nothing stands behind one of the outputs yet: a sub-patch
    /// that passes a free input on, or one that sends nothing.
    open: bool,
}

impl App {
    /// The cables a join makes from tile `from` to tile `to`, as pairs of
    /// an output's index and an input's. The one place that decides it: the
    /// suggestion shows these, and Join makes them.
    pub(crate) fn join_check(&self, from: u32, to: u32) -> Vec<(usize, usize)> {
        let session = &self.session;
        if session.hierarchy.level_refusal(&session.level).is_some() {
            return Vec::new();
        }
        let cables: Vec<(usize, usize)> = join_cables(&self.join_ports(from, true), &self.join_ports(to, false))
            .into_iter()
            .map(|cable| (cable.output, cable.input))
            .collect();
        let pair = JoinPair { from, to, cables };
        if pair.cables.is_empty() || !self.join_together(std::slice::from_ref(&pair)) {
            return Vec::new();
        }
        pair.cables
    }

    /// True when the cables of all `pairs` can be made at once: none of them
    /// closes a loop, by what is in the patch or by the others.
    pub(crate) fn join_together(&self, pairs: &[JoinPair]) -> bool {
        let mut ways: Vec<_> = pairs.iter().map(|pair| self.join_way(pair)).collect();
        // What goes into the tile between two sides may pass straight on.
        for (at, pair) in pairs
            .iter()
            .enumerate()
            .filter(|(at, _)| ways[*at].open)
            .collect::<Vec<_>>()
        {
            for (before, other) in pairs.iter().enumerate() {
                if other.to == pair.from {
                    let more = ways[before].sources.clone();
                    ways[at].sources.extend(more);
                }
            }
        }
        !ways.iter().any(|way| self.leads_back(way, &ways))
    }

    /// The outputs or the inputs of tile `id`, as a join sees them. None
    /// for a module this version does not know.
    fn join_ports(&self, id: u32, output: bool) -> Vec<JoinPort> {
        let session = &self.session;
        let graph = session.controller.graph();
        let registry = session.controller.registry();
        let Some(tile) = session.scene.module(id).filter(|tile| !tile.unknown) else {
            return Vec::new();
        };
        let port = |index| PortRef {
            module: id,
            output,
            index,
        };
        let marks = match graph.node(ModuleId(id)) {
            Some(node) if node.unknown.is_some() => return Vec::new(),
            Some(node) if output => registry.output_marks(node.descriptor),
            Some(node) => registry.input_marks(node.descriptor),
            None => {
                let views = if output { &tile.outputs } else { &tile.inputs };
                let mut marks: Vec<JoinMark> = (0..views.len()).map(|index| self.mark_behind(port(index))).collect();
                let kind = session.hierarchy.tile(graph, ModuleId(id));
                if matches!(kind, Some(Tile::Instance(_) | Tile::Slot(_))) {
                    let jacks: Vec<(String, SignalRole)> = views
                        .iter()
                        .enumerate()
                        .map(|(index, view)| {
                            let end = self.level_end(port(index));
                            (end.map(|(_, name)| name).unwrap_or_default(), view.signal)
                        })
                        .collect();
                    mark_by_voice_names(&jacks, &mut marks);
                }
                // The only sound on its side is the main one, as on a module.
                let mut sounds = (0..views.len()).filter(|&index| views[index].signal == SignalRole::Audio);
                if let (Some(only), None) = (sounds.next(), sounds.next()) {
                    marks[only] = JoinMark::MainSound;
                }
                marks
            }
        };
        marks
            .into_iter()
            .enumerate()
            .map(|(index, mark)| JoinPort {
                index,
                mark,
                taken: if output {
                    self.output_is_taken(port(index))
                } else {
                    self.input_is_taken(port(index))
                },
            })
            .collect()
    }

    /// True for an input of the level shown that has a cable.
    fn input_is_taken(&self, input: PortRef) -> bool {
        let to = (input.module, input.index);
        self.session.scene.cables().iter().any(|cable| cable.to == to) || self.link_into_shown(input)
    }

    /// What the port behind a jack of a sub-patch, or of a port's tile, is
    /// for. An input that feeds several ports means what they agree on;
    /// ports with no mark have no say. A mark that a join does not read
    /// counts only where no port has one that it does.
    fn mark_behind(&self, port: PortRef) -> JoinMark {
        let session = &self.session;
        let graph = session.controller.graph();
        let registry = session.controller.registry();
        let Some(end) = self.level_end(port) else {
            return JoinMark::None;
        };
        let behind = if port.output {
            Vec::from_iter(session.hierarchy.source_behind(graph, &session.level, &end))
        } else {
            session.hierarchy.inputs_behind(graph, &session.level, &end)
        };
        let mut marks: Vec<JoinMark> = behind
            .iter()
            .filter_map(|(id, name)| {
                let descriptor = graph.node(*id)?.descriptor;
                let (ports, marks) = if port.output {
                    (descriptor.outputs, registry.output_marks(descriptor))
                } else {
                    (descriptor.inputs, registry.input_marks(descriptor))
                };
                let index = ports.iter().position(|spec| spec.name == name)?;
                marks.get(index).copied()
            })
            .filter(|mark| *mark != JoinMark::None)
            .collect();
        if marks.iter().any(|mark| mark.joins()) {
            marks.retain(|mark| mark.joins());
        }
        match marks.as_slice() {
            [first, rest @ ..] if rest.iter().all(|mark| mark == first) => *first,
            _ => JoinMark::None,
        }
    }

    /// The modules of the graph that the cables of `pair` leave, and those
    /// they go into, through sub-patches.
    fn join_way(&self, pair: &JoinPair) -> JoinWay {
        let session = &self.session;
        let graph = session.controller.graph();
        let end = |module, output, index| self.level_end(PortRef { module, output, index });
        let behind: Vec<_> = (pair.cables.iter())
            .filter_map(|&(output, _)| end(pair.from, true, output))
            .map(|end| session.hierarchy.source_behind(graph, &session.level, &end))
            .collect();
        let open = behind.iter().any(Option::is_none);
        let sources = behind.into_iter().flatten().map(|(id, _)| id).collect();
        let targets = (pair.cables.iter())
            .filter_map(|&(_, input)| end(pair.to, false, input))
            .flat_map(|end| session.hierarchy.inputs_behind(graph, &session.level, &end))
            .map(|(id, _)| id)
            .collect();
        JoinWay { sources, targets, open }
    }

    /// True when a signal that goes along `way` comes back to its start, by
    /// cables, by assignments, or along the other `ways`. It reads the
    /// whole graph, so a way round outside the sub-patch shown counts.
    fn leads_back(&self, way: &JoinWay, ways: &[JoinWay]) -> bool {
        let graph = self.session.controller.graph();
        let mut work: Vec<ModuleId> = way.targets.iter().copied().collect();
        let mut seen = BTreeSet::new();
        while let Some(id) = work.pop() {
            if way.sources.contains(&id) {
                return true;
            }
            if !seen.insert(id) {
                continue;
            }
            work.extend(
                graph
                    .cables()
                    .filter(|(from, _)| from.module == id)
                    .map(|(_, to)| to.module),
            );
            let assigned = graph.assignments().filter(|(_, assigned)| assigned.source.module == id);
            work.extend(assigned.map(|(_, assigned)| assigned.target));
            let new = ways.iter().filter(|way| way.sources.contains(&id));
            work.extend(new.flat_map(|way| way.targets.iter().copied()));
        }
        false
    }

    /// The names of the inputs a join fills: "Pitch, Gate, Velocity".
    fn join_parts(&self, pair: &JoinPair) -> String {
        let structure = &self.session.patch_map.structure;
        let labels: Vec<&str> = pair
            .cables
            .iter()
            .map(|&(_, index)| {
                structure.port_label(PortRef {
                    module: pair.to,
                    output: false,
                    index,
                })
            })
            .collect();
        labels.join(", ")
    }

    /// What a join does, after its verb: "Chord Sequencer to Arpeggiator:
    /// Pitch, Gate, Velocity". Two sides have "; " between them.
    fn join_words(&self, offer: &JoinOffer) -> String {
        let structure = &self.session.patch_map.structure;
        let words: Vec<String> = (offer.pairs.iter())
            .map(|pair| {
                let (from, to) = (structure.name(pair.from), structure.name(pair.to));
                format!("{from} to {to}: {}", self.join_parts(pair))
            })
            .collect();
        words.join("; ")
    }

    /// The name of the Join button while it shows.
    pub(crate) fn join_name(&self) -> Option<String> {
        let offer = self.join.shown.as_ref()?;
        if offer.on_cable.is_some() {
            return self.insert_button_name(offer);
        }
        Some(format!("Join {}", self.join_words(offer)))
    }

    /// J and the tile menu's "Join…": asks the canvas for the suggestion
    /// between the selected tile and the nearest that fits. Returns false,
    /// so the key goes on, with no tile selected.
    pub(crate) fn open_join(&mut self) -> bool {
        if self.session.selection.is_empty() {
            return false;
        }
        let camera = self.session.cameras.get(&self.session.level);
        let far = camera.is_some_and(|camera| camera.zoom < JOIN_ZOOM);
        if let Some(why) = self.session.hierarchy.level_refusal(&self.session.level) {
            self.alerts.warn(why);
        } else if far {
            // Nobody makes cables that they cannot see named.
            self.alerts.announce(ZOOM_IN);
        } else if self.session.selection.len() > 2 {
            self.alerts.announce(NOTHING);
        } else {
            self.join.request += 1;
            self.effect(kudelma_ui::Effects::redraw());
        }
        true
    }

    /// "Join…" of tile `id`'s menu: J, for the tiles selected if it is one of
    /// them, and else for this tile, which it selects.
    pub(crate) fn open_join_on(&mut self, id: u32) {
        if !self.session.selection.contains(&id) {
            self.canvas_event(CanvasEvent::Select(vec![id]));
        }
        self.open_join();
    }

    /// Carries out what the canvas says of the suggestion.
    pub(crate) fn join_event(&mut self, event: JoinEvent) {
        self.join.version += 1;
        self.join.shown = None;
        match event {
            JoinEvent::Shown(offer) => {
                if let Some(choice) = offer.choice {
                    let place = format!("{} of {}", choice.place, choice.count);
                    let words = match (choice.module, offer.pairs.as_slice()) {
                        _ if offer.on_cable.is_some() => self.insert_choice_words(&offer, &place).unwrap_or_default(),
                        (Some(module), [pair]) => {
                            let name = self.session.patch_map.structure.name(module);
                            format!("{name}, {place}: {}", self.join_parts(pair))
                        }
                        _ => format!("Both sides, {place}: {}", self.join_words(&offer)),
                    };
                    self.alerts.announce(words);
                }
                self.join.shown = Some(offer);
            }
            JoinEvent::Offered(offer) => {
                let words = format!("Press J to join {}", self.join_words(&offer));
                self.alerts.announce(words);
                self.join.shown = Some(offer);
            }
            JoinEvent::Closed => {}
            JoinEvent::Nothing => self.alerts.announce(NOTHING),
            JoinEvent::NoCable => self.say_no_cable(),
            JoinEvent::Make(offer) => match offer.on_cable {
                Some(input) => self.make_insert(&offer, input),
                None => self.make_join(&offer),
            },
        }
    }

    /// Makes the cables of `offer`, all or none, with one swap of the graph.
    fn make_join(&mut self, offer: &JoinOffer) {
        // The patch may have changed since the suggestion was drawn.
        let same = |pair: &JoinPair| self.join_check(pair.from, pair.to) == pair.cables;
        if !offer.pairs.iter().all(same) || !self.join_together(&offer.pairs) {
            self.alerts.announce(NOTHING);
            return;
        }
        let words = self.join_words(offer);
        let graph = self.session.controller.graph();
        let in_graph = |pair: &&JoinPair| {
            let ends = [pair.from, pair.to];
            ends.iter().all(|id| graph.node(ModuleId(*id)).is_some())
        };
        let (modules, others): (Vec<&JoinPair>, Vec<&JoinPair>) = offer.pairs.iter().partition(in_graph);
        let Some(made) = self.join_modules(&modules) else {
            return;
        };
        if !others.is_empty() && !self.join_through_hierarchy(&others) {
            self.unplug(made);
            return;
        }
        if self.commit() {
            for pair in &offer.pairs {
                for &(_, input) in &pair.cables {
                    self.note_patched(pair.to, input);
                }
            }
            self.alerts.announce(format!("Joined {words}"));
        }
    }

    /// Adds the cables between modules of the graph, and returns the inputs
    /// they go into. A refusal takes back those already made, and is in the
    /// status line.
    fn join_modules(&mut self, pairs: &[&JoinPair]) -> Option<Vec<InputRef>> {
        let mut made = Vec::new();
        for pair in pairs {
            for &(output, input) in &pair.cables {
                let from = OutputRef {
                    module: ModuleId(pair.from),
                    port: output,
                };
                let to = InputRef {
                    module: ModuleId(pair.to),
                    port: input,
                };
                if let Err(why) = self.session.controller.connect(from, to) {
                    self.unplug(made);
                    self.alerts.warn(why.to_string());
                    return None;
                }
                made.push(to);
            }
        }
        Some(made)
    }

    /// Takes the cables into `made` out again, after a refusal.
    fn unplug(&mut self, made: Vec<InputRef>) {
        for to in made {
            let _ = self.session.controller.disconnect(to);
        }
    }

    /// Adds the cables where one end is a sub-patch or a port: records of
    /// the level, which the graph follows once.
    fn join_through_hierarchy(&mut self, pairs: &[&JoinPair]) -> bool {
        let end = |module, output, index| self.level_end(PortRef { module, output, index });
        let ends: Option<Vec<_>> = pairs
            .iter()
            .flat_map(|pair| pair.cables.iter().map(move |cable| (pair, cable)))
            .map(|(pair, &(output, input))| end(pair.from, true, output).zip(end(pair.to, false, input)))
            .collect();
        let Some(ends) = ends else {
            self.alerts.warn("Cannot connect: the port is gone".to_string());
            return false;
        };
        let level = self.session.level.clone();
        self.change_hierarchy("connect", |h, _| {
            for (from, to) in ends {
                h.connect(&level, from, to);
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
