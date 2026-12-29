//! Glide with many voices (`docs/design/glide.md`). What one voice does is
//! tested with the module and with its algorithm.

use kudelma_core::{EngineConfig, EngineParts, ModuleId, OutputSafety, Registry, create_engine, input, output, param};
use kudelma_modules::lfo::LFO;
use kudelma_modules::math::{ADD, MUL};
use kudelma_modules::test_modules::VOICES;
use kudelma_modules::{io, logic::COMPARE, pitch::GLIDE, register_all, test_modules, voice::SPLIT};
use std::sync::Arc;

/// Voices that stand 0.01 apart and get a new note, 0.2 lower, when a square
/// wave falls, in the 10th block. They go into a Glide and then to Audio Out,
/// which gives their sum.
struct Chord {
    parts: EngineParts,
    source: ModuleId,
}

impl Chord {
    /// The chord with this many voices and slides of `time` seconds. With
    /// `last_two`, only voices 4 and 5 get a new note. With `heard`, only that
    /// voice reaches Audio Out.
    fn new(voices: f32, time: f32, last_two: bool, heard: Option<usize>) -> Self {
        let mut registry = Registry::new();
        register_all(&mut registry).unwrap();
        test_modules::register(&mut registry).unwrap();
        let config = EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::default()
        };
        let mut parts = create_engine(Arc::new(registry), config);
        let c = &mut parts.controller;
        let [wave, source, high, share, add, glide, split, out] =
            [&LFO, &VOICES, &COMPARE, &MUL, &ADD, &GLIDE, &SPLIT, &io::AUDIO_OUT].map(|d| c.add_module(d).unwrap());
        c.set(wave, param!(LFO, "shape"), 4.0).unwrap();
        c.set(wave, param!(LFO, "rate"), 5.0).unwrap();
        c.set(wave, param!(LFO, "amount"), 0.1).unwrap();
        c.set(high, param!(COMPARE, "threshold"), if last_two { 0.035 } else { 0.0 })
            .unwrap();
        c.set(glide, param!(GLIDE, "time"), time).unwrap();
        c.set(source, param!(VOICES, "voices"), voices).unwrap();
        c.set(split, param!(SPLIT, "first"), heard.unwrap_or(1) as f32).unwrap();
        for (from, to) in [
            ((source, output!(VOICES, "out")), (high, input!(COMPARE, "a"))),
            ((high, output!(COMPARE, "gate")), (share, input!(MUL, "a"))),
            ((wave, output!(LFO, "out")), (share, input!(MUL, "b"))),
            ((source, output!(VOICES, "out")), (add, input!(ADD, "a"))),
            ((share, output!(MUL, "out")), (add, input!(ADD, "b"))),
            ((add, output!(ADD, "out")), (glide, input!(GLIDE, "pitch"))),
            ((glide, output!(GLIDE, "pitch")), (split, input!(SPLIT, "in"))),
        ] {
            c.connect_ports(from.0, from.1, to.0, to.1).unwrap();
        }
        let (last, port) = match heard {
            Some(_) => (split, output!(SPLIT, "out1")),
            None => (glide, output!(GLIDE, "pitch")),
        };
        c.connect_ports(last, port, out, input!(io::AUDIO_OUT, "in")).unwrap();
        c.commit().unwrap();
        Self { parts, source }
    }

    /// Changes the number of voices.
    fn set_voices(&mut self, voices: f32) {
        let c = &mut self.parts.controller;
        c.set(self.source, param!(VOICES, "voices"), voices).unwrap();
    }

    /// What is heard in the next `blocks` blocks.
    fn play(&mut self, blocks: usize) -> Vec<f32> {
        let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
        let mut heard = Vec::new();
        for _ in 0..blocks {
            self.parts.engine.process(&mut left, &mut right);
            heard.extend(left);
        }
        heard
    }

    /// The last value of [`Chord::play`].
    fn after(&mut self, blocks: usize) -> f32 {
        self.play(blocks)[blocks * 512 - 1]
    }
}

/// In a chord of five voices, two get a new note. Those two slide and arrive
/// on the same frame. The other three do not move at all.
#[test]
fn only_the_voices_with_a_new_note_move() {
    let mut arrived = Vec::new();
    for voice in 1..=5 {
        let mut chord = Chord::new(5.0, 0.05, true, Some(voice));
        // The engine's own fade-in is over after 8 blocks, and the slide of
        // 2400 frames is over before the wave rises again.
        chord.play(8);
        let heard = chord.play(9);
        let (first, last) = (heard[0], heard[heard.len() - 1]);
        let still = heard.iter().all(|pitch| pitch.to_bits() == first.to_bits());
        assert_eq!(still, voice <= 3, "voice {voice}");
        if !still {
            assert!((first - last - 0.2).abs() < 1e-6, "voice {voice}: {first} to {last}");
            let leaves = heard.iter().position(|&pitch| pitch != first).unwrap();
            let arrives = heard.iter().position(|&pitch| pitch == last).unwrap();
            assert_eq!(arrives - leaves, 2_399, "voice {voice}");
            arrived.push(arrives);
        }
    }
    assert_eq!(arrived[0], arrived[1], "both arrive together");
}

/// The number of voices drops and grows again during a slide. The voices that
/// stay go on as if nothing had happened. A voice that comes back starts at
/// its own new note, and not where it was on its way.
#[test]
fn voices_come_and_go_during_a_slide() {
    let (mut chord, mut two) = (Chord::new(4.0, 1.0, false, None), Chord::new(2.0, 1.0, false, None));
    let (start, _) = (chord.after(8), two.after(8));
    assert!((start - 0.5).abs() < 1e-5, "four voices, 0.1 up: {start}");
    let (sliding, _) = (chord.after(4), two.after(4));
    assert!(sliding > 0.4 && sliding < 0.499, "on their way: {sliding}");
    chord.set_voices(2.0);
    assert_eq!(chord.after(2).to_bits(), two.after(2).to_bits(), "the two that stay");
    chord.set_voices(4.0);
    let (four, stayed) = (chord.after(3), two.after(3));
    let back = four - stayed;
    assert!((back - (0.03 + 0.04 - 0.2)).abs() < 1e-5, "voices 3 and 4: {back}");
}
