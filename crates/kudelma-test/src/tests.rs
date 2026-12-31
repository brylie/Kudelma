use super::*;
use kudelma_core::{
    Channels, Module, ModuleRole, ParamOptions, ParamSpec, PortDefault, PortIo, PortSpec, ProcessContext, SignalType,
    TransportSettings, input, input_index, output, output_index, param, param_index,
};

mod extreme;
mod non_finite;
mod references;
mod schedule;
mod state;
mod voices;

/// A port for test descriptors.
const fn port(name: &'static str, signal: SignalType) -> PortSpec {
    PortSpec {
        name,
        label: name,
        signal,
        description: "A test port.",
        default: PortDefault::Value(0.0),
        range: kudelma_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

/// A parameter for test descriptors.
const fn param(name: &'static str, min: f32, max: f32, default: f32, unit: &'static str) -> ParamSpec {
    ParamSpec {
        name,
        label: name,
        description: "A test parameter.",
        min,
        max,
        default,
        unit,
        options: ParamOptions::DEFAULT,
    }
}

/// Output indices of [`ECHO`].
mod out {
    pub const A: usize = 0;
    pub const BAR: usize = 1;
    pub const BEAT: usize = 2;
    pub const PLAY: usize = 3;
    pub const VALUE: usize = 4;
    pub const CONNECTED: usize = 5;
    pub const MIDI: usize = 6;
    pub const GAIN: usize = 7;
}

/// Copies its inputs to its outputs and reports what it sees.
static ECHO: ModuleDescriptor = ModuleDescriptor {
    id: "test.echo",
    version: 1,
    name: "Echo",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Copies inputs to outputs.",
    inputs: &[
        port("a", SignalType::Modulation),
        port("bar", SignalType::Phase).with_default(PortDefault::BarPhase),
        port("beat", SignalType::Phase).with_default(PortDefault::BeatPhase),
        port("play", SignalType::Gate).with_default(PortDefault::Playing),
        port("value", SignalType::Modulation).with_default(PortDefault::Value(0.25)),
    ],
    outputs: &[
        port("a", SignalType::Modulation),
        port("bar", SignalType::Phase),
        port("beat", SignalType::Phase),
        port("play", SignalType::Gate),
        port("value", SignalType::Modulation),
        port("connected", SignalType::Gate),
        port("midi", SignalType::Gate),
        port("gain", SignalType::Modulation),
    ],
    params: &[param("gain", 0.0, 2.0, 1.0, "")],
    role: ModuleRole::Dsp(|_| Box::new(Echo { gain: 0.0 })),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

struct Echo {
    gain: f32,
}

impl Module for Echo {
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        for port in 0..5 {
            let input = io.input(port).to_vec();
            io.output(port).copy_from_slice(&input);
        }
        let connected = if io.is_connected(0) { 1.0 } else { 0.0 };
        io.output(out::CONNECTED).fill(connected);
        let midi = io.output(out::MIDI);
        midi.fill(0.0);
        for (frame, _) in ctx.midi() {
            midi[frame] = 1.0;
        }
        io.output(out::GAIN).fill(self.gain);
    }

    fn set_param(&mut self, _: usize, value: f32) {
        self.gain = value;
    }
}

/// Outputs the length of each call: wrong on purpose.
static CALL_LENGTH: ModuleDescriptor = ModuleDescriptor {
    id: "test.call_length",
    version: 1,
    name: "Call length",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Depends on block size.",
    inputs: &[],
    outputs: &[port("out", SignalType::Modulation)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(CallLength)),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

struct CallLength;

impl Module for CallLength {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let frames = io.frames() as f32;
        io.output(0).fill(frames);
    }
}

/// Outputs NaN at frame 10.
static NAN_AT_TEN: ModuleDescriptor = ModuleDescriptor {
    id: "test.nan",
    version: 1,
    name: "NaN",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Not finite.",
    inputs: &[],
    outputs: &[port("out", SignalType::Audio)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(NanAtTen { frame: 0 })),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

struct NanAtTen {
    frame: usize,
}

impl Module for NanAtTen {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        for value in io.output(0) {
            *value = if self.frame == 10 { f32::NAN } else { 0.0 };
            self.frame += 1;
        }
    }
}

fn ramp(offset: f32) -> Harness {
    Harness::new(&ECHO).sample_rate(1_000.0).frames(300).input(
        input!(ECHO, "a"),
        Signal::from_fn(move |frame| frame as f32 * 0.01 + offset),
    )
}

#[test]
fn renders_inputs_and_parameters_for_the_given_length() {
    let render = Harness::new(&ECHO)
        .sample_rate(1_000.0)
        .seconds(0.5)
        .input(input!(ECHO, "a"), Signal::from_fn(|frame| frame as f32))
        .param_clamped(param!(ECHO, "gain"), 5.0)
        .render();
    assert_eq!(render.frames(), 500);
    assert_eq!(render.sample_rate(), 1_000.0);
    assert!(
        render
            .output(output!(ECHO, "a"))
            .iter()
            .enumerate()
            .all(|(i, &v)| v == i as f32)
    );
    // Clamped to the range, as the controller clamps it.
    assert!(render.output(output!(ECHO, "gain")).iter().all(|&v| v == 2.0));
    assert!(render.outputs()[out::CONNECTED].iter().all(|&v| v == 1.0));
}

#[test]
fn parameters_start_at_their_defaults() {
    let render = Harness::new(&ECHO).frames(10).render();
    assert!(render.output(output!(ECHO, "gain")).iter().all(|&v| v == 1.0));
}

#[test]
fn unconnected_inputs_read_their_port_defaults() {
    let settings = TransportSettings {
        tempo: 133.0,
        ..TransportSettings::default()
    };
    let harness = Harness::new(&ECHO).transport(settings).frames(5_000);
    let transport = TransportInfo::new(DEFAULT_SAMPLE_RATE, settings, 0.0);
    for block in BLOCK_SIZES {
        let render = harness.render_with_block(block);
        let outputs = render.outputs();
        let mut bar = outputs[out::BAR].iter().enumerate();
        assert!(bar.all(|(frame, &v)| v == transport.bar_phase_at(frame)));
        let mut beat = outputs[out::BEAT].iter().enumerate();
        assert!(beat.all(|(frame, &v)| v == transport.beat_phase_at(frame)));
        assert!(outputs[out::A].iter().all(|&v| v == 0.0));
        assert!(outputs[out::PLAY].iter().all(|&v| v == 1.0));
        assert!(outputs[out::VALUE].iter().all(|&v| v == 0.25));
        assert!(outputs[out::CONNECTED].iter().all(|&v| v == 0.0));
    }
    harness.check_block_sizes();
}

#[test]
fn a_stopped_transport_holds_still() {
    let render = Harness::new(&ECHO).frames(100).render();
    assert!(render.outputs()[out::BAR].iter().all(|&v| v == 0.0));
    assert!(render.outputs()[out::PLAY].iter().all(|&v| v == 0.0));
}

#[test]
fn midi_lands_on_its_frame_at_every_block_size() {
    let frames = [0, 76, 77, 300, 511, 512, 999];
    let harness = Harness::new(&ECHO)
        .frames(1_000)
        .midi(frames.map(|frame| MidiEvent::note_on(frame, 0, 60, 100)));
    for block in BLOCK_SIZES {
        let render = harness.render_with_block(block);
        let midi = &render.outputs()[out::MIDI];
        for (frame, &value) in midi.iter().enumerate() {
            let expected = if frames.contains(&(frame as u32)) { 1.0 } else { 0.0 };
            assert_eq!(value, expected, "frame {frame}, block size {block}");
        }
    }
    harness.check_block_sizes();
}

#[test]
#[should_panic(expected = "past the end of the render")]
fn midi_past_the_end_fails() {
    Harness::new(&ECHO)
        .frames(10)
        .midi([MidiEvent::note_on(10, 0, 60, 100)])
        .render();
}

#[test]
#[should_panic(expected = "with block size 1, but 512 with block size 512")]
fn block_size_dependence_fails() {
    Harness::new(&CALL_LENGTH).frames(1_000).check_block_sizes();
}

#[test]
#[should_panic(expected = "test.nan: output `out` is NaN at frame 10")]
fn non_finite_output_fails() {
    Harness::new(&NAN_AT_TEN).frames(100).check_block_sizes();
}

/// An input key of another module type fails: a key names one module's port
/// (ADR-0080). A name the module does not have fails to compile.
#[test]
#[should_panic(expected = "test.echo: the input key belongs to `test.product`")]
fn inputs_of_another_module_fail() {
    let _ = Harness::new(&ECHO).input(input!(PRODUCT, "a"), Signal::constant(1.0));
}

/// A parameter key of another module type fails, as an input key does.
#[test]
#[should_panic(expected = "test.echo: the parameter key belongs to `test.count`")]
fn parameters_of_another_module_fail() {
    let _ = Harness::new(&ECHO).param(param!(COUNT, "gain"), 1.0);
}

#[test]
#[should_panic(expected = "the harness tests modules with an instance")]
fn unit_delays_are_refused() {
    static DELAY: ModuleDescriptor = ModuleDescriptor {
        id: "test.delay",
        version: 1,
        name: "Delay",
        category: "Test",
        family: kudelma_core::Family::Interface,
        description: "",
        inputs: &[port("in", SignalType::Audio)],
        outputs: &[port("out", SignalType::Audio)],
        params: &[],
        role: ModuleRole::UnitDelay,
        panel: kudelma_core::Panel::EMPTY,
        displays: &[],
        data: &[],
        roles: &[],
    };
    let _ = Harness::new(&DELAY);
}

/// Has a port and a parameter with no description: missing on purpose.
static UNDOCUMENTED: ModuleDescriptor = ModuleDescriptor {
    id: "test.undocumented",
    version: 1,
    name: "Undocumented",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Leaves out port and parameter text.",
    inputs: &[PortSpec {
        name: "in",
        label: "In",
        signal: SignalType::Audio,
        description: "",
        default: PortDefault::Value(0.0),
        range: kudelma_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    outputs: &[port("out", SignalType::Audio)],
    params: &[ParamSpec {
        name: "gain",
        label: "",
        description: " ",
        min: 0.0,
        max: 1.0,
        default: 1.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }],
    role: ModuleRole::Dsp(|_| Box::new(CallLength)),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

#[test]
#[should_panic(
    expected = "test.undocumented: input `in` has no description; parameter `gain` has no label; \
                           parameter `gain` has no description. Give every port and parameter"
)]
fn undocumented_ports_and_parameters_fail() {
    let _ = Harness::new(&UNDOCUMENTED).frames(4).render();
}

#[test]
fn undocumented_ports_and_parameters_can_be_allowed() {
    let render = Harness::new(&UNDOCUMENTED).frames(4).allow_undocumented().render();
    assert_eq!(render.frames(), 4);
}

#[test]
fn signals() {
    let phase = Signal::phase(440.0).render(48_000, 48_000.0);
    assert!(phase.iter().all(|&p| (0.0..1.0).contains(&p)));
    assert_eq!(phase[0], 0.0);
    assert!((phase[1] - 440.0 / 48_000.0).abs() < 1e-7);

    let gate = Signal::gate(0.01, 0.02).render(30, 1_000.0);
    let high: Vec<usize> = (0..30).filter(|&i| gate[i] == 1.0).collect();
    assert_eq!(high, (10..20).collect::<Vec<_>>());

    assert_eq!(Signal::constant(0.5).render(3, 1.0), vec![0.5; 3]);
    assert_eq!(Signal::samples([1.0, 2.0, 3.0]).render(2, 1.0), vec![1.0, 2.0]);
}

#[test]
#[should_panic(expected = "Signal::samples has 2 samples, but the render is 3 frames long")]
fn too_few_samples_fail() {
    Signal::samples([1.0, 2.0]).render(3, 1.0);
}

/// Counts frames. `copies` says whether it hands the count over. Its gain
/// glides toward its target by a tenth each frame, and `snaps` says whether
/// `reset` ends the glide.
#[derive(Clone)]
struct Count {
    frames: f32,
    gain: f32,
    target: f32,
    copies: bool,
    snaps: bool,
    clears: bool,
}

impl Count {
    /// A count at 0 with gain 1.
    fn new(copies: bool, snaps: bool, clears: bool) -> Self {
        Self {
            frames: 0.0,
            gain: 1.0,
            target: 1.0,
            copies,
            snaps,
            clears,
        }
    }
}

impl Module for Count {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        for value in io.output(0) {
            self.gain += (self.target - self.gain) * 0.1;
            *value = self.frames * self.gain;
            self.frames += 1.0;
        }
    }

    fn set_param(&mut self, _: usize, value: f32) {
        self.target = value;
    }

    fn reset(&mut self) {
        if self.clears {
            self.frames = 0.0;
        }
        if self.snaps {
            self.gain = self.target;
        }
    }

    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        self.copies && kudelma_core::copy_state(self, other)
    }
}

/// A [`Count`] descriptor with the given copying, snapping, and clearing.
macro_rules! count {
    ($name:ident, $id:literal, $copies:literal, $snaps:literal, $clears:literal) => {
        static $name: ModuleDescriptor = ModuleDescriptor {
            id: $id,
            version: 1,
            name: "Count",
            category: "Test",
            family: kudelma_core::Family::Interface,
            description: "Counts frames.",
            inputs: &[],
            outputs: &[port("out", SignalType::Modulation)],
            params: &[param("gain", 0.0, 4.0, 1.0, "")],
            role: ModuleRole::Dsp(|_| Box::new(Count::new($copies, $snaps, $clears))),
            panel: kudelma_core::Panel::EMPTY,
            displays: &[],
            data: &[],
            roles: &[],
        };
    };
}

count!(COUNT, "test.count", true, true, true);
count!(COUNT_NO_COPY, "test.count-no-copy", false, true, true);
count!(COUNT_NO_SNAP, "test.count-no-snap", true, false, true);
count!(COUNT_NO_CLEAR, "test.count-no-clear", true, true, false);

/// Input `index` of `descriptor`, for a helper shared by modules with the
/// same ports.
fn input_at(descriptor: &'static ModuleDescriptor, index: usize) -> InputKey {
    descriptor
        .input_keys()
        .nth(index)
        .expect("the modules share their inputs")
}

/// Stores `in` on each rising edge of `trigger`, with or without a guard against
/// a non-finite value, as Sample and Hold does.
#[derive(Clone)]
struct Capture {
    guarded: bool,
    held: f32,
    trigger: kudelma_core::signal::EdgeDetector,
}

impl Module for Capture {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([input, trigger], [out]) = io.split::<2, 1>();
        for ((out, &input), &trigger) in out.iter_mut().zip(input).zip(trigger) {
            if self.trigger.rising(trigger) && (!self.guarded || input.is_finite()) {
                self.held = input;
            }
            *out = self.held;
        }
    }
}

