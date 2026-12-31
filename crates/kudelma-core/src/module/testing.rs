//! Helpers for testing a module in isolation, without an engine.

use super::*;

/// Whether a module's own gate or trigger output is high. Such an output
/// is exactly 0 or 1, so its midpoint reads it; a gate input is read
/// with [`crate::signal::GateReader`] instead (ADR-0068).
pub fn output_high(value: f32) -> bool {
    value >= 0.5
}

/// Runs `module.process` once over the given buffers, with the transport
/// stopped at position 0.
///
/// Every input and output slice must have the same length.
pub fn run(
    module: &mut dyn Module,
    sample_rate: f32,
    inputs: &[&[f32]],
    connected: &[bool],
    outputs: &mut [&mut [f32]],
    midi: &[MidiEvent],
) {
    run_with_transport(
        module,
        sample_rate,
        TransportInfo::default(),
        inputs,
        connected,
        outputs,
        midi,
    );
}

/// Like [`run`], with the given transport.
pub fn run_with_transport(
    module: &mut dyn Module,
    sample_rate: f32,
    transport: TransportInfo,
    inputs: &[&[f32]],
    connected: &[bool],
    outputs: &mut [&mut [f32]],
    midi: &[MidiEvent],
) {
    run_with_transport_and_channel(module, sample_rate, transport, inputs, connected, outputs, midi, 0);
}

/// A test port layout. Primary channels come first, in descriptor order;
/// extra voices and sides follow, grouped by port.
#[derive(Debug, Clone)]
pub struct BundleLayout {
    widths: Vec<crate::Width>,
}

impl BundleLayout {
    /// Validated widths for the ports in descriptor order.
    pub fn new(widths: Vec<crate::Width>) -> Self {
        assert!(
            widths
                .iter()
                .all(|width| (1..=16).contains(&width.voices) && (1..=2).contains(&width.sides))
        );
        Self { widths }
    }

    /// Number of flattened channel buffers.
    pub fn channels(&self) -> usize {
        self.widths.iter().map(|width| width.voices * width.sides).sum()
    }

    /// Number of ports.
    pub fn ports(&self) -> usize {
        self.widths.len()
    }

    /// Width of one port.
    pub fn width(&self, port: usize) -> crate::Width {
        self.widths[port]
    }

    /// Descriptor port owning a flattened channel (primary channels come first).
    /// Panics when the channel is outside this layout.
    pub fn port_of(&self, channel: usize) -> usize {
        if channel < self.ports() {
            return channel;
        }
        let mut extra = channel - self.ports();
        for (port, width) in self.widths.iter().enumerate() {
            let count = width.voices * width.sides - 1;
            if extra < count {
                return port;
            }
            extra -= count;
        }
        panic!("bundle channel index out of range");
    }

    /// Flattened buffer of a zero-based voice and side.
    pub fn index(&self, port: usize, voice: usize, side: usize) -> usize {
        let width = self.widths[port];
        assert!(voice < width.voices && side < width.sides);
        let channel = voice * width.sides + side;
        if channel == 0 {
            port
        } else {
            self.widths.len()
                + self.widths[..port]
                    .iter()
                    .map(|width| width.voices * width.sides - 1)
                    .sum::<usize>()
                + channel
                - 1
        }
    }
}

/// Runs bundle-aware IO in isolation. All buffers have `ctx`'s frame count.
/// This helper allocates its pointer tables before calling the module.
pub fn run_bundles(
    module: &mut dyn Module,
    ctx: &ProcessContext<'_>,
    input_layout: &BundleLayout,
    inputs: &[&[f32]],
    connected: &[bool],
    output_layout: &BundleLayout,
    outputs: &mut [&mut [f32]],
) {
    let normals = vec![vec![0.0; ctx.frames]; input_layout.ports()];
    run_bundles_with_normals(
        module,
        ctx,
        input_layout,
        inputs,
        connected,
        &normals.iter().map(Vec::as_slice).collect::<Vec<_>>(),
        output_layout,
        outputs,
    );
}

