//! Steps 5 and 6: what each module reads besides its cables. A modulated
//! parameter reads a buffer filled from its sources, an input where stereo
//! meets mono reads a downmix, and an unconnected input reads its default.

use super::*;
use crate::names::ModuleNames;

/// A modulation assignment the graph can schedule.
pub(super) struct CompiledAssignment {
    pub(super) id: AssignmentId,
    pub(super) source: OutputRef,
    pub(super) target_node: usize,
    pub(super) param: usize,
    pub(super) depth: f32,
    pub(super) enabled: bool,
    pub(super) polarity: Option<Polarity>,
    pub(super) source_polarity: Polarity,
    /// The source is an unknown placeholder.
    pub(super) silent_source: bool,
}

/// Assignments the graph can actually schedule. Dangling ones are dropped.
pub(super) fn compile_assignments(layout: &Layout) -> Vec<CompiledAssignment> {
    layout
        .graph
        .assignments()
        .filter_map(|(id, assignment)| {
            let &target_node = layout.index_of.get(&assignment.target)?;
            let &source_node = layout.index_of.get(&assignment.source.module)?;
            let source = layout.nodes[source_node];
            let target = layout.nodes[target_node];
            let param_count = target
                .unknown
                .as_ref()
                .map_or(target.descriptor.params.len(), |unknown| unknown.parameters.len());
            if assignment.source.port >= source.output_count() || assignment.param >= param_count {
                return None;
            }
            Some(CompiledAssignment {
                id,
                source: assignment.source,
                target_node,
                param: assignment.param,
                depth: assignment.depth,
                enabled: assignment.enabled,
                polarity: assignment.polarity,
                source_polarity: source
                    .descriptor
                    .outputs
                    .get(assignment.source.port)
                    .map_or(Polarity::Bipolar, |port| {
                        port.polarity_at(source.descriptor, &source.params)
                    }),
                silent_source: source.unknown.is_some(),
            })
        })
        .collect()
}

/// Identifies one shared default buffer. Value defaults are keyed by their
/// bits, so each distinct value gets one buffer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum DefaultKey {
    Value(u32),
    BarPhase,
    BeatPhase,
    Playing,
    TransportReset,
}

impl DefaultKey {
    /// `None` for defaults that read the shared zero buffer. The pattern
    /// compares with `==`, so -0.0 reads it too.
    pub(super) fn of(default: PortDefault) -> Option<Self> {
        match default {
            // The module ignores the input while it has no cable.
            PortDefault::Value(0.0) | PortDefault::OwnPhase => None,
            PortDefault::Value(value) => Some(Self::Value(value.to_bits())),
            PortDefault::BarPhase => Some(Self::BarPhase),
            PortDefault::BeatPhase => Some(Self::BeatPhase),
            PortDefault::Playing => Some(Self::Playing),
            PortDefault::TransportReset => Some(Self::TransportReset),
        }
    }
}

/// One source of a modulated parameter.
pub(super) struct SourceSpec {
    /// Index into the compiled assignment list.
    pub(super) assignment: usize,
    /// Buffer index the fill reads. A delay tap when the assignment was broken.
    pub(super) buffer: usize,
}

/// The buffer of one modulated parameter, and the sources that fill it.
pub(super) struct FillSpec {
    pub(super) param: usize,
    pub(super) buffer: usize,
    pub(super) sources: Vec<SourceSpec>,
}

/// Mixes the two channels, or adds the two voices, in `left` and `right` into
/// `output`.
pub(super) struct DownmixSpec {
    pub(super) kind: DownmixKind,
    pub(super) left: usize,
    pub(super) right: usize,
    /// The buffer with the newest voice, for [`DownmixKind::Newest`].
    pub(super) selector: Option<usize>,
    pub(super) output: usize,
}

