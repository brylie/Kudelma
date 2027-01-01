//! Voice and stereo width inference (ADR-0020 and ADR-0038).
//!
//! A control-thread work queue propagates increasing widths to a fixed point.
//! Modulation assignments never widen a module. Spec: `docs/design/polyphony.md`.

use crate::descriptor::{Channels, ModuleDescriptor, ModuleRole};
use crate::graph::{Graph, InputRef, ModuleId, OutputRef};
use crate::names::ModuleNames;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod adding;
pub(crate) mod newest;

/// Voice count and stereo side count of an output cable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Width {
    /// Number of voices, from 1 to 16.
    pub voices: usize,
    /// One for mono, two for stereo inside each voice.
    pub sides: usize,
}

impl Default for Width {
    fn default() -> Self {
        Self::MONO
    }
}

impl Width {
    /// One mono voice.
    pub const MONO: Self = Self { voices: 1, sides: 1 };
    /// One stereo voice.
    pub const STEREO: Self = Self { voices: 1, sides: 2 };
}

/// Widths and copy counts of one graph.
#[derive(Debug, Default)]
pub(crate) struct Widths {
    /// Modules copied per stereo side, within each voice.
    pub per_channel: BTreeSet<ModuleId>,
    /// Outputs with two sides per voice.
    pub stereo_outputs: BTreeSet<OutputRef>,
    /// The stereo outputs whose only source of width is a control that opens
    /// an output (ADR-0114). They play what a mono cable does while each
    /// control is at its lowest, so a module that tells the widths apart
    /// treats them as mono on each side.
    pub opened_outputs: BTreeSet<OutputRef>,
    /// The modules copied per stereo side only because a control opened an
    /// output. Their inputs read an ordinary stereo cable as they did while
    /// the module ran as one (stereo.md, rule 32).
    pub opened_copies: BTreeSet<ModuleId>,
    /// Voice copies per module; bundle-aware modules have one.
    pub voices: BTreeMap<ModuleId, usize>,
    /// Width of every output.
    pub outputs: BTreeMap<OutputRef, Width>,
    /// The modules that only add sounds: the mixers, and each blend that
    /// carries nothing else (polyphony.md, rules 31 and 33).
    pub mixers: BTreeSet<ModuleId>,
    /// The mixers that run as one and add the voices of their inputs
    /// (polyphony.md, rule 31).
    pub adding: BTreeSet<ModuleId>,
    /// The modules that run as one and follow the newest note of a source.
    pub newest: BTreeSet<ModuleId>,
    /// Those modules, and every module after them.
    pub following: BTreeSet<ModuleId>,
    /// Number of modules handled by the work queue.
    pub visited: usize,
}

/// Bundle-aware modules read every voice and side in one instance.
fn bundles(descriptor: &ModuleDescriptor) -> bool {
    descriptor
        .inputs
        .iter()
        .chain(descriptor.outputs)
        .any(|port| port.channels.is_voices())
}

/// Only ordinary DSP and delay modules can be copied per stereo side.
fn can_copy(descriptor: &ModuleDescriptor) -> bool {
    // The Scale and Tuning module runs as one: the patch has one active
    // scale. A Scene runs as one too: a knob has one value for all voices.
    descriptor.role.factory().is_some() && !descriptor.role.is_scale() && descriptor.role.scene_param().is_none()
        || matches!(descriptor.role, ModuleRole::UnitDelay)
            && !bundles(descriptor)
            && !descriptor
                .inputs
                .iter()
                .chain(descriptor.outputs)
                .any(|port| port.channels.is_stereo())
}

/// True when a MIDI mapping or a Scene holds the parameter `at`. Every value
/// they set reaches its followers too.
fn is_mapped(graph: &Graph, at: (ModuleId, usize)) -> bool {
    graph
        .midi_mappings
        .values()
        .any(|mapping| (mapping.target, mapping.param) == at)
        || graph
            .scenes
            .values()
            .flat_map(|list| &list.controls)
            .any(|control| (control.target, control.param) == at)
}

