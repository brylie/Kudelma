//! Runs a module over a span of a render, block by block, as the engine would.

use super::{Harness, render};
use crate::signal::default_signal;
use kudelma_core::testing::{BundleLayout, Bundled, Runner, Whole};
use kudelma_core::{MidiConfigTimeline, MidiEvent, Module, ProcessContext, TransportInfo, TransportSettings};
use std::ops::Range;

/// The transport from one frame of a render until the next change.
#[derive(Clone, Copy)]
pub(crate) struct TransportSpan {
    /// The frame where this transport takes effect.
    pub(crate) start: usize,
    /// The settings in force, so the next change can tell what it changed.
    pub(crate) settings: TransportSettings,
    /// The transport at `start`.
    pub(crate) info: TransportInfo,
}

/// The transport in force at `frame`, for a call that starts there.
pub(crate) fn transport_at_frame(spans: &[TransportSpan], frame: usize) -> TransportInfo {
    let span = spans[spans.partition_point(|span| span.start <= frame) - 1];
    span.info.later(frame - span.start)
}

/// Where `Harness::run_span` writes: the outputs, and with `seen`, the
/// highest and the last value each display published, taken after each
/// block as the engine takes them.
pub(crate) struct SpanOut<'a> {
    pub(crate) outputs: &'a mut [Vec<f32>],
    pub(crate) seen: Option<&'a mut [Vec<f32>; 2]>,
}

/// The score of a span: what changes, and where the next block must end so that each
/// change lands on its frame at every block size.
struct Score<'a> {
    harness: &'a Harness,
    transport: Vec<TransportSpan>,
    /// The parameter changes in order: `(frame, index, value)`.
    params: Vec<(usize, usize, f32)>,
    /// The first of `params` still to come. An index and not a search, as the shared
    /// checks call a module once per frame.
    next_param: usize,
    /// The MIDI of this block, its frames counted from the block's start.
    midi: Vec<MidiEvent>,
    midi_config: MidiConfigTimeline,
    /// True after a block with no MIDI. The timeline then already starts where it ends, so
    /// the next block with none leaves it as it is.
    midi_settled: bool,
    tables: kudelma_core::ScaleTables,
}

impl<'a> Score<'a> {
    /// The score of `harness` from frame `start` on.
    fn new(harness: &'a Harness, start: usize) -> Self {
        let params = harness.scheduled_params();
        let mut midi_config = MidiConfigTimeline::new(harness.midi.len());
        // Copy-state checks start a span after earlier zone announcements.
        let earlier = |event: &MidiEvent| (event.frame as usize) < start;
        let prior: Vec<_> = harness.midi.iter().copied().filter(earlier).collect();
        midi_config.begin_block(&prior);
        Self {
            harness,
            transport: harness.transport_spans(),
            next_param: params.partition_point(|&(frame, ..)| frame < start),
            params,
            midi: Vec::with_capacity(harness.midi.len()),
            midi_config,
            midi_settled: false,
            tables: harness.tables(),
        }
    }

    /// Sets the parameters that change at frame `start`. Returns whether any did.
    fn set_params(&mut self, module: &mut dyn Module, start: usize) -> bool {
        let first = self.next_param;
        while let Some(&(frame, index, value)) = self.params.get(self.next_param) {
            if frame != start {
                break;
            }
            module.set_param(index, value);
            self.next_param += 1;
        }
        self.next_param > first
    }

    /// The end of the block that starts at `start`: `block` frames on, or at the next
    /// change or the end of the render if that is sooner.
    fn block_end(&self, start: usize, block: usize, frames: usize) -> usize {
        let next_transport = self.transport.partition_point(|span| span.start <= start);
        let changes = [
            self.params.get(self.next_param).map(|&(frame, ..)| frame),
            self.transport.get(next_transport).map(|span| span.start),
        ];
        changes
            .into_iter()
            .flatten()
            .fold(frames, usize::min)
            .min(start + block)
    }

    /// Takes the MIDI of the block `span`.
    fn take_midi(&mut self, span: &Range<usize>) {
        self.midi.clear();
        let inside = |event: &&MidiEvent| span.contains(&(event.frame as usize));
        let events = self.harness.midi.iter().filter(inside);
        self.midi.extend(events.map(|event| MidiEvent {
            frame: event.frame - span.start as u32,
            ..*event
        }));
        if !(self.midi_settled && self.midi.is_empty()) {
            self.midi_config.begin_block(&self.midi);
            self.midi_settled = self.midi.is_empty();
        }
    }

    /// What the engine tells the module about the block `span`.
    fn context(&self, span: &Range<usize>) -> ProcessContext<'_> {
        let harness = self.harness;
        ProcessContext::new(harness.sample_rate, span.len(), &self.midi)
            .with_transport(transport_at_frame(&self.transport, span.start))
            .with_voice(harness.voice, harness.voice_count)
            .with_channel(harness.channel)
            .with_data(&harness.data)
            .with_scale(&self.tables, &[])
    }
}

