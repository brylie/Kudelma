//! The module API (FR-SDK-01).
//!
//! Built-in and third-party modules implement the same trait. A module only
//! processes samples. Its ports, parameters, and metadata live in a static
//! [`ModuleDescriptor`](crate::ModuleDescriptor).

use crate::midi::MidiEvent;
use crate::transport::TransportInfo;
use std::any::Any;
use std::marker::PhantomData;

/// Gives every module an [`Any`] view of itself, so
/// [`Module::copy_state_from`] can check the other module's type. A blanket
/// implementation covers every type, so no module writes it.
pub trait AsAny {
    /// This value as [`Any`]. Call it on a `&dyn Module`, not on a
    /// `Box<dyn Module>`: on the box it returns the box itself.
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any> AsAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Which voices of a note source hold a note ([`Module::held_notes`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeldNotes {
    /// One bit for each voice that holds a note, the first voice's lowest.
    pub voices: u16,
    /// Whether any voice has had a note.
    pub played: bool,
}

/// A DSP module instance.
///
/// Rules for `process` (NFR-RT-01): no allocation, no locks, no system calls,
/// no blocking. The engine may call `process` with any number of frames from
/// 1 to the configured maximum block size. Inside feedback loops it is called
/// one frame at a time (ADR-0002), so results must not depend on how frames
/// are grouped into calls.
pub trait Module: Send + AsAny {
    /// Processes `io.frames()` frames.
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>);

    /// Sets a parameter by index. Values are already clamped to the range in
    /// the descriptor. Called on the audio thread, so it must be cheap.
    fn set_param(&mut self, index: usize, value: f32) {
        let _ = (index, value);
    }

    /// The value parameter `index` has right now, in the parameter's units,
    /// while the module is still gliding toward the value from
    /// [`Module::set_param`]. `None` when it is not gliding, or when the
    /// module does not smooth that parameter.
    ///
    /// When the first assignment on a smoothed parameter is added, the
    /// engine starts its own glide from this value, so the sound does not
    /// step to the target (modulation spec, rule 9). Called on the audio
    /// thread, so the rules for `process` apply.
    ///
    /// A whole-number parameter reports no glide. The module fades on its own
    /// smoother and reads the fill only for the state it wants. A fill started
    /// part-way would round to the old state and reverse the fade.
    fn param_glide(&self, index: usize) -> Option<f32> {
        let _ = index;
        None
    }

    /// Clears internal state (envelopes, filter memory, oscillator phase)
    /// and snaps parameter smoothing to its targets. The `Controller` calls
    /// it once after a new module's first values are set, so the module
    /// starts at them with no glide (live patching spec, rule 7).
    /// The engine can also call it on the audio thread. The same rules as
    /// for [`Module::process`] apply.
    fn reset(&mut self) {}

    /// Plays `note` once and at once, for a player who draws or moves it in an
    /// editor, also while the transport is stopped. The module ends it by
    /// itself after a short time, so no second message can go missing. Only a
    /// module with notes for its data does something here. Called on the audio
    /// thread, so the rules for [`Module::process`] apply.
    fn hear(&mut self, note: crate::Note) {
        let _ = note;
    }

    /// Takes the running state of `other`, a module of the same type, so
    /// this one continues exactly where `other` is: filter memory, phase,
    /// envelope stage, parameter smoothing, and buffers. Returns `true` if
    /// it did, and `false` when `other` is another type or the module has
    /// no state to copy (the default). The engine calls it when a module
    /// turns stereo, so the new right-side copy joins the running left one
    /// (ADR-0022, stereo spec rules 25 to 27).
    ///
    /// It runs on the audio thread, so the rules for `process` apply: no
    /// allocation, no locks. Copy buffers into the ones this module already
    /// has; both were built with the same `ModuleConfig`. A module with a
    /// random generator copies everything else and starts its generator
    /// again from its seed, as `reset` does (rule 27). For a module whose
    /// fields are all plain values, [`copy_state`] does the work.
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let _ = other;
        false
    }

    /// Writes the module's display values, one per name in its
    /// descriptor's `displays`, for lights on its panel (ADR-0013). The
    /// engine calls it once after each block, on the audio thread, so the
    /// rules for `process` apply. Display values never change the audio.
    fn displays(&self, values: &mut [f32]) {
        let _ = values;
    }

    /// The level of each frame of the last [`Module::process`] call, for the
    /// instance of an audio output module
    /// ([`ModuleRole::AudioOutput`](crate::ModuleRole::AudioOutput)). The
    /// engine multiplies what the module plays by it before the output
    /// safety stage. Frames it has no level for play at full level.
    fn output_level(&self) -> &[f32] {
        &[]
    }

    /// Gives `sink` the points of the module's own state made since the
    /// last call, oldest first, for an XY scope bound to its state
    /// (`docs/design/telemetry.md`, State probes). A module keeps them in a
    /// [`StateRing`](crate::StateRing) and drains it here. The engine calls
    /// it after each block, on the audio thread, only while a state probe
    /// watches the module, so the rules for `process` apply. It reads the
    /// points only: it never changes what the module plays.
    fn state_points(&mut self, sink: &mut crate::StateSink<'_>) {
        let _ = sink;
    }

    /// Which of its voices hold a note now, for a module that gives notes
    /// their voices ([`ModuleRole::Notes`](crate::ModuleRole::Notes)). A
    /// face after it that names notes leaves out a voice with none
    /// (telemetry.md, Voice values). Every such module answers, and a debug
    /// build checks it. `None` for any other. The rules for `process` apply.
    fn held_notes(&self) -> Option<HeldNotes> {
        None
    }

    /// A number that changes whenever [`Module::readout`] would write
    /// something else, for a module whose face reads a read-out
    /// (telemetry.md, Module read-outs). The engine copies the read-out
    /// only when it changes. The rules for `process` apply.
    fn readout_version(&self) -> u32 {
        0
    }

    /// Writes the module's read-out, as many words as its face names. The
    /// engine calls it after a block in which
    /// [`Module::readout_version`] changed, on the audio thread, so the
    /// rules for `process` apply. A read-out never changes the audio.
    fn readout(&self, words: &mut [u32]) {
        let _ = words;
    }

    /// Only for the Transport module ([`TRANSPORT_MODULE`](crate::TRANSPORT_MODULE)):
    /// the transport changes to make before the next block. The engine
    /// calls it before every block, on the audio thread, so the rules for
    /// `process` apply. `grid` is true when the block starts on the
    /// transport grid ([`TRANSPORT_GRID`](crate::TRANSPORT_GRID)): changes
    /// found on the `run` and `reset` inputs must wait for it (rule 11).
    /// Changes from parameters need not wait: they arrive at buffer starts.
    /// `run_cable` is true when the `run` input has a cable, so the module
    /// knows it before its first `process` call.
    fn transport_request(&mut self, grid: bool, run_cable: bool) -> crate::TransportRequest {
        let _ = (grid, run_cable);
        crate::TransportRequest::default()
    }

    /// Only for a Scene ([`ModuleRole::Scene`](crate::ModuleRole::Scene)):
    /// the part of the module that says when the engine sets the controls of
    /// other modules (`docs/design/scene.md`, In the engine).
    fn scene(&mut self) -> Option<&mut dyn crate::SceneDriver> {
        None
    }
}

/// Copies `other` into `this` when it is a `T`, for
/// [`Module::copy_state_from`]. Returns whether it did.
///
/// Use it only for a module whose `Clone::clone_from` does not allocate:
/// one whose fields are plain values, arrays, and smoothers, with no `Vec`
/// or `Box`. The `no_alloc` tests check every built-in module.
pub fn copy_state<T: Module + Clone + 'static>(this: &mut T, other: &dyn Module) -> bool {
    match other.as_any().downcast_ref::<T>() {
        Some(other) => {
            this.clone_from(other);
            true
        }
        None => false,
    }
}