/// Like `run_bundles`, with each input's normal supplied for padded voices.
/// Makes a new [`Runner`] for the one call.
#[expect(
    clippy::too_many_arguments,
    reason = "a test helper that mirrors the engine's buffers one to one"
)]
pub fn run_bundles_with_normals(
    module: &mut dyn Module,
    ctx: &ProcessContext<'_>,
    input_layout: &BundleLayout,
    inputs: &[&[f32]],
    connected: &[bool],
    normals: &[&[f32]],
    output_layout: &BundleLayout,
    outputs: &mut [&mut [f32]],
) {
    Runner::default().run_bundles_with_normals(
        module,
        ctx,
        input_layout,
        inputs,
        connected,
        normals,
        output_layout,
        outputs,
    );
}

/// The pointer tables and right-hand buffers a call to `process` needs,
/// kept from one call to the next. A test that calls a module once per
/// frame, as a feedback loop does, then allocates only while the buffers
/// grow or the layout changes: with a new table and buffer for every
/// call, the allocations took most of the time of the shared checks over
/// every module.
///
/// The tables hold raw pointers into the buffers of the last call. They
/// are rewritten before each call and only read during it.
#[derive(Default)]
pub struct Runner {
    inputs: Vec<*const f32>,
    outputs: Vec<*mut f32>,
    right: Vec<RightPtr>,
    right_buffers: Vec<Vec<f32>>,
    bundles: Vec<BundlePort>,
}

/// The whole input buffers of a module with bundles, and the layouts of its inputs and
/// outputs, for [`Runner::run_bundles_at`].
pub struct Bundled<'a, N> {
    /// How many voices and sides each input has.
    pub input_layout: &'a BundleLayout,
    /// The input buffers, as `input_layout` orders them.
    pub inputs: &'a [&'a [f32]],
    /// Whether each input has a cable.
    pub connected: &'a [bool],
    /// What each input reads without one.
    pub normals: &'a [N],
    /// How many voices and sides each output has.
    pub output_layout: &'a BundleLayout,
}

/// Whole input and output buffers, ready for calls over parts of them. See
/// [`Runner::whole`].
pub struct Whole<'a> {
    runner: &'a mut Runner,
    /// Bit `i` is set when input `i` has a cable.
    connected: u64,
    /// The frames that every buffer has.
    frames: usize,
    /// The runner's tables point into buffers that are borrowed for `'a`.
    buffers: PhantomData<(&'a [f32], &'a mut [f32])>,
}

impl Whole<'_> {
    /// Runs `module` over frames `offset` to `offset + ctx.frames`, which must
    /// be inside every buffer. Each frame is meant to be played once: the right
    /// side of an output starts as silence, and a second call would find what
    /// the first one wrote.
    pub fn run(&mut self, module: &mut dyn Module, ctx: &ProcessContext<'_>, offset: usize) {
        assert!(offset + ctx.frames <= self.frames);
        // SAFETY: the pointers come from distinct slices that hold at
        // least `offset + frames` floats (checked above) and are borrowed for
        // as long as this value lives; `&mut [&mut [f32]]` guarantees outputs
        // are unique and cannot alias the shared input slices. The right
        // buffers are the runner's own, distinct, as long as their outputs,
        // and not touched while this value borrows the runner.
        let mut io = unsafe {
            PortIo::new(
                &self.runner.inputs,
                &self.runner.outputs,
                &[],
                &self.runner.right,
                &[],
                self.connected,
                offset,
                ctx.frames,
            )
        }
        .with_data(ctx.data);
        module.process(ctx, &mut io);
    }
}

impl Runner {
    /// [`run_with_context`] through this runner's tables.
    pub fn run_with_context(
        &mut self,
        module: &mut dyn Module,
        ctx: &ProcessContext<'_>,
        inputs: &[&[f32]],
        connected: &[bool],
        outputs: &mut [&mut [f32]],
    ) {
        let frames = ctx.frames;
        assert!(inputs.iter().all(|i| i.len() == frames));
        assert!(outputs.iter().all(|o| o.len() == frames));
        self.whole(inputs, connected, outputs).run(module, ctx, 0);
    }