/// What each module reads besides its cables, by buffer index.
pub(super) struct Inputs {
    /// Fills per module and copy.
    pub(super) fills_of: Vec<Vec<Vec<FillSpec>>>,
    /// Downmixes each module fills before it runs.
    pub(super) downmixes: Vec<Vec<DownmixSpec>>,
    /// Downmixes for the audio output, which run before the outputs are
    /// summed.
    pub(super) output_downmixes: Vec<DownmixSpec>,
    /// The downmix buffer an input reads instead of its stereo cable.
    pub(super) downmixed: BTreeMap<(InputRef, usize), usize>,
    /// The buffer with the voices of an input added together, by side, on a
    /// mixer that adds voices (polyphony.md, rule 31).
    pub(super) added: BTreeMap<(InputRef, usize), usize>,
    /// The buffer with the newest note's value of a source's output, for each
    /// module that runs as one on it.
    picked: BTreeMap<(usize, OutputRef), usize>,
    /// The buffer that each followed source writes its newest voice to.
    pub(super) newest: BTreeMap<usize, usize>,
    /// One buffer per distinct default that an unconnected input reads.
    pub(super) defaults: BTreeMap<DefaultKey, usize>,
}

impl Inputs {
    pub(super) fn new(
        layout: &Layout,
        compiled: &[CompiledAssignment],
        plan: &Plan,
        live: &[bool],
        fades: &FadePlan,
        buffers: &mut Buffers,
    ) -> Self {
        let n = layout.ids.len();
        let mut inputs = Self {
            fills_of: (0..n)
                .map(|v| (0..layout.channels(v)).map(|_| Vec::new()).collect())
                .collect(),
            downmixes: (0..n).map(|_| Vec::new()).collect(),
            output_downmixes: Vec::new(),
            downmixed: BTreeMap::new(),
            added: BTreeMap::new(),
            picked: BTreeMap::new(),
            newest: BTreeMap::new(),
            defaults: BTreeMap::new(),
        };
        inputs.add_newest(layout, compiled, buffers);
        inputs.add_fills(layout, compiled, plan, live, fades, buffers);
        inputs.add_voices(layout, plan, buffers);
        inputs.add_downmixes(layout, plan, buffers);
        inputs.add_defaults(layout, live, buffers);
        inputs
    }

    /// Step 5: one buffer per modulated parameter and copy. Sources in
    /// assignment id order. A parameter whose last assignment is leaving
    /// keeps its fill while the contribution ramps out (rule 9).
    fn add_fills(
        &mut self,
        layout: &Layout,
        compiled: &[CompiledAssignment],
        plan: &Plan,
        live: &[bool],
        fades: &FadePlan,
        buffers: &mut Buffers,
    ) {
        let mut groups: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        let fillable = |v: usize| live[v] && layout.nodes[v].unknown.is_none() && layout.is_dsp(v);
        for (i, assignment) in compiled.iter().enumerate() {
            let v = assignment.target_node;
            if fillable(v) {
                groups.entry((v, assignment.param)).or_default().push(i);
            }
        }
        let leaving = fades
            .leaving_params()
            .chain(fades.carried_fills().map(|fill| (fill.module(), fill.param())));
        for (module, param) in leaving {
            if let Some(&v) = layout.index_of.get(&module)
                && fillable(v)
                && param < layout.nodes[v].descriptor.params.len()
            {
                groups.entry((v, param)).or_default();
            }
        }
        let mut means = BTreeMap::new();
        for ((node, param), sources) in groups {
            for ch in 0..layout.channels(node) {
                let buffer = buffers.add();
                let sources = sources
                    .iter()
                    .map(|&i| {
                        let assignment = &compiled[i];
                        let buffer = if let Some(&newest) = self.picked.get(&(node, assignment.source)) {
                            newest
                        } else if !layout.reads_downmix(node, assignment.source) {
                            plan.assignment_buffer(layout, assignment, layout.copy_channel(node, ch))
                        } else {
                            // A stereo source into a module that runs as one
                            // gives the mean, because a parameter has no signal
                            // type (stereo spec, rule 17). Two copies share it.
                            let channel = layout.copy_channel(node, ch) / 2 * 2;
                            let left = plan.assignment_buffer(layout, assignment, channel);
                            let right = plan.assignment_buffer(layout, assignment, channel + 1);
                            *means.entry((node, left, right)).or_insert_with(|| {
                                let output = buffers.add();
                                self.downmixes[node].push(DownmixSpec {
                                    kind: DownmixKind::Mean,
                                    left,
                                    right,
                                    selector: None,
                                    output,
                                });
                                output
                            })
                        };
                        SourceSpec { assignment: i, buffer }
                    })
                    .collect();
                self.fills_of[node][ch].push(FillSpec { param, buffer, sources });
            }
        }
    }