/// Information about the current call to [`Module::process`].
pub struct ProcessContext<'a> {
    /// Sample rate in Hz.
    pub sample_rate: f32,
    pub(crate) midi: &'a [MidiEvent],
    pub(crate) midi_config: Option<&'a crate::MidiConfigTimeline>,
    /// Frame index (relative to the buffer the events were stamped against)
    /// of the first frame in this call.
    pub(crate) midi_base: usize,
    pub(crate) frames: usize,
    pub(crate) transport: TransportInfo,
    /// 0 for a module that runs as one, or for its left copy; 1 for its
    /// right copy (ADR-0020).
    pub(crate) channel: u8,
    pub(crate) voice: u8,
    pub(crate) voices: u8,
    pub(crate) audio_input: &'a [crate::audio_input::InputFrame],
    pub(crate) input_channels: usize,
    /// Data the isolation helpers give the module under test.
    pub(crate) data: &'a [crate::SlotData],
    /// The patch's active scale for each frame of this call, as the Scale
    /// and tuning module's `scale` output holds it: a phase, scale
    /// `floor(value × N)` of N (`ScaleTables::index`). Empty for a module that
    /// does not follow the patch scale, which then reads the first scale.
    pub(crate) active_scale: &'a [f32],
    /// The patch's tuning and scales (scale-and-tuning.md).
    pub(crate) scale_tables: &'a crate::ScaleTables,
}

impl<'a> ProcessContext<'a> {
    /// Uses the engine-owned MIDI configuration timeline.
    pub fn with_midi_config(mut self, config: &'a crate::MidiConfigTimeline) -> Self {
        self.midi_config = Some(config);
        self
    }

    /// Configuration at a sample relative to this process call.
    pub fn midi_config(&self, input: u16, frame: usize) -> crate::MidiInputConfig {
        self.midi_config.map_or_else(crate::MidiInputConfig::default, |config| {
            config.input_at(input, self.midi_base + frame)
        })
    }