/// A [`Capture`] descriptor, guarded or not.
macro_rules! capture {
    ($name:ident, $id:literal, $guarded:literal) => {
        static $name: ModuleDescriptor = ModuleDescriptor {
            id: $id,
            version: 1,
            name: "Capture",
            category: "Test",
            family: kudelma_core::Family::Interface,
            description: "Stores its input on a trigger.",
            inputs: &[
                port("in", SignalType::Modulation),
                port("trigger", SignalType::Gate),
            ],
            outputs: &[port("out", SignalType::Modulation)],
            params: &[],
            role: ModuleRole::Dsp(|_| {
                Box::new(Capture {
                    guarded: $guarded,
                    held: 0.0,
                    trigger: kudelma_core::signal::EdgeDetector::new(),
                })
            }),
            panel: kudelma_core::Panel::EMPTY,
            displays: &[],
            data: &[],
            roles: &[],
        };
    };
}

capture!(GUARDED_CAPTURE, "test.guarded-capture", true);
capture!(UNGUARDED_CAPTURE, "test.unguarded-capture", false);

/// Multiplies its two inputs, with no limit on the result.
#[derive(Clone)]
struct Product;

impl Module for Product {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([a, b], [out]) = io.split::<2, 1>();
        for ((out, &a), &b) in out.iter_mut().zip(a).zip(b) {
            *out = a * b;
        }
    }
}