    /// Like [`Runner::run_with_context`], for many calls over the same whole
    /// buffers: the pointer tables are written once, here, and
    /// [`Whole::run`] then plays any part of the buffers, as the engine calls
    /// a module part of the way into a buffer.
    pub fn whole<'a>(
        &'a mut self,
        inputs: &[&'a [f32]],
        connected: &[bool],
        outputs: &'a mut [&mut [f32]],
    ) -> Whole<'a> {
        let lengths = inputs.iter().map(|i| i.len()).chain(outputs.iter().map(|o| o.len()));
        let frames = lengths.min().unwrap_or(usize::MAX);
        self.inputs.clear();
        self.inputs.extend(inputs.iter().map(|i| i.as_ptr()));
        self.outputs.clear();
        self.outputs.extend(outputs.iter_mut().map(|o| o.as_mut_ptr()));
        // The isolation harness exposes the left output to its caller. Give
        // each output a separate right buffer so stereo modules can run
        // too. Each call finds its frames of it at 0, as a new buffer.
        self.right_buffers.resize_with(outputs.len(), Vec::new);
        self.right.clear();
        for (port, (buffer, output)) in self.right_buffers.iter_mut().zip(outputs).enumerate() {
            buffer.clear();
            buffer.resize(output.len(), 0.0);
            self.right.push(RightPtr {
                port: u16::try_from(port).expect("port index fits in u16"),
                output: true,
                ptr: buffer.as_mut_ptr(),
                stereo: true,
                opened: false,
            });
        }
        let mask = connected
            .iter()
            .enumerate()
            .fold(0u64, |mask, (i, &c)| if c { mask | (1 << i) } else { mask });
        Whole {
            runner: self,
            connected: mask,
            frames,
            buffers: PhantomData,
        }
    }

    /// [`run_bundles_with_normals`] through this runner's tables. While
    /// the layouts stay the same, the bundle table is rewritten in place.
    #[expect(
        clippy::too_many_arguments,
        reason = "a test helper that mirrors the engine's buffers one to one"
    )]
    pub fn run_bundles_with_normals(
        &mut self,
        module: &mut dyn Module,
        ctx: &ProcessContext<'_>,
        input_layout: &BundleLayout,
        inputs: &[&[f32]],
        connected: &[bool],
        normals: &[&[f32]],
        output_layout: &BundleLayout,
        outputs: &mut [&mut [f32]],
    ) {
        assert!(normals.iter().all(|buffer| buffer.len() == ctx.frames));
        assert!(inputs.iter().all(|buffer| buffer.len() == ctx.frames));
        assert!(outputs.iter().all(|buffer| buffer.len() == ctx.frames));
        let outputs = outputs.iter_mut().map(|buffer| &mut **buffer);
        let whole = Bundled {
            input_layout,
            inputs,
            connected,
            normals,
            output_layout,
        };
        self.run_bundles_at(module, ctx, 0, &whole, outputs);
    }

    /// Like [`Runner::run_bundles_with_normals`], over frames `offset` to
    /// `offset + ctx.frames` of whole buffers, as
    /// [`Runner::whole`] does. The caller then needs no list
    /// of slices for each block.
    ///
    /// Every buffer must hold at least `offset + ctx.frames` frames.
    pub fn run_bundles_at<'o>(
        &mut self,
        module: &mut dyn Module,
        ctx: &ProcessContext<'_>,
        offset: usize,
        whole: &Bundled<'_, impl AsRef<[f32]>>,
        outputs: impl Iterator<Item = &'o mut [f32]>,
    ) {
        let &Bundled {
            input_layout,
            inputs,
            connected,
            normals,
            output_layout,
        } = whole;
        let end = offset + ctx.frames;
        assert_eq!(normals.len(), input_layout.ports());
        assert!(normals.iter().all(|buffer| buffer.as_ref().len() >= end));
        assert_eq!(inputs.len(), input_layout.channels());
        assert_eq!(connected.len(), input_layout.ports());
        assert!(inputs.iter().all(|buffer| buffer.len() >= end));
        self.inputs.clear();
        self.inputs.extend(inputs.iter().map(|buffer| buffer.as_ptr()));
        self.outputs.clear();
        self.outputs.extend(outputs.map(|buffer| {
            assert!(buffer.len() >= end);
            buffer.as_mut_ptr()
        }));
        assert_eq!(self.outputs.len(), output_layout.channels());
        let ports = input_layout.ports() + output_layout.ports();
        let widths = (0..input_layout.ports())
            .map(|port| input_layout.width(port))
            .chain((0..output_layout.ports()).map(|port| output_layout.width(port)));
        let same = self.bundles.len() == ports
            && self
                .bundles
                .iter()
                .zip(widths)
                .all(|(bundle, width)| bundle.width == width);
        if !same {
            self.bundles.clear();
            for layout in [input_layout, output_layout] {
                for port in 0..layout.ports() {
                    let width = layout.width(port);
                    self.bundles.push(BundlePort {
                        width,
                        channels: vec![core::ptr::null_mut(); width.voices * width.sides].into_boxed_slice(),
                        normal: core::ptr::null(),
                    });
                }
            }
        }
        self.right.clear();
        for (layout, output, start) in [(input_layout, false, 0), (output_layout, true, input_layout.ports())] {
            // Where each port's extra channels start in the flat buffer
            // list, as `BundleLayout::index` counts, in one pass.
            let mut extra = layout.ports();
            for port in 0..layout.ports() {
                let width = layout.width(port);
                let bundle = &mut self.bundles[start + port];
                for voice in 0..width.voices {
                    for side in 0..width.sides {
                        let channel = voice * width.sides + side;
                        let index = if channel == 0 { port } else { extra + channel - 1 };
                        let ptr = if output {
                            self.outputs[index]
                        } else {
                            self.inputs[index] as *mut f32
                        };
                        bundle.channels[voice * width.sides + side] = ptr;
                        if voice == 0 && side == 1 {
                            self.right.push(RightPtr {
                                port: port as u16,
                                output,
                                ptr,
                                stereo: true,
                                opened: false,
                            });
                        }
                    }
                }
                extra += width.voices * width.sides - 1;
                bundle.normal = if output {
                    bundle.channels[0] as *const f32
                } else {
                    normals
                        .get(port)
                        .expect("each input has a normal buffer")
                        .as_ref()
                        .as_ptr()
                };
            }
        }
        let mask = connected
            .iter()
            .enumerate()
            .fold(0, |mask, (i, &connected)| mask | if connected { 1 << i } else { 0 });
        // SAFETY: each buffer holds at least `offset + frames` floats,
        // checked above. Shared inputs outlive the
        // call; mutable output slices prove that all outputs are distinct
        // from each other and the inputs. Every pointer in the tables was
        // written above from this call's buffers, so metadata only names
        // these same validated buffers.
        let mut io = unsafe {
            PortIo::new(
                &self.inputs[..input_layout.ports()],
                &self.outputs[..output_layout.ports()],
                &[],
                &self.right,
                &self.bundles,
                mask,
                offset,
                ctx.frames,
            )
            .with_data(ctx.data)
        };
        module.process(ctx, &mut io);
    }
}