    /// Configuration through an event index from [`Self::midi_indexed`].
    /// `None` reads the configuration before this call's first event.
    pub fn midi_config_at_event(&self, input: u16, event: Option<usize>) -> crate::MidiInputConfig {
        self.midi_config
            .map_or_else(crate::MidiInputConfig::default, |config| match event {
                Some(event) => config.input_at_event(input, event),
                None => config.input_before_frame(input, self.midi_base),
            })
    }

    /// Creates a context. Mainly useful for testing modules in isolation.
    /// The transport is stopped at position 0, at 120 BPM, in 4/4.
    pub fn new(sample_rate: f32, frames: usize, midi: &'a [MidiEvent]) -> Self {
        Self {
            sample_rate,
            midi,
            midi_config: None,
            midi_base: 0,
            frames,
            transport: TransportInfo::default(),
            channel: 0,
            voice: 0,
            voices: 1,
            audio_input: &[],
            input_channels: 0,
            data: &[],
            active_scale: &[],
            scale_tables: &crate::ScaleTables::DEFAULT,
        }
    }

    /// Gives the module under test the patch's tables and the active scale
    /// for each frame, for testing modules in isolation.
    pub fn with_scale(mut self, tables: &'a crate::ScaleTables, active: &'a [f32]) -> Self {
        self.scale_tables = tables;
        self.active_scale = active;
        self
    }

    /// The patch tuning. Every module uses it, including one set to its own
    /// scale (scale-and-tuning.md, Scale awareness).
    #[inline]
    pub fn tuning(&self) -> &'a crate::scale::Tuning {
        &self.scale_tables.tuning
    }

    /// The patch's active scale at frame `i` of this call, over the patch
    /// tuning. A module follows it when its `scale` setting is Patch: the
    /// compiler then runs it after the Scale and Tuning module, so a key
    /// change reaches it on the trigger's sample (the follow edge). Any
    /// other module reads the first scale.
    #[inline]
    pub fn scale_at(&self, i: usize) -> crate::ScaleView<'a> {
        let value = self.active_scale.get(i).copied().unwrap_or(0.0);
        self.scale_tables.view(self.scale_tables.index(value))
    }

    /// A module's own scale over the patch tuning: what a module set to Own
    /// reads.
    #[inline]
    pub fn own_scale(&self, scale: &'a crate::scale::Scale) -> crate::ScaleView<'a> {
        crate::ScaleView {
            tuning: &self.scale_tables.tuning,
            scale,
        }
    }

    /// Every stored scale of the patch, for the Scale and Tuning module
    /// itself.
    #[inline]
    pub fn scale_tables(&self) -> &'a crate::ScaleTables {
        self.scale_tables
    }

    /// Sets which channel this call runs, for testing modules in isolation.
    /// Values above 1 count as 1.
    pub fn with_channel(mut self, channel: usize) -> Self {
        self.channel = u8::from(channel > 0);
        self
    }

    /// Which copy of the module this call runs: 0 for a module that runs as
    /// one, or for its left copy, and 1 for its right copy. The engine runs
    /// a module as two copies when stereo reaches one of its `PerChannel`
    /// inputs (ADR-0020). A module with a seed must mix this into the seed,
    /// so its two copies do not give the same values (stereo spec, rule 15).
    pub fn channel(&self) -> usize {
        usize::from(self.channel)
    }

    /// One-based voice index; the original instance is voice 1.
    pub fn voice(&self) -> usize {
        usize::from(self.voice) + 1
    }

    /// Number of voices processed by this module's copies.
    pub fn voice_count(&self) -> usize {
        usize::from(self.voices)
    }

    /// Sets the one-based voice index and count for isolation tests.
    pub fn with_voice(mut self, voice: usize, voices: usize) -> Self {
        self.voices = voices.clamp(1, 16) as u8;
        self.voice = voice.clamp(1, usize::from(self.voices)) as u8 - 1;
        self
    }

    /// The input frames for this call and the number of device channels.
    /// An absent or unavailable stream returns an empty slice and zero.
    pub fn audio_input(&self) -> (&[crate::audio_input::InputFrame], usize) {
        (self.audio_input, self.input_channels)
    }

    /// Gives the module under test its data, one value per data slot, for
    /// testing modules in isolation.
    pub fn with_data(mut self, data: &'a [crate::SlotData]) -> Self {
        self.data = data;
        self
    }

    /// Replaces the transport, for testing modules in isolation.
    pub fn with_transport(mut self, transport: TransportInfo) -> Self {
        self.transport = transport;
        self
    }

    /// The patch transport for this call (ADR-0015). Inside a feedback loop
    /// each call is one frame, and this describes that frame.
    pub fn transport(&self) -> &TransportInfo {
        &self.transport
    }

    /// MIDI events that fall inside this call, as `(frame, event)`, where
    /// `frame` is relative to the first frame of this call.
    pub fn midi(&self) -> impl Iterator<Item = (usize, &MidiEvent)> + '_ {
        self.midi_indexed().map(|(frame, _, event)| (frame, event))
    }

    /// Events for this call with their relative frame and stable index in the buffer.
    /// Pass the index to [`Self::midi_config_at_event`] to preserve same-frame ordering.
    pub fn midi_indexed(&self) -> impl Iterator<Item = (usize, usize, &MidiEvent)> + '_ {
        let start = self.midi_base;
        let end = start + self.frames;
        self.midi.iter().enumerate().filter_map(move |(index, event)| {
            let frame = event.frame as usize;
            (frame >= start && frame < end).then(|| (frame - start, index, event))
        })
    }
}

