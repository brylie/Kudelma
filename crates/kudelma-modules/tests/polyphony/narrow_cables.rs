//! What a voice past the end of a narrower cable plays: the input's own default
//! (ADR-0043), never the last voice of the cable.

use super::*;

/// A missing phase voice uses OwnPhase while a real zero phase cable holds zero.
#[test]
fn narrower_phase_bundles_pad_with_own_phase() {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(
        Arc::new(registry),
        EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::default()
        },
    );
    let c = &mut parts.controller;
    let phases = c.add_module(&test_modules::VOICES).unwrap();
    let pitches = c.add_module(&test_modules::VOICES).unwrap();
    let sine = c.add_module(&osc::OSCILLATOR).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(phases, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(phases, param!(test_modules::VOICES, "value"), 0.0).unwrap();
    c.set(pitches, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.connect_ports(phases, output!(test_modules::VOICES, "out"), sine, OSC_PHASE)
        .unwrap();
    c.connect_ports(
        pitches,
        output!(test_modules::VOICES, "out"),
        sine,
        input!(osc::OSCILLATOR, "pitch"),
    )
    .unwrap();
    c.connect_ports(sine, OSC_OUT, split, input!(voice::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(render(&mut parts), [0.0; 512], "voice 1 has a real zero phase cable");
    parts.controller.set(split, param!(voice::SPLIT, "first"), 5.0).unwrap();
    let own = render(&mut parts);
    assert!(own.iter().any(|value| value.abs() > 0.5), "voice 5 runs its own phase");
}

/// A phase cable drives Euclidean Rhythm in Clock mode voice by voice: a
/// voice past a narrower phase cable counts as unplugged and waits for its
/// clock (ADR-0066).
#[test]
fn a_voice_past_a_narrower_phase_cable_keeps_its_mode() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let phases = c.add_module(&test_modules::VOICES).unwrap();
    let clocks = c.add_module(&test_modules::VOICES).unwrap();
    let euclid = c.add_module(&gate::EUCLID).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(phases, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    // The middle of 16 steps: step 9, a hit of 4 in 16.
    c.set(phases, param!(test_modules::VOICES, "value"), 0.5).unwrap();
    c.set(clocks, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(clocks, param!(test_modules::VOICES, "value"), 0.0).unwrap();
    c.set(euclid, param!(gate::EUCLID, "source"), 1.0).unwrap();
    c.connect_ports(
        phases,
        output!(test_modules::VOICES, "out"),
        euclid,
        input!(gate::EUCLID, "phase"),
    )
    .unwrap();
    c.connect_ports(
        clocks,
        output!(test_modules::VOICES, "out"),
        euclid,
        input!(gate::EUCLID, "clock"),
    )
    .unwrap();
    c.connect_ports(euclid, output!(gate::EUCLID, "gate"), split, input!(voice::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(render(&mut parts), [1.0; 512], "voice 1 follows its phase cable");
    parts.controller.set(split, param!(voice::SPLIT, "first"), 5.0).unwrap();
    assert_eq!(render(&mut parts), [0.0; 512], "voice 5 waits for a clock");
}

/// On Clock, a voice past a narrower clock or phase cable follows the song.
/// The others wait for their clock, or follow the phase, which is held on a
/// step with no hit (`docs/design/cables-set-a-choice.md`, rules 12 and 15).
#[test]
fn a_voice_past_a_narrower_cable_follows_the_song() {
    voices_past_a_cable(input!(gate::EUCLID, "clock"), 0.0);
    voices_past_a_cable(input!(gate::EUCLID, "phase"), 0.1);
}

/// Holds `value` in the first 4 of 8 voices of `cabled`, on Clock.
fn voices_past_a_cable(cabled: kudelma_core::InputKey, value: f32) {
    let mut parts = engine();
    let c = &mut parts.controller;
    let euclid = c.add_module(&gate::EUCLID).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(euclid, param!(gate::EUCLID, "source"), 1.0).unwrap();
    for (voices, value, to) in [(4.0, value, cabled), (8.0, 0.0, input!(gate::EUCLID, "reset"))] {
        let silent = c.add_module(&test_modules::VOICES).unwrap();
        c.set(silent, param!(test_modules::VOICES, "voices"), voices).unwrap();
        c.set(silent, param!(test_modules::VOICES, "value"), value).unwrap();
        c.connect_ports(silent, output!(test_modules::VOICES, "out"), euclid, to)
            .unwrap();
    }
    c.connect_ports(euclid, output!(gate::EUCLID, "gate"), split, input!(voice::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.set(split, param!(voice::SPLIT, "first"), 5.0).unwrap();
    c.commit().unwrap();
    assert_eq!(render(&mut parts), [1.0; 512], "voice 5 plays the bar's first step");
    parts.controller.set(split, param!(voice::SPLIT, "first"), 1.0).unwrap();
    assert_eq!(render(&mut parts), [0.0; 512], "voice 1 has the cable");
}

/// A phase cable drives the Multi-lane Sequencer in Clock mode voice by
/// voice: a voice past a narrower phase cable counts as unplugged and
/// waits for its clock (ADR-0066). Lane 2's gates are all on in a new
/// module, so the gate shows which voices play.
#[test]
fn a_sequencer_voice_past_a_narrower_phase_cable_keeps_its_mode() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let phases = c.add_module(&test_modules::VOICES).unwrap();
    let clocks = c.add_module(&test_modules::VOICES).unwrap();
    let lanes = c.add_module(&seq::LANES).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(phases, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    // The start of step 9 of 16, where a gate is high.
    c.set(phases, param!(test_modules::VOICES, "value"), 0.5).unwrap();
    c.set(clocks, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(clocks, param!(test_modules::VOICES, "value"), 0.0).unwrap();
    c.set(lanes, param!(seq::LANES, "read"), 1.0).unwrap();
    c.connect_ports(
        phases,
        output!(test_modules::VOICES, "out"),
        lanes,
        input!(seq::LANES, "phase"),
    )
    .unwrap();
    c.connect_ports(
        clocks,
        output!(test_modules::VOICES, "out"),
        lanes,
        input!(seq::LANES, "clock"),
    )
    .unwrap();
    c.connect_ports(lanes, output!(seq::LANES, "gate2"), split, input!(voice::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(render(&mut parts), [1.0; 512], "voice 1 follows its phase cable");
    parts.controller.set(split, param!(voice::SPLIT, "first"), 5.0).unwrap();
    assert_eq!(render(&mut parts), [0.0; 512], "voice 5 waits for a clock");
}

/// A padded sidechain uses the local signal, while existing sidechain voices still key externally.
#[test]
fn padded_dynamics_sidechains_use_the_voices_own_signal() {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(
        Arc::new(registry),
        EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::default()
        },
    );
    let c = &mut parts.controller;
    let audio = c.add_module(&test_modules::VOICES).unwrap();
    let side = c.add_module(&test_modules::VOICES).unwrap();
    let dynamics = c.add_module(&dynamics::DYNAMICS).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(audio, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(audio, param!(test_modules::VOICES, "value"), 0.7).unwrap();
    c.set(side, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(side, param!(test_modules::VOICES, "value"), 0.0).unwrap();
    c.connect_ports(
        audio,
        output!(test_modules::VOICES, "out"),
        dynamics,
        input!(dynamics::DYNAMICS, "in"),
    )
    .unwrap();
    c.connect_ports(
        side,
        output!(test_modules::VOICES, "out"),
        dynamics,
        input!(dynamics::DYNAMICS, "sidechain"),
    )
    .unwrap();
    c.connect_ports(
        dynamics,
        output!(dynamics::DYNAMICS, "factor"),
        split,
        input!(voice::SPLIT, "in"),
    )
    .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        render(&mut parts),
        [1.0; 512],
        "voice 1 keys from silent external input"
    );
    parts.controller.set(split, param!(voice::SPLIT, "first"), 5.0).unwrap();
    assert!(
        render(&mut parts).iter().all(|&gain| gain < 0.8),
        "voice 5 keys from its loud signal"
    );
}

/// A voice past the end of a narrower bundle on an input whose default is
/// a normal of 1 reads that 1: four level voices into an eight-voice
/// Amplifier leave voices 5 to 8 at unity (polyphony rule 6).
#[test]
fn a_voice_past_a_narrower_level_bundle_plays_at_unity() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let signal = c.add_module(&test_modules::VOICES).unwrap();
    let level = c.add_module(&test_modules::VOICES).unwrap();
    let amp = c.add_module(&level::AMP).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(signal, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(level, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(level, param!(test_modules::VOICES, "value"), 0.5).unwrap();
    c.connect_ports(
        signal,
        output!(test_modules::VOICES, "out"),
        amp,
        input!(level::AMP, "in"),
    )
    .unwrap();
    c.connect_ports(
        level,
        output!(test_modules::VOICES, "out"),
        amp,
        input!(level::AMP, "level"),
    )
    .unwrap();
    c.connect_ports(amp, output!(level::AMP, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let sum = (0..8)
        .map(|v| {
            let input = 0.01 + v as f32 * 0.01;
            let gain = if v < 4 { 0.5 + v as f32 * 0.01 } else { 1.0 };
            input * gain
        })
        .sum::<f32>();
    let played = render(&mut parts);
    assert!((played[511] - sum).abs() < 1e-6, "{} != {sum}", played[511]);
}

/// A voice past the end of a narrower `modulator` bundle on the Ring
/// Modulator plays the module's own sine, though the input has a cable:
/// four voices of input and two of modulator leave voices 3 and 4 ringing
/// at Frequency's 100 Hz, while voices 1 and 2 take the cable (shapers.md,
/// rule 28). One voice would be mono, which every voice shares.
#[test]
fn a_voice_past_a_narrower_modulator_bundle_plays_the_own_sine() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let signal = c.add_module(&test_modules::VOICES).unwrap();
    let modulator = c.add_module(&test_modules::VOICES).unwrap();
    let ring = c.add_module(&fx::ring::RING).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(signal, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(modulator, param!(test_modules::VOICES, "voices"), 2.0).unwrap();
    c.set(modulator, param!(test_modules::VOICES, "value"), 0.5).unwrap();
    c.connect_ports(
        signal,
        output!(test_modules::VOICES, "out"),
        ring,
        input!(fx::ring::RING, "in"),
    )
    .unwrap();
    c.connect_ports(
        modulator,
        output!(test_modules::VOICES, "out"),
        ring,
        input!(fx::ring::RING, "modulator"),
    )
    .unwrap();
    c.connect_ports(ring, output!(fx::ring::RING, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let played = render(&mut parts);
    // Voice v of each source holds its value plus v hundredths.
    let cabled = 0.01 * 0.5 + 0.02 * 0.51;
    let own_voices = 0.03 + 0.04;
    // `render` returns the third buffer of 512 frames at 48 kHz.
    for (n, &sample) in played.iter().enumerate() {
        let frame = (1024 + n) as f64;
        let own = (std::f64::consts::TAU * 100.0 * frame / 48_000.0).sin();
        let expected = (cabled + own_voices * own) as f32;
        assert!((sample - expected).abs() < 1e-5, "frame {n}: {sample} != {expected}");
    }
}

/// A running `modulator` bundle that narrows from four voices to two
/// leaves voices 3 and 4 with no cable and no engine fade. Their Ring
/// copies fade from the last cable value to the own sine, so the output
/// never steps by more than the own sine moves (shapers.md, rule 28).
#[test]
fn a_narrowing_modulator_bundle_does_not_click() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let signal = c.add_module(&test_modules::VOICES).unwrap();
    let modulator = c.add_module(&test_modules::VOICES).unwrap();
    let ring = c.add_module(&fx::ring::RING).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(signal, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(modulator, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(modulator, param!(test_modules::VOICES, "value"), 0.5).unwrap();
    c.connect_ports(
        signal,
        output!(test_modules::VOICES, "out"),
        ring,
        input!(fx::ring::RING, "in"),
    )
    .unwrap();
    c.connect_ports(
        modulator,
        output!(test_modules::VOICES, "out"),
        ring,
        input!(fx::ring::RING, "modulator"),
    )
    .unwrap();
    c.connect_ports(ring, output!(fx::ring::RING, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let before = render(&mut parts);
    parts
        .controller
        .set(modulator, param!(test_modules::VOICES, "voices"), 2.0)
        .unwrap();
    parts.controller.commit().unwrap();
    let mut played = vec![before[511]];
    for _ in 0..2 {
        let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
        parts.engine.process(&mut left, &mut right);
        played.extend(left);
    }
    let step = played.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    // The own sine of voices 3 and 4 moves by at most 0.07 × 2π × 100 / 48000
    // per frame; a step to 0 would be 0.03 × 0.52 + 0.04 × 0.53 = 0.0368.
    assert!(step < 0.002, "the largest step is {step}");
}

/// Mute's gate decides only for the voices its cable carries: a voice past a
/// narrower gate bundle reads the default, counts as unplugged, and follows
/// the button (naming rule 16; ADR-0043, decision 1). The gate bundle has two
/// voices, since a one-voice cable feeds every copy (polyphony spec, rule 6).
/// The signal's voices are 0.1, 0.11, and 0.12, so each case's sum tells
/// which voices played, and the gate's are `gate` and `gate + 0.01`, both
/// high or both low.
#[test]
fn a_voice_past_a_narrower_mute_gate_follows_the_button() {
    // Gate high and button off: voices 1 and 2 are muted, voice 3 plays.
    // Gate low and button on: voices 1 and 2 play, voice 3 is muted.
    for (gate, button, want) in [(1.0f32, 0.0f32, 0.12f32), (0.0, 1.0, 0.21)] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let signal = c.add_module(&test_modules::VOICES).unwrap();
        let gates = c.add_module(&test_modules::VOICES).unwrap();
        let mute = c.add_module(&route::MUTE).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        c.set(signal, param!(test_modules::VOICES, "voices"), 3.0).unwrap();
        c.set(signal, param!(test_modules::VOICES, "value"), 0.1).unwrap();
        c.set(gates, param!(test_modules::VOICES, "voices"), 2.0).unwrap();
        c.set(gates, param!(test_modules::VOICES, "value"), gate).unwrap();
        c.set(mute, param!(route::MUTE, "mute"), button).unwrap();
        let voices_out = output!(test_modules::VOICES, "out");
        c.connect_ports(signal, voices_out, mute, input!(route::MUTE, "in"))
            .unwrap();
        c.connect_ports(gates, voices_out, mute, input!(route::MUTE, "gate"))
            .unwrap();
        c.connect_ports(mute, output!(route::MUTE, "out"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
        c.commit().unwrap();
        let played = render(&mut parts);
        assert!(
            played.iter().all(|&v| (v - want).abs() < 1e-6),
            "gate {gate}, button {button}: {} != {want}",
            played[0]
        );
    }
}