/// The module for [`Product`].
static PRODUCT: ModuleDescriptor = ModuleDescriptor {
    id: "test.product",
    version: 1,
    name: "Product",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Multiplies two inputs.",
    inputs: &[port("a", SignalType::Modulation), port("b", SignalType::Modulation)],
    outputs: &[port("out", SignalType::Modulation)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(Product)),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// The frames where a gate input reading `wave` rises, as a module reads it
/// (ADR-0068).
fn rises(wave: &[f32]) -> Vec<usize> {
    let mut detector = kudelma_core::signal::EdgeDetector::new();
    (0..wave.len()).filter(|&i| detector.rising(wave[i])).collect()
}

/// A bundle-aware observer of the engine-owned configuration timeline.
#[derive(Clone)]
struct MpeOrder;
impl Module for MpeOrder {
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([_], [out]) = io.split::<1, 1>();
        for (frame, value) in out.iter_mut().enumerate() {
            *value = f32::from(ctx.midi_config(1, frame).lower);
        }
    }
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }
}

/// Declares bundle IO so the harness supplies the same timeline as the engine.
static MPE_ORDER: ModuleDescriptor = ModuleDescriptor {
    id: "test.mpe-order",
    version: 1,
    name: "MPE Order",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Reports the announced lower zone count.",
    inputs: &[port("in", SignalType::Modulation).with_channels(Channels::Voices)],
    outputs: &[port("zone", SignalType::Modulation)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(MpeOrder)),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// Multiple MIDI builder calls sort frames stably, including copy-state prefix playback.
#[test]
fn midi_builder_orders_frames_and_preserves_equal_frame_order() {
    let event = |frame, controller, value| {
        MidiEvent::control_change(frame, 0, controller, value).from_input(kudelma_core::MidiInputId(1))
    };
    let harness = Harness::new(&MPE_ORDER)
        .frames(512)
        .midi([event(0, 101, 0), event(0, 100, 6), event(100, 6, 2)])
        .midi([event(50, 6, 4), event(100, 6, 3)]);
    let render = harness.check_block_sizes();
    assert_eq!(render.output(output!(MPE_ORDER, "zone"))[49], 0.0);
    assert_eq!(render.output(output!(MPE_ORDER, "zone"))[50], 4.0);
    assert_eq!(render.output(output!(MPE_ORDER, "zone"))[99], 4.0);
    assert_eq!(render.output(output!(MPE_ORDER, "zone"))[100], 3.0);
    assert_eq!(render.output(output!(MPE_ORDER, "zone"))[125], 3.0);
    assert!(harness.check_copy_state(80));
}

/// A value outside a parameter's range panics in `param` and `param_at`,
/// so a test that writes a number in an old unit fails at once instead of
/// being clamped to a value it did not mean (ADR-0076).
#[test]
#[should_panic(expected = "gain = 5 is outside its range 0 to 2")]
fn a_parameter_out_of_range_panics() {
    let _ = Harness::new(&ECHO).frames(10).param(param!(ECHO, "gain"), 5.0);
}

/// `param_at` checks the range as `param` does.
#[test]
#[should_panic(expected = "gain = -1 is outside its range 0 to 2")]
fn a_change_out_of_range_panics() {
    let _ = Harness::new(&ECHO)
        .frames(10)
        .param_at(0.001, param!(ECHO, "gain"), -1.0);
}

/// `param_at_clamped` clamps a change, as the controller does.
#[test]
fn a_clamped_change_lands_at_the_end_of_the_range() {
    let render = Harness::new(&ECHO)
        .sample_rate(1_000.0)
        .frames(10)
        .param_at_clamped(0.005, param!(ECHO, "gain"), 5.0)
        .render();
    assert_eq!(render.output(output!(ECHO, "gain"))[9], 2.0);
}

/// [`ECHO`] with a whole-number `gain`, to show that `param` stores a value
/// as the controller stores it.
static ECHO_STEPS: ModuleDescriptor = ModuleDescriptor {
    id: "test.echo_steps",
    params: &[param("gain", 0.0, 4.0, 1.0, "").integer()],
    ..ECHO
};

/// An in-range value on a whole-number parameter rounds, as
/// `ParamSpec::clamp` rounds it in the controller: 2.5 plays as 3.
#[test]
fn an_in_range_value_is_stored_as_the_controller_stores_it() {
    let render = Harness::new(&ECHO_STEPS)
        .sample_rate(1_000.0)
        .frames(10)
        .param(param!(ECHO_STEPS, "gain"), 2.5)
        .param_at(0.005, param!(ECHO_STEPS, "gain"), 1.4)
        .render();
    assert_eq!(render.output(output!(ECHO_STEPS, "gain"))[0], 3.0);
    assert_eq!(render.output(output!(ECHO_STEPS, "gain"))[9], 1.0);
}
