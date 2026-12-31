//! An output that nothing reads may be skipped (`PortIo::is_read`). A patch
//! that starts to read it while it plays must get the same bits as if
//! something had read it all along.

use kudelma_core::{EngineConfig, EngineParts, ModuleId, OutputSafety, ProbeKind, create_engine, input, output, param};
use kudelma_modules::{env, io, level, lfo, math};

/// The sample rate of these tests.
const RATE: f32 = 48_000.0;

/// How many frames each run lasts.
const FRAMES: usize = 6_000;

/// The frame where the patch starts to read the skipped outputs.
///
/// The LFO is 0.66 of the way through its cycle here, so the third wave, half
/// a cycle ahead, is high on most shapes.
const AT: usize = 3_500;

/// The four waves of an LFO.
fn waves() -> [kudelma_core::OutputKey; 4] {
    [
        output!(lfo::LFO, "out"),
        output!(lfo::LFO, "out90"),
        output!(lfo::LFO, "out180"),
        output!(lfo::LFO, "out270"),
    ]
}

/// An LFO of shape `shape` whose first wave plays. The other waves have a
/// scope each when `watched`, so they are read from the start.
/// Returns the engine, the LFO, an Add that plays beside it, and an Envelope
/// that feeds the Add and waits for a gate.
fn patch(shape: f32, watched: bool) -> (EngineParts, ModuleId, ModuleId, ModuleId) {
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(RATE)
    };
    let mut parts = create_engine(kudelma_modules::registry(), config);
    let c = &mut parts.controller;
    let lfo = c.add_module(&lfo::LFO).unwrap();
    c.set(lfo, param!(lfo::LFO, "shape"), shape).unwrap();
    c.set(lfo, param!(lfo::LFO, "rate"), 9.0).unwrap();
    // Each way to a speaker is quiet, so the sum stays below the final clip.
    let [first, second] = [(); 2].map(|()| {
        let quiet = c.add_module(&level::SCALE).unwrap();
        c.set(quiet, param!(level::SCALE, "depth"), 0.2).unwrap();
        let speaker = c.add_module(&io::AUDIO_OUT).unwrap();
        c.connect_ports(
            quiet,
            output!(level::SCALE, "out"),
            speaker,
            input!(io::AUDIO_OUT, "in"),
        )
        .unwrap();
        quiet
    });
    let envelope = c.add_module(&env::ENVELOPE).unwrap();
    let sum = c.add_module(&math::ADD).unwrap();
    c.connect_ports(lfo, waves()[0], first, input!(level::SCALE, "in"))
        .unwrap();
    c.connect_ports(sum, output!(math::ADD, "out"), second, input!(level::SCALE, "in"))
        .unwrap();
    c.connect_ports(envelope, output!(env::ENVELOPE, "out"), sum, input!(math::ADD, "b"))
        .unwrap();
    if watched {
        for wave in &waves()[1..] {
            let output = c.output(lfo, *wave).unwrap();
            c.add_probe(output, ProbeKind::Scope).unwrap();
        }
    }
    c.commit().unwrap();
    (parts, lfo, sum, envelope)
}

/// The left side of `frames` frames in host buffers of up to `block`.
fn play(parts: &mut EngineParts, frames: usize, block: usize) -> Vec<f32> {
    let mut left = vec![0.0; frames];
    let mut right = vec![0.0; frames];
    for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        parts.engine.process(left, right);
    }
    left
}

/// Plays, then patches the second wave into the sum, and the third into the
/// gate of the Envelope through a new unit delay. The delay starts with the
/// wave's last frame before the change, and a gate switches with no fade, so
/// the Envelope starts a frame late if that frame was skipped too.
fn patched_while_playing(shape: f32, watched: bool, block: usize) -> Vec<f32> {
    let (mut parts, lfo, sum, envelope) = patch(shape, watched);
    let mut played = play(&mut parts, AT, block);
    let c = &mut parts.controller;
    let delay = c.add_module(&io::UNIT_DELAY).unwrap();
    c.connect_ports(lfo, waves()[1], sum, input!(math::ADD, "a")).unwrap();
    c.connect_ports(lfo, waves()[2], delay, input!(io::UNIT_DELAY, "in"))
        .unwrap();
    c.connect_ports(
        delay,
        output!(io::UNIT_DELAY, "out"),
        envelope,
        input!(env::ENVELOPE, "gate"),
    )
    .unwrap();
    c.commit().unwrap();
    played.extend(play(&mut parts, FRAMES - AT, block));
    played
}

/// A wave that nothing read is right from the frame a cable takes it, at every
/// slow shape and buffer size.
#[test]
fn a_skipped_wave_is_right_when_a_cable_takes_it() {
    for shape in [0.0, 1.0, 2.0, 3.0, 4.0] {
        for block in [1, 64, 77, 512] {
            let skipped = patched_while_playing(shape, false, block);
            let read = patched_while_playing(shape, true, block);
            let bits = |played: &[f32]| played.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert!(read[AT..].iter().any(|x| x.abs() > 0.1), "it plays");
            assert!(bits(&skipped) == bits(&read), "shape {shape}, buffers of {block}");
        }
    }
}