/// True when something other than a hand can move parameter `param` of
/// `module`: an assignment, a MIDI mapping, or a Scene, or one of the last two
/// on a parameter that it follows. They move it on the
/// audio thread, so the patch must be ready before they do. An assignment
/// counts also while it is off or at depth 0, since neither of those edits
/// compiles.
fn is_moved(graph: &Graph, module: ModuleId, param: usize) -> bool {
    graph
        .assignments
        .values()
        .any(|assignment| (assignment.target, assignment.param) == (module, param))
        || is_mapped(graph, (module, param))
        || graph
            .midi_followers
            .iter()
            .any(|(&source, followers)| followers.contains(&(module, param)) && is_mapped(graph, source))
}

/// True while a `StereoWhen` output is stereo: it was before, or its
/// parameter can be above its lowest value (ADR-0114).
fn opens(graph: &Graph, module: ModuleId, port: usize) -> bool {
    let Some(node) = graph.node(module) else { return false };
    let Some(param) = node.descriptor.opened_by(port) else {
        return false;
    };
    graph.opened.contains(&OutputRef { module, port })
        || node.params[param] > node.descriptor.params[param].min
        || is_moved(graph, module, param)
}

/// True when setting parameter `param` of `module` to `value` makes one of
/// its outputs stereo that is mono now, which takes a new schedule.
pub(crate) fn would_open(graph: &Graph, module: ModuleId, param: usize, value: f32) -> bool {
    graph.node(module).is_some_and(|node| {
        value > node.descriptor.params[param].min
            && (0..node.descriptor.outputs.len())
                .any(|port| node.descriptor.opened_by(port) == Some(param) && !opens(graph, module, port))
    })
}

/// Computes output widths from this module's current input and copy widths.
#[expect(
    clippy::expect_used,
    reason = "control thread (ADR-0001): a broken invariant here is a bug to stop on, and no audio runs on this thread"
)]
fn outputs(graph: &Graph, widths: &Widths, id: ModuleId, opening: bool) -> Vec<Width> {
    let node = graph.node(id).expect("queued modules exist");
    #[expect(
        clippy::disallowed_methods,
        reason = "edge: the copy count, on any module that has one (ADR-0080)"
    )]
    let declared = node
        .descriptor
        .param_index(crate::shared_names::VOICES)
        .map_or(1, |i| node.params[i].round().clamp(1.0, 16.0) as usize);
    let bundle_sides = if bundles(node.descriptor) {
        node.descriptor
            .inputs
            .iter()
            .position(|port| port.channels == Channels::Voices)
            .and_then(|port| graph.source_of(InputRef { module: id, port }))
            .and_then(|from| widths.outputs.get(&from))
            .map_or(1, |width| width.sides)
    } else {
        1
    };
    (0..node.output_count())
        .map(|index| {
            let channels = node
                .descriptor
                .outputs
                .get(index)
                .map_or(Channels::PerChannel, |port| port.channels);
            Width {
                voices: channels.output_voices(declared).unwrap_or_else(|| widths.voices[&id]),
                sides: if channels == Channels::Stereo
                    || opening && opens(graph, id, index)
                    || widths.per_channel.contains(&id)
                    || channels == Channels::PerChannel && bundle_sides == 2
                {
                    2
                } else {
                    1
                },
            }
        })
        .collect()
}

