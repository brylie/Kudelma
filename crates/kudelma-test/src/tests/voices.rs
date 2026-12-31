//! Modules that play one voice of several, and bundles of voices.

use super::references::temp_reference;
use super::*;

/// A bundle consumer's explicit Stereo output has both sides with mono inputs.
#[test]
fn bundle_consumers_keep_explicit_stereo_outputs() {
    /// Writes different values to the two sides of an explicit stereo output.
    struct Stereo;
    impl Stereo {
        const OUT: usize = output_index!(STEREO, "out");
    }
    impl Module for Stereo {
        fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
            let [left, right] = io.stereo_output(Self::OUT);
            left.fill(0.25);
            right.fill(0.75);
        }
    }
    static STEREO: ModuleDescriptor = ModuleDescriptor {
        inputs: &[port("in", SignalType::Audio).with_channels(Channels::Voices)],
        outputs: &[port("out", SignalType::Audio).with_channels(Channels::Stereo)],
        params: &[],
        role: ModuleRole::Dsp(|_| Box::new(Stereo)),
        ..ECHO
    };
    let rendered = Harness::new(&STEREO)
        .frames(1024)
        .input(input!(STEREO, "in"), Signal::constant(0.0))
        .check_block_sizes();
    assert_eq!(rendered.voice_output(output!(STEREO, "out"), 0, 0), &[0.25; 1024]);
    assert_eq!(rendered.voice_output(output!(STEREO, "out"), 0, 1), &[0.75; 1024]);
}

/// A fixture with a scalar output before a polyphonic phase output.
static BUNDLE_PHASE: ModuleDescriptor = ModuleDescriptor {
    id: "test.bundle-phase",
    inputs: &[port("in", SignalType::Phase).with_channels(Channels::Downmix)],
    outputs: &[
        port("value", SignalType::Modulation),
        port("phase", SignalType::Phase).with_channels(Channels::Voices),
    ],
    params: &[
        param("voices", 1.0, 16.0, 2.0, "").integer().shapes_graph(),
        param("poison", 0.0, 1.0, 0.0, "").integer(),
    ],
    role: ModuleRole::Dsp(|_| {
        Box::new(BundlePhase {
            offset: 0.0,
            poison: false,
            bad: false,
        })
    }),
    ..ECHO
};

/// Extra voices can acquire a harmless phase offset, or deliberately retain bad input.
struct BundlePhase {
    offset: f32,
    poison: bool,
    bad: bool,
}

impl BundlePhase {
    const SIGNAL_IN: usize = input_index!(BUNDLE_PHASE, "in");
    const VALUE_OUT: usize = output_index!(BUNDLE_PHASE, "value");
    const PHASE_OUT: usize = output_index!(BUNDLE_PHASE, "phase");
    const POISON: usize = param_index!(BUNDLE_PHASE, "poison");
}

impl Module for BundlePhase {
    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::POISON {
            self.poison = value > 0.5;
        }
    }
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let input = io.voice_input(Self::SIGNAL_IN, 0, 0);
        io.output(Self::VALUE_OUT).fill(0.0);
        io.voice_output(Self::PHASE_OUT, 0, 0).fill(0.0);
        for voice in 1..io.output_width(Self::PHASE_OUT).voices {
            for (out, &value) in io.voice_output(Self::PHASE_OUT, voice, 0).iter_mut().zip(input) {
                if value.is_finite() && value.abs() > 1.0 {
                    self.offset = 0.25;
                }
                self.bad |= self.poison && !value.is_finite();
                *out = if self.bad {
                    f32::NAN
                } else if value.is_finite() {
                    (value.rem_euclid(1.0) + self.offset).fract()
                } else {
                    0.0
                };
            }
        }
    }
}

