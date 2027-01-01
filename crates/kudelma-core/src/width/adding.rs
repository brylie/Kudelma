//! Which mixers add the voices of their inputs together (polyphony.md,
//! rules 31 and 33).
//!
//! A mixer that runs once per voice gives a one-voice sound, such as a drum,
//! to every copy, so the sound plays once for each voice of the instrument
//! beside it. Such a mixer runs as one and adds the voices instead, unless
//! something after it still needs them apart.

use super::{Widths, bundles, infer_with};
use crate::descriptor::ModuleRole;
use crate::graph::{Graph, ModuleId, OutputRef};
use crate::signal::SignalType;
use std::collections::{BTreeMap, BTreeSet};

/// The modules of `graph` that can add the voices of their inputs together:
/// every mixer, and every blend whose cables all carry a sound.
///
/// A blend says nothing of what it carries, since its ports take any signal.
/// So a cable from a blend carries a sound when that blend's own cables do.
/// The walk starts with every blend that has a cable and takes out those with
/// another signal in them, until none is left to take out. So a loop of
/// blends carries a sound when everything that goes into the loop does.
pub(super) fn mixers(graph: &Graph) -> BTreeSet<ModuleId> {
    let role = |module: ModuleId| graph.node(module).map(|node| node.descriptor.role);
    let into: Vec<(OutputRef, ModuleId)> = graph
        .cables()
        .map(|(from, to)| (from, to.module))
        .filter(|&(_, to)| matches!(role(to), Some(ModuleRole::Blend(_))))
        .collect();
    let mut blends: BTreeSet<ModuleId> = into.iter().map(|&(_, to)| to).collect();
    let is_sound = |from: OutputRef, blends: &BTreeSet<ModuleId>| match role(from.module) {
        Some(ModuleRole::Blend(_)) => blends.contains(&from.module),
        _ => graph
            .node(from.module)
            .and_then(|node| node.descriptor.outputs.get(from.port))
            .is_some_and(|port| port.signal == SignalType::Audio),
    };
    while let Some(&(_, other)) = into
        .iter()
        .find(|&&(from, to)| blends.contains(&to) && !is_sound(from, &blends))
    {
        blends.remove(&other);
    }
    let named = graph
        .nodes()
        .filter(|(_, node)| matches!(node.descriptor.role, ModuleRole::Mixer(_)));
    blends.extend(named.map(|(id, _)| id));
    blends
}

/// Those of `mixers` that run as one and add voices.
///
/// The set only grows. Adding a mixer to it can only make the cables after
/// the mixer narrower, so a mixer that was right to add stays right, and the
/// walk ends after at most one round per mixer.
pub(super) fn adding(
    graph: &Graph,
    opening: bool,
    newest: &BTreeSet<ModuleId>,
    mixers: &BTreeSet<ModuleId>,
) -> BTreeSet<ModuleId> {
    let mut adding = BTreeSet::new();
    if mixers.is_empty() {
        return adding;
    }
    loop {
        let widths = infer_with(graph, opening, newest, &adding);
        let more: Vec<ModuleId> = mixers
            .iter()
            .copied()
            .filter(|mixer| !adding.contains(mixer) && is_mixed(graph, &widths, *mixer))
            .filter(|&mixer| {
                let mut with = adding.clone();
                with.insert(mixer);
                !needs_voices(graph, mixers, &infer_with(graph, opening, newest, &with), mixer)
            })
            .collect();
        if more.is_empty() {
            return adding;
        }
        adding.extend(more);
    }
}

/// True when one-voice and several-voice cables meet at `module`.
fn is_mixed(graph: &Graph, widths: &Widths, module: ModuleId) -> bool {
    let voices = || {
        graph
            .cables()
            .filter(move |(_, to)| to.module == module)
            .filter_map(|(from, _)| Some(widths.outputs.get(&from)?.voices))
    };
    voices().any(|count| count == 1) && voices().any(|count| count > 1)
}

/// True when `mixer`, or a module its sound reaches, needs each voice apart.
/// `widths` are those with `mixer` adding, so every width left is from
/// elsewhere, such as the envelopes of a synth's voices.
fn needs_voices(graph: &Graph, mixers: &BTreeSet<ModuleId>, widths: &Widths, mixer: ModuleId) -> bool {
    let wide = |from: &OutputRef| widths.outputs.get(from).is_some_and(|width| width.voices > 1);
    let mut after: BTreeMap<ModuleId, Vec<ModuleId>> = BTreeMap::new();
    for (from, to) in graph.cables() {
        after.entry(from.module).or_default().push(to.module);
    }
    let mut reached = BTreeSet::from([mixer]);
    let mut next = vec![mixer];
    while let Some(module) = next.pop() {
        for &to in after.get(&module).into_iter().flatten() {
            if reached.insert(to) {
                next.push(to);
            }
        }
    }
    let by_cable = reached
        .iter()
        .filter_map(|&id| graph.node(id))
        .any(|node| bundles(node.descriptor))
        || graph.cables().any(|(from, to)| {
            reached.contains(&to.module)
                && wide(&from)
                && graph.node(to.module).is_some_and(|node| {
                    !mixers.contains(&to.module) && !matches!(node.descriptor.role, ModuleRole::AudioOutput(_))
                })
        });
    // An assignment from several voices gives each copy its own value, and a
    // target that runs per voice reads each voice of its source.
    by_cable
        || graph.assignments().any(|(_, assignment)| {
            reached.contains(&assignment.target) && wide(&assignment.source)
                || reached.contains(&assignment.source.module)
                    && widths.voices.get(&assignment.target).is_some_and(|&voices| voices > 1)
        })
}