/// Like [`run_with_transport`], with the channel supplied to the module.
#[expect(
    clippy::too_many_arguments,
    reason = "a test helper that mirrors the engine's buffers one to one"
)]
pub fn run_with_transport_and_channel(
    module: &mut dyn Module,
    sample_rate: f32,
    transport: TransportInfo,
    inputs: &[&[f32]],
    connected: &[bool],
    outputs: &mut [&mut [f32]],
    midi: &[MidiEvent],
    channel: usize,
) {
    let frames = outputs
        .first()
        .map(|o| o.len())
        .or_else(|| inputs.first().map(|i| i.len()))
        .unwrap_or(0);
    let ctx = ProcessContext::new(sample_rate, frames, midi)
        .with_transport(transport)
        .with_channel(channel);
    run_with_context(module, &ctx, inputs, connected, outputs);
}

/// Runs `module.process` once with the given context, so a test can pick
/// the voice, the voice count, and the channel as well as the transport
/// (`ProcessContext::with_voice`, `ProcessContext::with_channel`). For a
/// module with no `Voices` port, like [`run_with_transport_and_channel`].
///
/// Every input and output slice must have `ctx`'s frame count.
pub fn run_with_context(
    module: &mut dyn Module,
    ctx: &ProcessContext<'_>,
    inputs: &[&[f32]],
    connected: &[bool],
    outputs: &mut [&mut [f32]],
) {
    Runner::default().run_with_context(module, ctx, inputs, connected, outputs);
}

