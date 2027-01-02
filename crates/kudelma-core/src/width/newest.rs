//! Which modules run as one on the newest note of a source (polyphony.md, rule 32).
//!
//! A source's pitch or velocity never says that a note is over. Only its gate
//! does. Where no gate reaches a chain, a copy for each voice would sound for
//! ever, so the chain runs as one and follows the newest note.

use super::{Widths, bundles};
use crate::descriptor::{Channels, ModuleDescriptor, ModuleRole};
use crate::graph::{Graph, InputRef, ModuleId, OutputRef};
use crate::names::ModuleNames;
use crate::signal::SignalType;
use std::collections::{BTreeMap, BTreeSet};

/// True for a module that gives notes their voices.
pub(super) fn is_source(descriptor: &ModuleDescriptor) -> bool {
    matches!(descriptor.role, ModuleRole::Notes(_))
}

/// Where the sound and control signals of a graph go, by module.
struct Flow {
    after: BTreeMap<ModuleId, Vec<(OutputRef, ModuleId)>>,
}

impl Flow {
    fn new(graph: &Graph) -> Self {
        let cables = graph.cables().map(|(from, to)| (from, to.module));
        let moved = graph.assignments().map(|(_, a)| (a.source, a.target));
        let mut after: BTreeMap<ModuleId, Vec<(OutputRef, ModuleId)>> = BTreeMap::new();
        for (from, to) in cables.chain(moved) {
            after.entry(from.module).or_default().push((from, to));
        }
        Self { after }
    }

    /// Every module that `first` reaches, itself included. A source is
    /// reached and not passed: it gives its own notes their own ends.
    fn reach(&self, graph: &Graph, first: impl IntoIterator<Item = ModuleId>) -> BTreeSet<ModuleId> {
        let mut reached: BTreeSet<ModuleId> = first.into_iter().collect();
        let mut next: Vec<ModuleId> = reached.iter().copied().collect();
        while let Some(module) = next.pop() {
            if graph.node(module).is_none_or(|node| is_source(node.descriptor)) {
                continue;
            }
            for &(_, to) in self.after.get(&module).into_iter().flatten() {
                if reached.insert(to) {
                    next.push(to);
                }
            }
        }
        reached
    }
}

/// The modules in `newest` that the note values of `source` feed, and every
/// module after them: what plays on the newest note of that source.
pub(crate) fn following(graph: &Graph, newest: &BTreeSet<ModuleId>, source: ModuleId) -> BTreeSet<ModuleId> {
    let flow = Flow::new(graph);
    let fed: Vec<ModuleId> = (flow.after.get(&source).into_iter().flatten())
        .filter(|(from, to)| newest.contains(to) && is_value(graph, *from))
        .map(|&(_, to)| to)
        .collect();
    flow.reach(graph, fed)
}

/// What the classifier says of one module that a source's note values reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Chain {
    /// No gate and no module that needs the voices apart: it runs as one.
    Newest,
    /// A gate comes in, directly or through other modules.
    Gated,
    /// A module after it reads every voice.
    Apart,
    /// Another input has several voices that are not a source's note values.
    Mixed,
}

/// Every module fed by a source's note values, with what becomes of it.
fn chains(graph: &Graph, widths: &Widths) -> BTreeMap<ModuleId, Chain> {
    let flow = Flow::new(graph);
    let value_of = |from: &OutputRef| is_value(graph, *from);
    let wide = |from: &OutputRef| widths.outputs.get(from).is_some_and(|width| width.voices > 1);
    // Every module a source's gate reaches: what it gives may end a note.
    let gates: Vec<ModuleId> = (flow.after.values().flatten())
        .filter(|(from, _)| {
            graph.node(from.module).is_some_and(|node| {
                is_source(node.descriptor)
                    && node
                        .descriptor
                        .outputs
                        .get(from.port)
                        .is_some_and(|port| port.signal == SignalType::Gate)
            })
        })
        .filter(|(_, to)| graph.node(*to).is_some_and(|node| !is_source(node.descriptor)))
        .map(|(_, to)| *to)
        .collect();
    let gated = flow.reach(graph, gates);
    let mut found = BTreeMap::new();
    for (&from, to) in flow.after.values().flatten().map(|(from, to)| (from, *to)) {
        let Some(node) = graph.node(to) else { continue };
        if !value_of(&from) || !wide(&from) || bundles(node.descriptor) || found.contains_key(&to) {
            continue;
        }
        let reached = flow.reach(graph, [to]);
        let needs_apart = reached
            .iter()
            .filter_map(|&id| graph.node(id))
            .any(|node| bundles(node.descriptor));
        let mixed = (0..node.input_count())
            .filter_map(|port| graph.source_of(InputRef { module: to, port }))
            .any(|from| wide(&from) && !value_of(&from));
        let chain = if reached.iter().any(|id| gated.contains(id)) {
            Chain::Gated
        } else if needs_apart {
            Chain::Apart
        } else if mixed {
            Chain::Mixed
        } else {
            Chain::Newest
        };
        found.insert(to, chain);
    }
    found
}