/// A shifted extra phase channel recovers by speed, even though its value differs.
#[test]
fn bundle_phase_channels_pass_extreme_recovery_by_their_port_type() {
    Harness::new(&BUNDLE_PHASE)
        .frames(EXTREME_RENDER)
        .input(input!(BUNDLE_PHASE, "in"), Signal::extreme_busy())
        .check_extreme_recovery();
}

/// A bad extra channel reports its output instead of panicking on a descriptor index.
#[test]
#[should_panic(expected = "output `phase` is still NaN")]
fn bundle_non_finite_failures_name_the_parent_port() {
    Harness::new(&BUNDLE_PHASE)
        .frames(EXTREME_RENDER)
        .param(param!(BUNDLE_PHASE, "poison"), 1.0)
        .input(input!(BUNDLE_PHASE, "in"), Signal::non_finite_busy())
        .check_non_finite_recovery();
}

/// Reference mismatches on extra voices report the owning port's name.
#[test]
#[should_panic(expected = "output `phase` differs from")]
fn bundle_reference_mismatches_name_the_parent_port() {
    let file = temp_reference("bundle-mismatch");
    let harness = Harness::new(&BUNDLE_PHASE).frames(100);
    let mut rendered = harness.render();
    harness.compare_or_update(&rendered, &file, true);
    let channel = rendered.layout.index(BundlePhase::PHASE_OUT, 1, 0);
    rendered.outputs[channel][0] = 0.25;
    harness.compare_or_update(&rendered, &file, false);
}

/// Writes the voice, the voice count, and the channel it runs as to its
/// outputs, so a test can see what the harness passes in.
struct VoiceReport;

impl VoiceReport {
    const VOICE_OUT: usize = output_index!(VOICE_REPORT, "voice");
    const COUNT_OUT: usize = output_index!(VOICE_REPORT, "count");
    const CHANNEL_OUT: usize = output_index!(VOICE_REPORT, "channel");
}

impl Module for VoiceReport {
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        io.output(Self::VOICE_OUT).fill(ctx.voice() as f32);
        io.output(Self::COUNT_OUT).fill(ctx.voice_count() as f32);
        io.output(Self::CHANNEL_OUT).fill(ctx.channel() as f32);
    }
}

/// A module with no `Voices` port, which the harness runs through
/// `testing::run_with_context`.
static VOICE_REPORT: ModuleDescriptor = ModuleDescriptor {
    id: "test.voice-report",
    description: "Reports its voice, voice count, and channel.",
    inputs: &[],
    outputs: &[
        port("voice", SignalType::Modulation),
        port("count", SignalType::Modulation),
        port("channel", SignalType::Modulation),
    ],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(VoiceReport)),
    ..ECHO
};

/// The same report from a module with a `Voices` input, which the harness
/// runs through `testing::run_bundles_with_normals`.
static BUNDLE_VOICE_REPORT: ModuleDescriptor = ModuleDescriptor {
    id: "test.bundle-voice-report",
    inputs: &[port("in", SignalType::Modulation).with_channels(Channels::Voices)],
    ..VOICE_REPORT
};

/// Renders `harness` at block sizes 1, 77, and 512, and checks that every
/// frame of each render reports `voice` of `count` on `channel`.
#[track_caller]
fn assert_reports(harness: &Harness, keys: [OutputKey; 3], voice: usize, count: usize, channel: usize) {
    let [voice_out, count_out, channel_out] = keys;
    harness.check_block_sizes();
    for block in BLOCK_SIZES {
        let render = harness.render_with_block(block);
        let frames = render.frames();
        assert_eq!(
            render.output(voice_out),
            vec![voice as f32; frames],
            "block size {block}"
        );
        assert_eq!(
            render.output(count_out),
            vec![count as f32; frames],
            "block size {block}"
        );
        assert_eq!(
            render.output(channel_out),
            vec![channel as f32; frames],
            "block size {block}"
        );
    }
}

/// The voice, count, and channel outputs of the voice report module.
const REPORTS: [OutputKey; 3] = [
    output!(VOICE_REPORT, "voice"),
    output!(VOICE_REPORT, "count"),
    output!(VOICE_REPORT, "channel"),
];