/// The right-hand buffer of a `Stereo` port. The left-hand buffer is the
/// port's usual pointer.
#[derive(Clone, Copy)]
pub(crate) struct RightPtr {
    pub port: u16,
    pub output: bool,
    pub ptr: *mut f32,
    /// True while a stereo cable reaches the input now. False while the
    /// right side only fades to the left after a mono cable took the stereo
    /// one's place (live-patching.md, rule 9). Always true on an output.
    pub stereo: bool,
    /// True on an input whose cable is stereo only because a control opened
    /// it (ADR-0114). Always false on an output.
    pub opened: bool,
}

/// Access to a module's input and output buffers for one call.
///
/// Inputs are read-only. An unconnected input reads its port's default
/// ([`PortDefault`](crate::PortDefault)): zeros unless the descriptor says
/// otherwise. Use [`PortIo::is_connected`] to choose a fallback (for example
/// a parameter value) when an input has no cable.
pub struct PortIo<'a> {
    inputs: &'a [*const f32],
    outputs: &'a [*mut f32],
    /// Modulated parameters for this call: parameter index and the start of
    /// its per-sample buffer. Empty when nothing on this module is modulated.
    params: &'a [(u16, *const f32)],
    /// Right-hand buffers of `Stereo` ports. A `Stereo` input missing here
    /// reads its left buffer on both sides. Each input's entry says whether
    /// a stereo cable reaches it now ([`RightPtr::stereo`]), as `connected`
    /// says whether any cable does; [`PortIo::is_stereo_input`] reads it.
    right: &'a [RightPtr],
    bundles: &'a [BundlePort],
    connected: u64,
    defaulted: u64,
    /// Where a source writes its newest voice ([`PortIo::set_newest`]). Null
    /// when nothing follows it.
    newest: *mut f32,
    /// Outputs nothing reads ([`PortIo::is_read`]).
    unread: u64,
    /// The module's data, one value per data slot of its descriptor. The
    /// engine owns it. Empty when the module has none.
    data: &'a [crate::SlotData],
    offset: usize,
    frames: usize,
    _marker: PhantomData<&'a mut f32>,
}

/// One bundle-aware port, indexed directly by input then output port number.
/// Channels are contiguous in voice-then-side order, prepared off the audio thread.
#[derive(Debug)]
pub(crate) struct BundlePort {
    pub width: crate::Width,
    pub channels: Box<[*mut f32]>,
    pub normal: *const f32,
}