/// How a span is played: over whole buffers, or with bundles, whose outputs change with
/// the settings.
enum Playing<'a, 'b> {
    Whole(Whole<'a>),
    Bundles(&'a mut Bundles, &'a mut [&'b mut [f32]]),
}

/// The channels of a module with bundles: which of the render's outputs it writes now,
/// and what its unconnected inputs read.
struct Bundles {
    input_layout: BundleLayout,
    normals: Vec<Vec<f32>>,
    /// The widest layout of the render, which its outputs are stored in.
    maximum: BundleLayout,
    /// The layout in force.
    active: BundleLayout,
    /// Whether the layout in force has each channel of the widest one.
    wanted: Vec<bool>,
}

impl Bundles {
    /// The bundles of `harness` at frame `start`, for a render of `frames` frames.
    fn new(harness: &Harness, transport: &[TransportSpan], start: usize, frames: usize) -> Self {
        let normal = |port: &kudelma_core::PortSpec| default_signal(port.default, transport, frames);
        let mut bundles = Self {
            input_layout: harness.input_layout(),
            normals: harness.descriptor.inputs.iter().map(normal).collect(),
            maximum: harness.output_layout(None),
            active: harness.output_layout(Some(start)),
            wanted: Vec::new(),
        };
        bundles.set_active(harness.output_layout(Some(start)));
        bundles
    }

    /// Takes a new layout, after a parameter changed.
    fn set_active(&mut self, layout: BundleLayout) {
        self.wanted.clear();
        self.wanted.resize(self.maximum.channels(), false);
        for port in 0..layout.ports() {
            let width = layout.width(port);
            for channel in 0..width.voices * width.sides {
                let (voice, side) = (channel / width.sides, channel % width.sides);
                self.wanted[self.maximum.index(port, voice, side)] = true;
            }
        }
        self.active = layout;
    }

    /// Runs `module` over the block `span` of whole buffers. It makes no list, as the
    /// shared checks call a module once per frame.
    fn run(
        &self,
        runner: &mut Runner,
        module: &mut dyn Module,
        ctx: &ProcessContext<'_>,
        span: &Range<usize>,
        (inputs, connected): (&[&[f32]], &[bool]),
        outputs: &mut [&mut [f32]],
    ) {
        let outputs = outputs
            .iter_mut()
            .zip(&self.wanted)
            .filter(|(_, wanted)| **wanted)
            .map(|(output, _)| &mut **output);
        let whole = Bundled {
            input_layout: &self.input_layout,
            inputs,
            connected,
            normals: &self.normals,
            output_layout: &self.active,
        };
        runner.run_bundles_at(module, ctx, span.start, &whole, outputs);
    }
}

impl Harness {
    /// Runs `module` over the frames in `span` of the render, in blocks of
    /// `block` frames, with the inputs, MIDI, and transport of those frames.
    /// Writes the same frames of `outputs`. With `seen`, it takes the
    /// module's display values after each block, as the engine does, and
    /// keeps in `seen[0]` the highest each one published, or for a gate
    /// mask every gate high in any block, and in `seen[1]` the last.
    pub(crate) fn run_span(
        &self,
        module: &mut dyn Module,
        block: usize,
        inputs: &[Vec<f32>],
        connected: &[bool],
        span: Range<usize>,
        out: SpanOut<'_>,
    ) {
        let SpanOut { outputs, mut seen } = out;
        let frames = span.end;
        let mut score = Score::new(self, span.start);
        let mut bundles = self
            .bundled()
            .then(|| Bundles::new(self, &score.transport, span.start, frames));
        // The work of each block is kept small, since the shared checks call a module once
        // per frame: the runner's pointer tables are reused, without bundles written only
        // once, and the layouts are worked out again only where a change lands.
        let (mut runner, mut whole_runner) = (Runner::default(), Runner::default());
        let whole_inputs: Vec<&[f32]> = inputs.iter().map(Vec::as_slice).collect();
        let mut whole_outputs: Vec<&mut [f32]> = outputs.iter_mut().map(Vec::as_mut_slice).collect();
        let mut whole = match bundles {
            None => Playing::Whole(whole_runner.whole(&whole_inputs, connected, &mut whole_outputs)),
            Some(ref mut bundles) => Playing::Bundles(bundles, &mut whole_outputs),
        };
        let mut start = span.start;
        while start < frames {
            let changed = score.set_params(module, start);
            let now = start..score.block_end(start, block, frames);
            score.take_midi(&now);
            let ctx = score.context(&now);
            match &mut whole {
                Playing::Whole(whole) => whole.run(module, &ctx, start),
                Playing::Bundles(bundles, whole_outputs) => {
                    if changed {
                        bundles.set_active(self.output_layout(Some(start)));
                    }
                    let ctx = ctx.with_midi_config(&score.midi_config);
                    let played = (whole_inputs.as_slice(), connected);
                    bundles.run(&mut runner, module, &ctx, &now, played, whole_outputs);
                }
            }
            if let Some(seen) = seen.as_deref_mut() {
                self.see_displays(module, seen);
            }
            start = now.end;
        }
    }

    /// Takes the display values of `module` after a block, as the engine does.
    fn see_displays(&self, module: &mut dyn Module, [highest, last]: &mut [Vec<f32>; 2]) {
        module.displays(last);
        let kinds = self.descriptor.displays.iter().map(|spec| spec.kind);
        for ((highest, &value), kind) in highest.iter_mut().zip(last.iter()).zip(kinds) {
            *highest = render::join_seen(kind, *highest, value);
        }
    }
}