/// The same outputs of the bundle voice report module.
const BUNDLE_REPORTS: [OutputKey; 3] = [
    output!(BUNDLE_VOICE_REPORT, "voice"),
    output!(BUNDLE_VOICE_REPORT, "count"),
    output!(BUNDLE_VOICE_REPORT, "channel"),
];

/// A harness runs a module as voice 1 of 1 on channel 0 unless a test says
/// otherwise, so existing renders and references are unchanged.
#[test]
fn the_default_is_voice_one_of_one_on_channel_zero() {
    assert_reports(&Harness::new(&VOICE_REPORT).frames(1000), REPORTS, 1, 1, 0);
    assert_reports(
        &Harness::new(&BUNDLE_VOICE_REPORT).frames(1000),
        BUNDLE_REPORTS,
        1,
        1,
        0,
    );
}

/// `voice` and `channel` reach a module with no `Voices` port at every block
/// size.
#[test]
fn voice_and_channel_reach_a_module_at_every_block_size() {
    let harness = Harness::new(&VOICE_REPORT).frames(1000).voice(3, 8).channel(1);
    assert_reports(&harness, REPORTS, 3, 8, 1);
}

/// `voice` and `channel` also reach a module with a `Voices` port.
#[test]
fn voice_and_channel_reach_a_bundle_module() {
    let harness = Harness::new(&BUNDLE_VOICE_REPORT)
        .frames(1000)
        .input(input!(BUNDLE_VOICE_REPORT, "in"), Signal::constant(0.0))
        .voice(16, 16)
        .channel(1);
    assert_reports(&harness, BUNDLE_REPORTS, 16, 16, 1);
}

/// The copy checks run both instances as the chosen voice and channel, so the
/// strict copy check can run a right side.
#[test]
fn the_copy_check_runs_the_chosen_voice_and_channel() {
    let harness = Harness::new(&VOICE_REPORT).frames(1000).voice(2, 4).channel(1);
    for block in BLOCK_SIZES {
        let (_, running, copy) = harness.copied_at(300, block);
        for outputs in [running, copy] {
            assert_eq!(outputs[VoiceReport::VOICE_OUT], vec![2.0; 700], "block size {block}");
            assert_eq!(outputs[VoiceReport::COUNT_OUT], vec![4.0; 700], "block size {block}");
            assert_eq!(outputs[VoiceReport::CHANNEL_OUT], vec![1.0; 700], "block size {block}");
        }
    }
    harness.check_copy_state(300);
}

/// Voice 0 does not exist: voices count from 1.
#[test]
#[should_panic(expected = "voice 0 is not between 1 and 8")]
fn voice_zero_fails() {
    let _ = Harness::new(&VOICE_REPORT).voice(0, 8);
}

/// A voice past the count fails.
#[test]
#[should_panic(expected = "voice 9 is not between 1 and 8")]
fn a_voice_past_the_count_fails() {
    let _ = Harness::new(&VOICE_REPORT).voice(9, 8);
}

/// A voice count outside 1 to 16 fails.
#[test]
#[should_panic(expected = "a voice count of 17 is not between 1 and 16")]
fn a_voice_count_past_sixteen_fails() {
    let _ = Harness::new(&VOICE_REPORT).voice(1, 17);
}

/// A voice count of 0 fails.
#[test]
#[should_panic(expected = "a voice count of 0 is not between 1 and 16")]
fn a_voice_count_of_zero_fails() {
    let _ = Harness::new(&VOICE_REPORT).voice(1, 0);
}

/// A channel other than left (0) or right (1) fails.
#[test]
#[should_panic(expected = "channel 2 is not 0 (left) or 1 (right)")]
fn a_channel_past_the_right_fails() {
    let _ = Harness::new(&VOICE_REPORT).channel(2);
}