impl<'a> PortIo<'a> {
    /// # Safety
    ///
    /// Every pointer must be valid for reads (inputs) or writes (outputs) of
    /// `offset + frames` floats for `'a`. No output may alias any input or
    /// any other output. Each parameter pointer, if any, must be readable for
    /// the same range. Each right-hand pointer must be readable (inputs) or
    /// writable (outputs) for the same range, and a right-hand output must
    /// not alias any other buffer. Bundle entries obey the same bounds and
    /// read/write rules; different output channels must name distinct buffers.
    /// Entries may also name their port's ordinary primary/right buffer.
    /// The bundle table must be empty or contain every input followed by every
    /// output. Each port's channel table has width.voices * width.sides entries,
    /// in voice-then-side order.
    #[expect(
        clippy::too_many_arguments,
        reason = "one raw pointer table per kind of port; a struct would only rename them at the one call site"
    )]
    pub(crate) unsafe fn new(
        inputs: &'a [*const f32],
        outputs: &'a [*mut f32],
        params: &'a [(u16, *const f32)],
        right: &'a [RightPtr],
        bundles: &'a [BundlePort],
        connected: u64,
        offset: usize,
        frames: usize,
    ) -> Self {
        Self {
            inputs,
            outputs,
            params,
            right,
            bundles,
            connected,
            defaulted: !connected,
            unread: 0,
            newest: std::ptr::null_mut(),
            data: &[],
            offset,
            frames,
            _marker: PhantomData,
        }
    }

    /// True when this copy reads the input's default: no cable, or no voice
    /// on a narrower cable. `is_connected` continues to report the cable itself.
    /// OwnPhase modules use this to run their own phase for padded voices.
    pub fn uses_default(&self, index: usize) -> bool {
        self.defaulted & (1 << index) != 0
    }

    /// Supplies the compiler's per-copy default mask.
    pub(crate) fn with_defaults(mut self, defaulted: u64) -> Self {
        self.defaulted = defaulted;
        self
    }

    /// Supplies the compiler's mask of outputs nothing reads.
    pub(crate) fn with_unread(mut self, unread: u64) -> Self {
        self.unread = unread;
        self
    }

    /// Supplies the buffer for the newest voice, or null.
    pub(crate) fn with_newest(mut self, newest: *mut f32) -> Self {
        self.newest = newest;
        self
    }

    /// Forgets the newest voice of each frame, so a source that does not name
    /// it shows in the tests ([`Self::names_newest`]).
    pub(crate) fn forget_newest(&mut self) {
        for frame in 0..self.frames {
            if !self.newest.is_null() {
                // SAFETY: as in `set_newest`.
                unsafe { *self.newest.add(self.offset + frame) = f32::NAN };
            }
        }
    }

    /// True when nothing follows the newest voice, or every frame names it.
    pub(crate) fn names_newest(&self) -> bool {
        self.newest.is_null()
            || (0..self.frames).all(|frame| {
                // SAFETY: as in `set_newest`, for a read.
                unsafe { !(*self.newest.add(self.offset + frame)).is_nan() }
            })
    }

    /// Says which voice has the newest note on `frame`, for a module that
    /// runs as one on a source's notes. Every source of voices calls it for
    /// each frame, beside the voices it writes.
    #[inline]
    pub fn set_newest(&mut self, frame: usize, voice: usize) {
        assert!(frame < self.frames, "frame out of range");
        if !self.newest.is_null() {
            // SAFETY: the compiler gives the source a buffer of its own of
            // `max_block` floats, `offset + frames` stays inside it, and
            // nothing reads it while the source runs.
            unsafe { *self.newest.add(self.offset + frame) = voice as f32 };
        }
    }

    /// False when nothing reads output `index`: no cable, no assignment, and
    /// no meter or scope. A module whose outputs each cost real work may then
    /// skip it.
    ///
    /// The last frame of the call must still hold the right value, as a patch
    /// change reads it to start a new feedback delay (live patching spec, rule
    /// 5). State must move as if the output were read. Debug builds fill the
    /// other frames with NaN, so a reader the compiler missed shows in the
    /// tests.
    #[inline]
    pub fn is_read(&self, index: usize) -> bool {
        index >= 64 || self.unread & (1 << index) == 0
    }

    /// Fills each unread output with NaN, except its last frame
    /// ([`PortIo::is_read`]).
    pub(crate) fn spoil_unread(&mut self) {
        for index in 0..self.outputs.len() {
            if !self.is_read(index)
                && let Some((_, skipped)) = self.output(index).split_last_mut()
            {
                skipped.fill(f32::NAN);
            }
        }
    }

    /// Lends the module its data for this call.
    pub(crate) fn with_data(mut self, data: &'a [crate::SlotData]) -> Self {
        self.data = data;
        self
    }

    /// The audio in data slot `index`, or `None` while the slot is at its
    /// default, which plays as silence. Index a slot with a constant from
    /// [`ModuleDescriptor::data_index`](crate::ModuleDescriptor::data_index).
    ///
    /// The buffer is lent for this call only: a module never keeps it, and it
    /// never changes while the module runs (module-data.md, Reaching the
    /// audio thread).
    #[inline]
    pub fn buffer(&self, index: usize) -> Option<&'a crate::Buffer> {
        self.data.get(index)?.buffer().map(|buffer| &**buffer)
    }

    /// The wavetable in data slot `index`, with its levels, lent as
    /// [`Self::buffer`] is. `None` while a slot plays nothing: its built-in
    /// table's levels are not built yet (`docs/design/wavetables.md`).
    #[inline]
    pub fn wavetable(&self, index: usize) -> Option<kudelma_dsp::wavetable::reader::TableView<'a>> {
        match self.data.get(index)? {
            crate::SlotData::Wavetable(table) => table.view(),
            _ => None,
        }
    }

    /// The curve in data slot `index`, lent as [`Self::buffer`] is. A slot at
    /// its default gives that default.
    #[inline]
    pub fn curve(&self, index: usize) -> &'a crate::Curve {
        static STRAIGHT: crate::Curve = crate::Curve::straight();
        match self.data.get(index) {
            Some(crate::SlotData::Curve(curve)) => curve,
            _ => &STRAIGHT,
        }
    }

    /// The pattern in data slot `index`, lent as [`Self::buffer`] is. A slot at
    /// its default gives that default.
    #[inline]
    pub fn pattern(&self, index: usize) -> &'a crate::Pattern {
        static EMPTY: crate::Pattern = crate::Pattern::empty();
        match self.data.get(index) {
            Some(crate::SlotData::Pattern(pattern)) => pattern,
            _ => &EMPTY,
        }
    }

    /// The notes in data slot `index`, lent as [`Self::buffer`] is. A slot at
    /// its default has none.
    #[inline]
    pub fn notes(&self, index: usize) -> &'a crate::Notes {
        static EMPTY: crate::Notes = crate::Notes::empty();
        match self.data.get(index) {
            Some(crate::SlotData::Notes(notes)) => notes,
            _ => &EMPTY,
        }
    }

    /// Width of a bundle input. An unconnected input has one mono default voice.
    #[inline]
    pub fn input_width(&self, port: usize) -> crate::Width {
        self.bundle_width(port, false)
    }

    /// Authoritative output capacity, including the source's structural voice count.
    #[inline]
    pub fn output_width(&self, port: usize) -> crate::Width {
        self.bundle_width(port, true)
    }

    /// Reads one zero-based voice and side from a bundle input.
    ///
    /// Mono cables feed every voice. A voice past a wider cable's last voice
    /// reads the port's normal. Voice indices are zero-based and below 16;
    /// mono sides share one buffer.
    #[inline]
    pub fn voice_input(&self, port: usize, voice: usize, side: usize) -> &'a [f32] {
        let width = self.input_width(port);
        assert!(voice < 16 && side < 2, "bundle input index out of range");
        let ptr = self.bundles.get(port).map_or(self.inputs[port], |entry| {
            if width.voices > 1 && voice >= width.voices {
                entry.normal
            } else {
                let voice = if width.voices == 1 { 0 } else { voice };
                entry.channels[voice * width.sides + side.min(width.sides - 1)] as *const f32
            }
        });
        // SAFETY: compiler and isolation callers provide readable bundle buffers
        // for offset + frames, with the same lifetime as every ordinary input.
        unsafe { std::slice::from_raw_parts(ptr.add(self.offset), self.frames) }
    }

    /// Writes one zero-based voice and side. Indices must be inside output width.
    #[inline]
    pub fn voice_output(&mut self, port: usize, voice: usize, side: usize) -> &mut [f32] {
        let width = self.output_width(port);
        assert!(
            voice < width.voices && side < width.sides,
            "bundle output index out of range"
        );
        let ptr = self
            .bundles
            .get(self.inputs.len() + port)
            .map_or(self.outputs[port], |entry| entry.channels[voice * width.sides + side]);
        // SAFETY: outputs are distinct writable buffers. Borrowing self mutably
        // prevents any other output accessor from aliasing this returned slice.
        unsafe { std::slice::from_raw_parts_mut(ptr.add(self.offset), self.frames) }
    }

    /// Reads the compiler's per-port width without searching channel metadata.
    #[inline]
    fn bundle_width(&self, port: usize, output: bool) -> crate::Width {
        let index = port + if output { self.inputs.len() } else { 0 };
        self.bundles.get(index).map_or(crate::Width::MONO, |entry| entry.width)
    }

    /// Number of frames to process in this call.
    #[inline]
    pub fn frames(&self) -> usize {
        self.frames
    }

    /// Number of inputs.
    #[inline]
    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }

    /// Number of outputs.
    #[inline]
    pub fn output_count(&self) -> usize {
        self.outputs.len()
    }

    /// True when a cable is connected to input `index`.
    #[inline]
    pub fn is_connected(&self, index: usize) -> bool {
        index < 64 && self.connected & (1 << index) != 0
    }

    /// The per-sample values of a modulated parameter, one per frame of this
    /// call. `None` when the parameter has no assignment: use the value from
    /// [`Module::set_param`](crate::Module::set_param), which is constant for
    /// the block.
    ///
    /// Use each value for its frame only, in a local that falls back to the
    /// base. Do not store it in a field that `set_param` owns: the engine does
    /// not call `set_param` again when an assignment is removed, so the
    /// module would keep the last modulated value instead of the knob's.
    ///
    /// The slice does not borrow `self`, so it can be held across
    /// [`PortIo::split`].
    #[inline]
    pub fn modulated(&self, index: usize) -> Option<&'a [f32]> {
        let index = u16::try_from(index).ok()?;
        let ptr = self.params.iter().find(|(i, _)| *i == index)?.1;
        // SAFETY: guaranteed by the contract of `PortIo::new`.
        Some(unsafe { std::slice::from_raw_parts(ptr.add(self.offset), self.frames) })
    }

    /// Parameter `index` for this call, ready to read per frame with a
    /// fallback to the module's own value. See [`Param`].
    ///
    /// This is the usual way to read a parameter that can be modulated. It
    /// looks the parameter up once per call, and the result does not borrow
    /// `self`, so it can be held across [`PortIo::split`].
    #[inline]
    pub fn param(&self, index: usize) -> Param<'a> {
        Param {
            samples: self.modulated(index),
        }
    }

    /// The value of parameter `index` at `frame` within this call: the
    /// modulated value when the parameter has an assignment, otherwise
    /// `base`, the value the module keeps from
    /// [`Module::set_param`](crate::Module::set_param).
    ///
    /// It looks the parameter up on every call. In a loop over frames, call
    /// [`PortIo::param`] once before the loop instead. `frame` must be less
    /// than [`PortIo::frames`].
    #[inline]
    pub fn param_at_or(&self, index: usize, frame: usize, base: f32) -> f32 {
        self.param(index).at_or(frame, base)
    }

    /// Returns the first `I` inputs and the first `O` outputs at once.
    ///
    /// # Panics
    ///
    /// Panics if the module has fewer ports than requested. This is a
    /// programming error that tests catch, not a runtime condition.
    #[inline]
    pub fn split<const I: usize, const O: usize>(&mut self) -> ([&[f32]; I], [&mut [f32]; O]) {
        assert!(I <= self.inputs.len() && O <= self.outputs.len());
        let (offset, frames) = (self.offset, self.frames);
        let inputs = std::array::from_fn(|i| {
            // SAFETY: guaranteed by the contract of `PortIo::new`.
            unsafe { std::slice::from_raw_parts(self.inputs[i].add(offset), frames) }
        });
        let outputs = std::array::from_fn(|i| {
            // SAFETY: guaranteed by the contract of `PortIo::new`. Outputs are
            // distinct buffers, so the mutable slices do not overlap, and the
            // returned borrows are tied to `&mut self`.
            unsafe { std::slice::from_raw_parts_mut(self.outputs[i].add(offset), frames) }
        });
        (inputs, outputs)
    }

    /// One input buffer.
    #[inline]
    pub fn input(&self, index: usize) -> &[f32] {
        // SAFETY: guaranteed by the contract of `PortIo::new`.
        unsafe { std::slice::from_raw_parts(self.inputs[index].add(self.offset), self.frames) }
    }

    /// One output buffer.
    #[inline]
    pub fn output(&mut self, index: usize) -> &mut [f32] {
        // SAFETY: guaranteed by the contract of `PortIo::new`.
        unsafe { std::slice::from_raw_parts_mut(self.outputs[index].add(self.offset), self.frames) }
    }

    fn right_of(&self, index: usize, output: bool) -> Option<*mut f32> {
        let port = u16::try_from(index).ok()?;
        self.right
            .iter()
            .find(|right| right.port == port && right.output == output)
            .map(|right| right.ptr)
    }

    /// True when a stereo cable is plugged into `Stereo` input `index`, as
    /// [`is_connected`](Self::is_connected) says a cable is, so its two sides
    /// may differ. False for a mono cable, no cable, or any input that is not
    /// `Stereo`. A voice past a narrower bundle reads its default
    /// ([`uses_default`](Self::uses_default)). When a mono cable takes a
    /// stereo one's place, it is false from the first call of the new
    /// schedule, while the right side fades to the left over the cable fade
    /// (live-patching.md, rule 9). A module
    /// that treats the two widths differently, such as a pan that becomes a
    /// balance, reads it, and can glide over that same fade.
    #[inline]
    pub fn is_stereo_input(&self, index: usize) -> bool {
        let Ok(port) = u16::try_from(index) else {
            return false;
        };
        self.right
            .iter()
            .any(|right| right.port == port && !right.output && right.stereo)
    }

    /// True when the cable into `Stereo` input `index` comes from a source
    /// that is always stereo, so it brings an image of its own. False for a
    /// mono cable, and for one that is stereo only because a control opened
    /// an output (ADR-0114): with that control at its lowest it plays what the
    /// mono cable did, so a module whose level depends on the width keeps the
    /// level of a mono one on each side. [`is_stereo_input`](Self::is_stereo_input)
    /// says whether the two sides may differ at all.
    #[inline]
    pub fn has_image(&self, index: usize) -> bool {
        let Ok(port) = u16::try_from(index) else {
            return false;
        };
        self.right
            .iter()
            .any(|right| right.port == port && !right.output && right.stereo && !right.opened)
    }

    /// Both channels of a `Stereo` input, left then right. A mono cable or
    /// an unconnected input gives the same samples on both sides. On any
    /// other input this is the input twice.
    ///
    /// The slices do not borrow `self`, so they can be held while writing
    /// outputs.
    #[inline]
    pub fn stereo_input(&self, index: usize) -> [&'a [f32]; 2] {
        let (offset, frames) = (self.offset, self.frames);
        // SAFETY: guaranteed by the contract of `PortIo::new`. Inputs are
        // read-only for `'a` and never alias an output.
        let left = unsafe { std::slice::from_raw_parts(self.inputs[index].add(offset), frames) };
        let right = match self.right_of(index, false) {
            // SAFETY: as above.
            Some(ptr) => unsafe { std::slice::from_raw_parts(ptr.add(offset), frames) },
            None => left,
        };
        [left, right]
    }

    /// Both channels of a `Stereo` output, left then right.
    ///
    /// # Panics
    ///
    /// Panics if output `index` is not declared `Stereo`. This is a
    /// programming error that tests catch, not a runtime condition.
    #[inline]
    pub fn stereo_output(&mut self, index: usize) -> [&mut [f32]; 2] {
        let ([], [pair]) = self.split_outputs([], [index]);
        pair
    }

    /// Output `index`, declared `StereoWhen`: its left side, and its right one
    /// while the output is stereo (ADR-0114). With no right side the module
    /// plays as if the parameter that opens it were at its lowest, so the
    /// opening always starts where the right side does.
    #[inline]
    pub fn wide_output(&mut self, index: usize) -> (&mut [f32], Option<&mut [f32]>) {
        if self.right_of(index, true).is_some() {
            let [left, right] = self.stereo_output(index);
            (left, Some(right))
        } else {
            (self.output(index), None)
        }
    }

    /// Several outputs at once: the left buffer of each port in `mono`, and
    /// both channels of each port in `stereo`. Call it once above a frame loop.
    /// [`PortIo::output`] and [`PortIo::stereo_output`] each borrow `self`, so
    /// two of their results cannot be held together, and each call looks its
    /// buffers up again.
    ///
    /// ```ignore
    /// let ([gain], [[left, right]]) = io.split_outputs([Self::GAIN_OUT], [Self::OUT]);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a port is named twice, or a port in `stereo` is not declared
    /// `Stereo`. This is a programming error that tests catch, not a runtime
    /// condition.
    #[inline]
    #[expect(
        clippy::expect_used,
        reason = "a module that splits a port it never declared stereo is a bug its first test catches, like the assert above"
    )]
    pub fn split_outputs<const M: usize, const S: usize>(
        &mut self,
        mono: [usize; M],
        stereo: [usize; S],
    ) -> ([&mut [f32]; M], [[&mut [f32]; 2]; S]) {
        // A real check, not a debug one: two slices of one port would overlap,
        // and that would be undefined behaviour.
        let ports = || mono.iter().chain(&stereo);
        for (n, port) in ports().enumerate() {
            assert!(
                !ports().skip(n + 1).any(|other| other == port),
                "split_outputs was given port {port} twice"
            );
        }
        let (offset, frames) = (self.offset, self.frames);
        let slice = |ptr: *mut f32| {
            // SAFETY: guaranteed by the contract of `PortIo::new`. The ports
            // are distinct (checked above), outputs are distinct buffers, and a
            // right buffer is distinct from every other buffer, so no slices
            // overlap. The returned borrows are tied to `&mut self`.
            unsafe { std::slice::from_raw_parts_mut(ptr.add(offset), frames) }
        };
        let mono = mono.map(|port| slice(self.outputs[port]));
        let stereo = stereo.map(|port| {
            let left = self.outputs[port];
            let right = self
                .right_of(port, true)
                .expect("a stereo output needs a port declared Channels::Stereo");
            // The compiler's `right_ptrs` promise this. A compiler bug should
            // fail a test here, not alias silently.
            debug_assert_ne!(left, right, "the two sides of output {port} are one buffer");
            [slice(left), slice(right)]
        });
        (mono, stereo)
    }
}