/// Finds every output's width. Mono graphs retain the existing schedule shape.
///
/// When a control has opened an output, the widths are worked out a second
/// time with those outputs mono. What is stereo only the first time has its
/// width from such controls alone, and a module copied only the first time is
/// copied by them alone.
pub(crate) fn infer(graph: &Graph) -> Widths {
    let newest = newest::newest(graph);
    let mixers = adding::mixers(graph);
    let mut widths = infer_with(graph, true, &newest, &adding::adding(graph, true, &newest, &mixers));
    widths.following = newest::following(graph, &newest);
    let any_opened = graph
        .nodes()
        .any(|(id, node)| (0..node.descriptor.outputs.len()).any(|port| opens(graph, id, port)));
    if any_opened {
        let closed = infer_with(graph, false, &newest, &adding::adding(graph, false, &newest, &mixers));
        let outputs = widths.stereo_outputs.difference(&closed.stereo_outputs);
        widths.opened_outputs = outputs.copied().collect();
        widths.opened_copies = widths.per_channel.difference(&closed.per_channel).copied().collect();
    }
    widths.mixers = mixers;
    widths
}

/// The widths, with the outputs that a control opens as they are, or with
/// `opening` false, as if none were open. The mixers in `adding` run as one.
fn infer_with(graph: &Graph, opening: bool, newest: &BTreeSet<ModuleId>, adding: &BTreeSet<ModuleId>) -> Widths {
    let mut leaving: BTreeMap<ModuleId, Vec<(usize, InputRef)>> = BTreeMap::new();
    for (from, to) in graph.cables() {
        leaving.entry(from.module).or_default().push((from.port, to));
    }
    let mut widths = Widths {
        adding: adding.clone(),
        newest: newest.clone(),
        ..Widths::default()
    };
    for (id, node) in graph.nodes() {
        widths.voices.insert(id, 1);
        for port in 0..node.output_count() {
            widths.outputs.insert(OutputRef { module: id, port }, Width::MONO);
        }
    }
    let mut queue: VecDeque<_> = graph
        .nodes()
        .filter(|(_, node)| {
            node.descriptor.outputs.iter().any(|port| {
                matches!(
                    port.channels,
                    Channels::Stereo | Channels::StereoWhen(_) | Channels::Voices | Channels::FixedVoices(_)
                )
            })
        })
        .map(|(id, _)| id)
        .collect();
    let mut queued: BTreeSet<_> = queue.iter().copied().collect();
    while let Some(id) = queue.pop_front() {
        queued.remove(&id);
        widths.visited += 1;
        for (port, width) in outputs(graph, &widths, id, opening).into_iter().enumerate() {
            widths.outputs.insert(OutputRef { module: id, port }, width);
        }
        for &(port, to) in leaving.get(&id).into_iter().flatten() {
            let from_width = widths.outputs[&OutputRef { module: id, port }];
            let Some(target) = graph.node(to.module) else { continue };
            let Some(spec) = target.descriptor.inputs.get(to.port) else {
                continue;
            };
            let mut changed = false;
            if !bundles(target.descriptor)
                && !adding.contains(&to.module)
                && !newest.contains(&to.module)
                && !matches!(
                    target.descriptor.role,
                    ModuleRole::AudioOutput(_) | ModuleRole::Scale { .. } | ModuleRole::Scene { .. }
                )
                && from_width.voices > widths.voices[&to.module]
            {
                widths.voices.insert(to.module, from_width.voices);
                changed = true;
            }
            if spec.channels == Channels::PerChannel && from_width.sides == 2 && can_copy(target.descriptor) {
                changed |= widths.per_channel.insert(to.module);
            }
            // A consumer such as Voice merge owns its sides and emits a stereo
            // result when its bundle input is stereo, without stereo copies.
            if spec.channels == Channels::Voices && from_width.sides == 2 {
                changed |= outputs(graph, &widths, to.module, opening)
                    .iter()
                    .enumerate()
                    .any(|(port, width)| {
                        widths.outputs.get(&OutputRef {
                            module: to.module,
                            port,
                        }) != Some(width)
                    });
            }
            if changed && queued.insert(to.module) {
                queue.push_back(to.module);
            }
        }
    }
    for (&output, width) in &widths.outputs {
        if width.sides == 2 {
            widths.stereo_outputs.insert(output);
        }
    }
    widths
}

#[cfg(test)]
mod tests;