    /// A module that follows the newest note reads one value for each frame:
    /// that of the voice its source names. The source names it in a buffer of
    /// its own, which it writes when it runs, before every module it feeds.
    /// No such module leads back to the source, so none reads it too early.
    fn add_newest(&mut self, layout: &Layout, compiled: &[CompiledAssignment], buffers: &mut Buffers) {
        let cables = (layout.graph.cables()).map(|(from, to)| (from, layout.index_of.get(&to.module).copied()));
        let moved = compiled.iter().map(|a| (a.source, Some(a.target_node)));
        for (from, v) in cables.chain(moved) {
            let Some(v) = v.filter(|&v| layout.widths.newest.contains(&layout.ids[v])) else {
                continue;
            };
            let voices = layout.widths.outputs[&from].voices;
            if voices == 1
                || self.picked.contains_key(&(v, from))
                || !crate::width::newest::is_value(layout.graph, from)
            {
                continue;
            }
            let source = layout.index(from.module);
            let selector = *self.newest.entry(source).or_insert_with(|| buffers.add());
            let mut value = layout.channel_buffer(from, 0);
            for voice in 1..voices {
                let output = buffers.add();
                self.downmixes[v].push(DownmixSpec {
                    kind: DownmixKind::Newest(voice as u8),
                    left: value,
                    right: layout.channel_buffer(from, voice * 2),
                    selector: Some(selector),
                    output,
                });
                value = output;
            }
            self.picked.insert((v, from), value);
        }
    }

    /// On a mixer that adds voices, each side of an input with several voices
    /// gets a buffer with their sum (polyphony.md, rule 31). Two voices are
    /// added at a time, in voice order. A downmix of the two sides reads
    /// these, so they come first.
    fn add_voices(&mut self, layout: &Layout, plan: &Plan, buffers: &mut Buffers) {
        for &module in &layout.widths.adding {
            let v = layout.index(module);
            for port in 0..layout.nodes[v].input_count() {
                let input = InputRef { module, port };
                let Some(from) = layout.graph.source_of(input) else {
                    continue;
                };
                let width = layout.widths.outputs[&from];
                if width.voices == 1 {
                    continue;
                }
                for side in 0..width.sides {
                    let mut voices =
                        (0..width.voices).filter_map(|voice| plan.input_buffer(layout, input, voice * 2 + side));
                    let Some(mut sum) = voices.next() else { continue };
                    for voice in voices {
                        let output = buffers.add();
                        self.downmixes[v].push(DownmixSpec {
                            kind: DownmixKind::Add,
                            left: sum,
                            right: voice,
                            selector: None,
                            output,
                        });
                        sum = output;
                    }
                    self.added.insert((input, side), sum);
                }
            }
        }
    }

    /// The buffer channel `ch` of `input` reads: the voices added together
    /// where its mixer adds them, and otherwise the cable's own.
    /// `None` when unconnected.
    pub(super) fn buffer(&self, layout: &Layout, plan: &Plan, input: InputRef, ch: usize) -> Option<usize> {
        let picked = || {
            let from = layout.graph.source_of(input)?;
            self.picked.get(&(layout.index(input.module), from)).copied()
        };
        // A mono cable carries the same sum on both sides.
        self.added
            .get(&(input, ch % 2))
            .or_else(|| self.added.get(&(input, 0)))
            .copied()
            .or_else(picked)
            .or_else(|| plan.input_buffer(layout, input, ch))
    }