/// One parameter of a module for one call to [`Module::process`], from
/// [`PortIo::param`].
///
/// It answers "what is this parameter at frame `i`?" with a fallback: the
/// modulated value when the parameter has an assignment, otherwise the base
/// value the module passes in. The module keeps its base in the fields that
/// [`Module::set_param`] owns and never writes a modulated value there, so
/// when an assignment is removed the parameter returns to the knob's value.
/// `docs/learn/modulation-without-cables.md` shows what goes wrong otherwise.
///
/// It is `Copy` and does not borrow the [`PortIo`], so it can be held across
/// [`PortIo::split`]. Reading it is one branch and one indexed load, the same
/// cost as matching on [`PortIo::modulated`] by hand.
///
/// ```
/// use kudelma_core::{Module, PortIo, ProcessContext};
///
/// /// Adds a fixed offset to its input. Parameter 0 is the offset.
/// struct Offset {
///     offset: f32,
/// }
///
/// impl Module for Offset {
///     fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
///         let offset = io.param(0);
///         let ([input], [out]) = io.split::<1, 1>();
///         for (i, (out, &x)) in out.iter_mut().zip(input).enumerate() {
///             *out = x + offset.at_or(i, self.offset);
///         }
///     }
///
///     fn set_param(&mut self, index: usize, value: f32) {
///         if index == 0 {
///             self.offset = value;
///         }
///     }
/// }
/// ```
/// The default has no modulation and always reads the base value.
#[derive(Clone, Copy, Debug, Default)]
pub struct Param<'a> {
    samples: Option<&'a [f32]>,
}

