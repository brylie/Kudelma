//! Changes at a time: parameters, the transport, and its reset.

use super::*;

/// Seconds for frame `frame` at the default sample rate. Frame 5003 is one no block
/// size lands on.
fn at(frame: usize) -> f64 {
    frame as f64 / f64::from(DEFAULT_SAMPLE_RATE)
}

/// A parameter change lands on its frame at every block size.
#[test]
fn a_parameter_change_lands_on_its_frame() {
    let render = Harness::new(&ECHO)
        .frames(6_000)
        .param_at(at(5_003), param!(ECHO, "gain"), 2.0)
        .check_block_sizes();
    let gain = render.output(output!(ECHO, "gain"));
    assert_ne!(gain[5_002], gain[5_003]);
    assert_eq!(gain[5_003], 2.0);
}

/// Changes on one frame apply in the order they were added.
#[test]
fn the_last_change_on_a_frame_wins() {
    let render = Harness::new(&ECHO)
        .frames(6_000)
        .param_at(at(5_003), param!(ECHO, "gain"), 2.0)
        .param_at(at(5_003), param!(ECHO, "gain"), 1.5)
        .check_block_sizes();
    assert_eq!(render.output(output!(ECHO, "gain"))[5_003], 1.5);
}

/// A change past the end of the render fails, so a test cannot lose one.
#[test]
#[should_panic(expected = "test.echo: a scheduled change at frame 6000 is past the end of the render (6000 frames)")]
fn a_change_past_the_end_fails() {
    Harness::new(&ECHO)
        .frames(6_000)
        .param_at(at(6_000), param!(ECHO, "gain"), 2.0)
        .render();
}

/// A key of another module type fails as `.param` does.
#[test]
#[should_panic(expected = "test.echo: the parameter key belongs to `test.count`")]
fn a_change_needs_a_parameter_of_the_module() {
    let _ = Harness::new(&ECHO).param_at(0.0, param!(COUNT, "gain"), 1.0);
}

/// A reset cannot replay a schedule, so the check says so.
#[test]
#[should_panic(expected = "`check_reset` does not support")]
fn the_reset_check_refuses_scheduled_changes() {
    Harness::new(&ECHO)
        .frames(200)
        .param_at(at(100), param!(ECHO, "gain"), 2.0)
        .check_reset();
}

/// A copy cannot replay a schedule, so the check says so.
#[test]
#[should_panic(expected = "`check_copy_state` does not support")]
fn the_copy_check_refuses_scheduled_changes() {
    Harness::new(&ECHO)
        .frames(200)
        .transport_at(at(50), TransportSettings::default())
        .check_copy_state(100);
}

/// A playing transport at `tempo`, in 4/4.
fn at_tempo(tempo: f64) -> TransportSettings {
    TransportSettings {
        tempo,
        ..TransportSettings::default()
    }
}

/// A tempo change keeps the position: the beat phase moves on from where it was,
/// at the new speed. The unconnected input follows the same timeline.
#[test]
fn a_tempo_change_keeps_the_position() {
    let render = Harness::new(&ECHO)
        .frames(6_000)
        .transport(at_tempo(120.0))
        .transport_at(at(5_003), at_tempo(60.0))
        .check_block_sizes();
    let beat = render.output(output!(ECHO, "beat"));
    let (before, after) = (beat[5_002] - beat[5_001], beat[5_004] - beat[5_003]);
    assert!((before / after - 2.0).abs() < 1e-2, "{before} then {after}");
    assert!((beat[5_003] - beat[5_002]).abs() < 1e-3);
}

/// Stopping holds the position, and the playing input follows.
#[test]
fn a_stop_holds_the_position() {
    let stopped = TransportSettings {
        running: false,
        ..TransportSettings::default()
    };
    let render = Harness::new(&ECHO)
        .frames(6_000)
        .transport(TransportSettings::default())
        .transport_at(at(5_003), stopped)
        .check_block_sizes();
    let (beat, play) = (
        render.output(output!(ECHO, "beat")),
        render.output(output!(ECHO, "play")),
    );
    assert_eq!((play[5_002], play[5_003]), (1.0, 0.0));
    assert_eq!(beat[5_003], beat[5_999]);
}

/// One input that follows the transport's reset, copied to one output.
static RESET_COPY: ModuleDescriptor = ModuleDescriptor {
    id: "test.reset_copy",
    version: 1,
    name: "Reset copy",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Copies the transport reset.",
    inputs: &[port("reset", SignalType::Gate).with_default(PortDefault::TransportReset)],
    outputs: &[port("reset", SignalType::Gate)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(ResetCopy)),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// Copies its one input to its one output.
struct ResetCopy;

impl Module for ResetCopy {
    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([input], [output]) = io.split::<1, 1>();
        output.copy_from_slice(input);
    }
}

/// The transport reset default is one trigger on the first frame of a span
/// that starts with a reset, and 0 on every other frame. A time signature
/// change is a jump but not a reset, so it reads 0. Checked on the spans
/// themselves and through a render at block sizes 1 and 512.
#[test]
fn the_transport_reset_default_fires_once_on_a_reset() {
    let settings = TransportSettings {
        running: true,
        ..TransportSettings::default()
    };
    let info = TransportInfo::new(DEFAULT_SAMPLE_RATE, settings, 0.0);
    let spans = [
        TransportSpan {
            start: 0,
            settings,
            info,
        },
        TransportSpan {
            start: 700,
            settings,
            info: info.with_reset(true),
        },
    ];
    let signal = default_signal(PortDefault::TransportReset, &spans, 1_500);
    let fired: Vec<usize> = (0..signal.len()).filter(|&i| signal[i] != 0.0).collect();
    assert_eq!(fired, [700]);
    assert_eq!(signal[700], 1.0);

    let three_four = TransportSettings {
        time_signature: kudelma_core::TimeSignature::new(3, 4),
        ..settings
    };
    let reset = 1_000.0 / f64::from(DEFAULT_SAMPLE_RATE);
    let new_signature = 1_300.0 / f64::from(DEFAULT_SAMPLE_RATE);
    let harness = Harness::new(&RESET_COPY)
        .transport(settings)
        .frames(1_500)
        .transport_reset_at(reset)
        .transport_at(new_signature, three_four);
    for block in [1, 512] {
        let render = harness.render_with_block(block);
        let out = &render.outputs()[0];
        let fired: Vec<usize> = (0..out.len()).filter(|&i| out[i] != 0.0).collect();
        assert_eq!(fired, [1_000], "block size {block}");
        assert_eq!(out[1_000], 1.0, "block size {block}");
    }
}

/// A scheduled transport reset returns the bar phase to 0 on its frame, at
/// every block size, and the transport plays on from there.
#[test]
fn a_transport_reset_returns_to_bar_one() {
    let settings = TransportSettings {
        tempo: 133.0,
        ..TransportSettings::default()
    };
    let at = 2_000.0 / f64::from(DEFAULT_SAMPLE_RATE);
    let harness = Harness::new(&ECHO)
        .transport(settings)
        .frames(3_000)
        .transport_reset_at(at);
    let transport = TransportInfo::new(DEFAULT_SAMPLE_RATE, settings, 0.0);
    for block in BLOCK_SIZES {
        let render = harness.render_with_block(block);
        let bar = &render.outputs()[out::BAR];
        assert!(bar[1_999] > 0.0, "block size {block}");
        for (i, &value) in bar[2_000..3_000].iter().enumerate() {
            assert_eq!(
                value,
                transport.bar_phase_at(i),
                "block size {block}, frame {}",
                2_000 + i
            );
        }
    }
    harness.check_block_sizes();
}