/// Like [`run`], with parameter assignments: each entry is a parameter
/// index and its per-frame values, as the engine passes a modulated
/// parameter. A test can feed what an assignment sends, or, to test a
/// module's defences, a value the engine never sends, such as NaN.
///
/// Every input, output, and assigned slice must have the same length.
/// The frame count is the first output's length, else the first
/// input's, else the first assignment's. Each output has its own right
/// buffer, as in [`run_with_context`], so a stereo module runs too.
pub fn run_assigned(
    module: &mut dyn Module,
    sample_rate: f32,
    inputs: &[&[f32]],
    connected: &[bool],
    outputs: &mut [&mut [f32]],
    assigned: &[(usize, &[f32])],
) {
    let frames = outputs
        .first()
        .map(|o| o.len())
        .or_else(|| inputs.first().map(|i| i.len()))
        .or_else(|| assigned.first().map(|(_, values)| values.len()))
        .unwrap_or(0);
    let ctx = ProcessContext::new(sample_rate, frames, &[]);
    run_assigned_with_context(module, &ctx, inputs, connected, outputs, assigned);
}

/// Like [`run_assigned`], with the given context, so a test can give
/// the transport as well as parameter assignments
/// (`ProcessContext::with_transport`).
///
/// Every input, output, and assigned slice must have `ctx`'s frame count.
pub fn run_assigned_with_context(
    module: &mut dyn Module,
    ctx: &ProcessContext<'_>,
    inputs: &[&[f32]],
    connected: &[bool],
    outputs: &mut [&mut [f32]],
    assigned: &[(usize, &[f32])],
) {
    let frames = ctx.frames;
    assert!(inputs.iter().all(|i| i.len() == frames));
    assert!(outputs.iter().all(|o| o.len() == frames));
    assert!(assigned.iter().all(|(_, values)| values.len() == frames));
    let input_ptrs: Vec<*const f32> = inputs.iter().map(|i| i.as_ptr()).collect();
    let output_ptrs: Vec<*mut f32> = outputs.iter_mut().map(|o| o.as_mut_ptr()).collect();
    let mut right_buffers = vec![vec![0.0; frames]; outputs.len()];
    let right_ptrs: Vec<RightPtr> = right_buffers
        .iter_mut()
        .enumerate()
        .map(|(port, buffer)| RightPtr {
            port: u16::try_from(port).expect("port index fits in u16"),
            output: true,
            ptr: buffer.as_mut_ptr(),
            stereo: true,
            opened: false,
        })
        .collect();
    let param_ptrs: Vec<(u16, *const f32)> = assigned
        .iter()
        .map(|(index, values)| {
            (
                u16::try_from(*index).expect("parameter index fits in u16"),
                values.as_ptr(),
            )
        })
        .collect();
    let mask = connected
        .iter()
        .enumerate()
        .fold(0u64, |mask, (i, &c)| if c { mask | (1 << i) } else { mask });
    // SAFETY: the pointers come from distinct slices of length `frames`
    // that outlive this call; `&mut [&mut [f32]]` guarantees outputs are
    // unique and cannot alias the shared input or parameter slices. The
    // separate right buffers are also distinct and outlive the call.
    let mut io = unsafe {
        PortIo::new(
            &input_ptrs,
            &output_ptrs,
            &param_ptrs,
            &right_ptrs,
            &[],
            mask,
            0,
            frames,
        )
    };
    module.process(ctx, &mut io);
}