impl Param<'_> {
    /// The value at `frame`: the modulated value when the parameter has an
    /// assignment, otherwise `base`. `frame` must be less than
    /// [`PortIo::frames`].
    ///
    /// `base` is always evaluated, so a smoothed base keeps ticking while the
    /// parameter is modulated. Removing the assignment then continues the
    /// glide from where it is.
    #[inline]
    pub fn at_or(&self, frame: usize, base: f32) -> f32 {
        match self.samples {
            Some(samples) => samples[frame],
            None => base,
        }
    }

    /// Like [`Param::at_or`] for a parameter the module keeps in another
    /// form, such as a whole number, a switch, or a pitch. `convert` turns a
    /// modulated value into that form. It is not called when the parameter
    /// has no assignment, and then `base` is returned as it is.
    #[inline]
    pub fn map_or<T>(&self, frame: usize, base: T, convert: impl FnOnce(f32) -> T) -> T {
        match self.samples {
            Some(samples) => convert(samples[frame]),
            None => base,
        }
    }

    /// True when the parameter has an assignment in this call.
    #[inline]
    pub fn is_modulated(&self) -> bool {
        self.samples.is_some()
    }
}

#[expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers, never called by the engine: a broken call is a bug in the test"
)]
pub mod testing;

#[cfg(test)]
mod tests;