    /// Where stereo meets an input of a module that runs as one, a downmix
    /// fills a buffer of its own (stereo spec, rule 11). A `Stereo` input
    /// reads both channels itself instead. The copies of a module that only a
    /// control made run twice share one downmix (rule 32).
    fn add_downmixes(&mut self, layout: &Layout, plan: &Plan, buffers: &mut Buffers) {
        for v in 0..layout.ids.len() {
            for (port, spec) in layout.nodes[v].descriptor.inputs.iter().enumerate() {
                let input = InputRef {
                    module: layout.ids[v],
                    port,
                };
                let Some(&from) = layout.graph.cables.get(&input) else {
                    continue;
                };
                if !layout.reads_downmix(v, from) || spec.channels == Channels::Stereo {
                    continue;
                }
                if spec.channels == Channels::Voices {
                    continue;
                }
                for voice in 0..layout.widths.voices[&layout.ids[v]] {
                    if voice > 0 && layout.widths.outputs[&from].voices == 1 {
                        let shared = self.downmixed[&(input, 0)];
                        self.downmixed.insert((input, voice), shared);
                        continue;
                    }
                    // Missing voices read defaults, rather than downmixing other voices.
                    let Some(left) = self.buffer(layout, plan, input, voice * 2) else {
                        continue;
                    };
                    let Some(right) = self.buffer(layout, plan, input, voice * 2 + 1) else {
                        continue;
                    };
                    let output = buffers.add();
                    let downmix = DownmixSpec {
                        kind: DownmixKind::of(spec.signal),
                        left,
                        right,
                        selector: None,
                        output,
                    };
                    match layout.nodes[v].descriptor.role {
                        ModuleRole::Dsp(_)
                        | ModuleRole::Mixer(_)
                        | ModuleRole::Blend(_)
                        | ModuleRole::Notes(_)
                        | ModuleRole::Transport { .. }
                        | ModuleRole::Scale { .. }
                        | ModuleRole::Scene { .. }
                        | ModuleRole::Link { .. } => self.downmixes[v].push(downmix),
                        ModuleRole::AudioOutput(_) => self.output_downmixes.push(downmix),
                        ModuleRole::UnitDelay => continue,
                    }
                    self.downmixed.insert((input, voice), output);
                }
            }
        }
    }

    /// One buffer for each transport phase a probe names, beside those an
    /// unconnected input reads, so the engine fills it and the probe reads
    /// it (telemetry.md, How it works, step 3).
    pub(super) fn keep_probed(
        &mut self,
        targets: impl Iterator<Item = crate::telemetry::ProbeTarget>,
        buffers: &mut Buffers,
    ) {
        for target in targets {
            let key = match target {
                crate::telemetry::ProbeTarget::BarPhase => DefaultKey::BarPhase,
                crate::telemetry::ProbeTarget::BeatPhase => DefaultKey::BeatPhase,
                crate::telemetry::ProbeTarget::Output(_)
                | crate::telemetry::ProbeTarget::Played(_)
                | crate::telemetry::ProbeTarget::Both(..)
                | crate::telemetry::ProbeTarget::MidSide(_) => continue,
            };
            self.defaults.entry(key).or_insert_with(|| buffers.add());
        }
    }

    /// Step 6: one buffer per distinct default that an unconnected input
    /// reads. Only DSP modules read their inputs through pointers.
    fn add_defaults(&mut self, layout: &Layout, live: &[bool], buffers: &mut Buffers) {
        for (v, node) in layout.nodes.iter().enumerate() {
            if !live[v] || !layout.is_dsp(v) {
                continue;
            }
            for port in 0..node.input_count() {
                let input = InputRef {
                    module: layout.ids[v],
                    port,
                };
                if let Some(from) = layout.graph.source_of(input) {
                    let width = layout.widths.outputs.get(&from).copied().unwrap_or_default();
                    if node
                        .descriptor
                        .inputs
                        .get(port)
                        .is_none_or(|spec| spec.channels != Channels::Voices)
                        && (width.voices == 1 || width.voices >= layout.widths.voices[&layout.ids[v]])
                    {
                        continue;
                    }
                }
                if let Some(key) = DefaultKey::of(layout.default_of(input)) {
                    self.defaults.entry(key).or_insert_with(|| buffers.add());
                }
            }
        }
    }
}