/// True for an output that carries a source's note values, and not its gate.
pub(crate) fn is_value(graph: &Graph, from: OutputRef) -> bool {
    graph.node(from.module).is_some_and(|node| {
        is_source(node.descriptor)
            && (node.descriptor.outputs.get(from.port))
                .is_some_and(|port| port.channels == Channels::Voices && port.signal != SignalType::Gate)
    })
}

/// The modules that run as one on the newest note.
///
/// The set only grows. A module in it makes the cables after it narrower, so
/// one that was right to add stays right, and the walk ends.
pub(super) fn newest(graph: &Graph) -> BTreeSet<ModuleId> {
    let mut found = BTreeSet::new();
    if !graph.nodes().any(|(_, node)| is_source(node.descriptor)) {
        return found;
    }
    loop {
        let widths = super::infer_with(graph, true, &found, &BTreeSet::new());
        let before = found.len();
        let more = chains(graph, &widths).into_iter();
        found.extend(more.filter(|(_, chain)| *chain == Chain::Newest).map(|(id, _)| id));
        if found.len() == before {
            return found;
        }
    }
}

/// Where the notes that a module names come from ([`note_sources`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct NoteSources {
    /// The modules that give those notes their voices. None for a module
    /// that plays no source's notes.
    pub sources: BTreeSet<ModuleId>,
    /// Whether each voice of the module is the same voice of a source.
    pub own: bool,
}

/// The sources of the notes that `module` names, which runs `voices` voices.
///
/// A source with as many voices, and no module on the way that makes voices
/// of its own, gives each voice its note. Otherwise the sources before the
/// module's pitch inputs count, and any note of theirs is a note for every
/// voice, as for a chord made from one key.
pub(crate) fn note_sources(graph: &Graph, module: ModuleId, voices: usize) -> NoteSources {
    let Some(node) = graph.node(module) else {
        return NoteSources::default();
    };
    let before = |to: ModuleId| {
        let count = graph.node(to).map_or(0, |node| node.input_count());
        let cables = (0..count).filter_map(move |port| graph.source_of(InputRef { module: to, port }));
        let moved = graph.assignments().filter(move |(_, a)| a.target == to);
        cables.chain(moved.map(|(_, a)| a.source)).map(|from| from.module)
    };
    // Every source before `first`, without passing a module that `stops`.
    let sources = |first: Vec<ModuleId>, stops: &dyn Fn(&ModuleDescriptor) -> bool| {
        let (mut seen, mut next, mut found) = (BTreeSet::new(), first, BTreeSet::new());
        while let Some(id) = next.pop() {
            let Some(node) = graph.node(id).filter(|_| seen.insert(id)) else {
                continue;
            };
            if is_source(node.descriptor) {
                found.insert(id);
            } else if !stops(node.descriptor) {
                next.extend(before(id));
            }
        }
        found
    };
    if voices > 1 {
        let mut own = sources(before(module).collect(), &bundles);
        own.retain(|&id| {
            graph.node(id).is_some_and(|node| {
                let count = node.descriptor.voice_count();
                count.is_some_and(|(index, count)| {
                    count.voices(&node.descriptor.params[index], node.params[index]) == voices
                })
            })
        });
        if !own.is_empty() {
            return NoteSources {
                sources: own,
                own: true,
            };
        }
    }
    let pitches = (node.descriptor.inputs.iter().enumerate())
        .filter(|(_, port)| port.signal == SignalType::Pitch)
        .filter_map(|(port, _)| graph.source_of(InputRef { module, port }))
        .map(|from| from.module);
    NoteSources {
        sources: sources(pitches.collect(), &|_| false),
        own: false,
    }
}
