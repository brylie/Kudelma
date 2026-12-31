//! The Oscillator's unison (oscillators.md, Unison): copies of one wave, a
//! little out of tune, that wander against each other.
//!
//! Every shape must give the same output at every block size, keep its level
//! from 1 to 8 copies, add no aliasing, change without a click, and carry its
//! copies over a schedule swap. With Unison at 1 the module plays as if it
//! had no unison, bit for bit, which the reference renders check too.

use kudelma_core::signal::pitch;
use kudelma_core::{EngineConfig, OutputSafety, create_engine, input, output, param};
use kudelma_modules::{io, level::AMP, lfo::LFO, midi::NOTE_IN, osc::OSCILLATOR, register_all, voice::MERGE};
use kudelma_test::{Harness, Signal, in_cases};
use std::f64::consts::TAU;
use std::sync::Arc;

/// The test rate.
const RATE: f64 = 48_000.0;

/// The shapes, by their numbers in the Shape list.
const SHAPES: [(&str, f32); 4] = [("Sine", 0.0), ("Triangle", 1.0), ("Saw", 2.0), ("Pulse", 3.0)];

/// The Oscillator on `shape` at `hz`, with `copies` copies.
fn oscillator(shape: f32, hz: f32, copies: f32) -> Harness {
    Harness::new(&OSCILLATOR)
        .param(param!(OSCILLATOR, "shape"), shape)
        .param(param!(OSCILLATOR, "unison"), copies)
        .input(input!(OSCILLATOR, "pitch"), Signal::constant(pitch::from_hz(hz)))
}

/// The output of `harness`.
fn out(harness: &Harness) -> Vec<f32> {
    harness.render().output(output!(OSCILLATOR, "out")).to_vec()
}

/// The root mean square of `samples`.
fn rms(samples: &[f32]) -> f64 {
    (samples.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
}

/// The largest step from one sample to the next.
fn largest_step(samples: &[f32]) -> f32 {
    samples.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
}

/// The bits of `samples`, so -0.0 and 0.0 differ.
fn bits(samples: &[f32]) -> Vec<u32> {
    samples.iter().map(|x| x.to_bits()).collect()
}

/// With one copy, the other unison settings change nothing, not one bit.
#[test]
fn one_copy_is_the_plain_wave() {
    for (name, shape) in SHAPES {
        let plain = out(&oscillator(shape, 220.0, 1.0).seconds(0.2));
        let set = oscillator(shape, 220.0, 1.0)
            .param(param!(OSCILLATOR, "detune"), 80.0)
            .param(param!(OSCILLATOR, "stereo"), 1.0)
            .param(param!(OSCILLATOR, "drift"), 1.0)
            .param(param!(OSCILLATOR, "drift_speed"), 50.0)
            .param(param!(OSCILLATOR, "seed"), 77.0)
            .seconds(0.2);
        assert_eq!(bits(&plain), bits(&out(&set)), "{name}");
    }
}

/// Every shape gives the same output at every block size, with a pitch that
/// glides, phase modulation, and every unison setting changed on the way.
#[test]
fn block_size_does_not_matter() {
    for (name, shape) in SHAPES {
        for synced in [false, true] {
            let mut harness = oscillator(shape, 220.0, 7.0)
                .input(
                    input!(OSCILLATOR, "pitch"),
                    Signal::from_fn(|i| 0.1 * (i as f32 / 4_800.0)),
                )
                .input(
                    input!(OSCILLATOR, "phase_mod"),
                    Signal::from_fn(|i| 0.3 * (TAU * 90.0 * i as f64 / RATE).sin() as f32),
                )
                .param_at(0.03, param!(OSCILLATOR, "unison"), 3.4)
                .param_at(0.04, param!(OSCILLATOR, "detune"), 40.0)
                .param_at(0.05, param!(OSCILLATOR, "drift"), 1.0)
                .param_at(0.06, param!(OSCILLATOR, "drift_speed"), 50.0)
                .param_at(0.06, param!(OSCILLATOR, "unison"), 1.0)
                .param_at(0.09, param!(OSCILLATOR, "unison"), 8.0)
                .param_at(0.11, param!(OSCILLATOR, "seed"), 9.0)
                .seconds(0.13);
            if synced {
                harness = harness.input(input!(OSCILLATOR, "sync"), Signal::phase(130.0));
            }
            harness.check_block_sizes();
            println!("{name}, synced {synced}");
        }
    }
}

/// The same with a phase cable, whose steps the copies take: Unison opens in
/// the middle of a block, closes, and opens again after the last copy is home.
#[test]
fn block_size_does_not_matter_with_a_phase_cable() {
    oscillator(0.0, 220.0, 1.0)
        .input(input!(OSCILLATOR, "phase"), Signal::phase(220.0))
        .param(param!(OSCILLATOR, "seed"), 9.0)
        .param(param!(OSCILLATOR, "detune"), 100.0)
        .param_at(100.0 / RATE, param!(OSCILLATOR, "unison"), 5.0)
        .param_at(0.1, param!(OSCILLATOR, "unison"), 1.0)
        .param_at(1.0, param!(OSCILLATOR, "unison"), 4.0)
        .param_at(1.05, param!(OSCILLATOR, "seed"), 3.0)
        .seconds(1.1)
        .check_block_sizes();
}

/// The same with an LFO on each unison setting, through the engine. Unison
/// leaves 1 and comes back to it in the middle of a block, again and again.
#[test]
fn block_size_does_not_matter_with_every_setting_modulated() {
    let render = |block: usize| -> Vec<f32> {
        let mut registry = kudelma_core::Registry::new();
        register_all(&mut registry).expect("built-ins");
        let config = EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::with_sample_rate(RATE as f32)
        };
        let mut parts = create_engine(Arc::new(registry), config);
        let c = &mut parts.controller;
        let oscillator = c.add_module(&OSCILLATOR).unwrap();
        for (key, knob, hz, depth) in [
            (param!(OSCILLATOR, "unison"), 1.0, 23.0, 0.6),
            (param!(OSCILLATOR, "detune"), 50.0, 31.0, 0.5),
            (param!(OSCILLATOR, "drift"), 0.5, 37.0, 0.5),
            (param!(OSCILLATOR, "drift_speed"), 6.0, 41.0, 0.5),
            (param!(OSCILLATOR, "seed"), 9.0, 11.0, 0.5),
        ] {
            let lfo = c.add_module(&LFO).unwrap();
            c.set(lfo, param!(LFO, "rate"), hz).unwrap();
            c.set(oscillator, key, knob).unwrap();
            c.assign(lfo, output!(LFO, "out"), oscillator, key, depth).unwrap();
        }
        let audio = c.add_module(&io::AUDIO_OUT).unwrap();
        c.connect_ports(
            oscillator,
            output!(OSCILLATOR, "out"),
            audio,
            input!(io::AUDIO_OUT, "in"),
        )
        .unwrap();
        c.commit().unwrap();
        let (mut left, mut right) = (vec![0.0; 24_000], vec![0.0; 24_000]);
        for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
            parts.engine.process(left, right);
        }
        left
    };
    let one = render(1);
    assert!(rms(&one) > 0.1, "it plays");
    for block in [7, 64, 512] {
        assert_eq!(bits(&one), bits(&render(block)), "blocks of {block}");
    }
}

/// From 1 to 8 copies, and between, the level stays within 1 dB. The detune is
/// wide, so a few seconds hold many beats.
#[test]
fn the_level_holds_from_one_copy_to_eight() {
    for (name, shape) in SHAPES {
        let level = |copies: f32| {
            rms(&out(&oscillator(shape, 440.0, copies)
                .param(param!(OSCILLATOR, "detune"), 60.0)
                .seconds(4.0)))
        };
        let one = level(1.0);
        for copies in [1.5, 2.0, 2.5, 3.0, 4.5, 6.0, 7.4, 8.0] {
            let db = 20.0 * (level(copies) / one).log10();
            assert!(db.abs() < 1.0, "{name}: {copies} copies play at {db:.2} dB");
        }
    }
}

/// The first moment of a note is not a peak where every copy adds up: on
/// every voice, the first 10 ms stay near the level of a plain wave.
#[test]
fn a_note_does_not_start_with_every_copy_together() {
    let mut loudest = 0.0_f64;
    for voice in 1..=8 {
        let start = oscillator(2.0, 440.0, 8.0).voice(voice, 8).seconds(0.01);
        loudest = loudest.max(rms(&out(&start)));
    }
    let plain = rms(&out(&oscillator(2.0, 440.0, 1.0).seconds(0.01)));
    // All eight together would play √8 = 2.83 times as loud.
    assert!(loudest < 2.0 * plain, "{loudest} against {plain}");
}

/// The power of `samples` below `hz`, over all of their power, from a Hann
/// window and a direct transform at every bin of its length.
fn share_below(samples: &[f32], hz: usize) -> f64 {
    let n = samples.len() as f64;
    let windowed: Vec<f64> = samples
        .iter()
        .enumerate()
        .map(|(i, &x)| f64::from(x) * (0.5 - 0.5 * (TAU * i as f64 / n).cos()))
        .collect();
    let total: f64 = windowed.iter().map(|x| x * x).sum::<f64>() * n / 2.0;
    // The bins from 20 Hz to `hz`.
    let bin = |hz: usize| (hz as f64 * n / RATE).round() as usize;
    let below: f64 = (bin(20)..bin(hz))
        .map(|bin| {
            // Goertzel's recurrence for one bin.
            let k = 2.0 * (TAU * bin as f64 / n).cos();
            let (mut a, mut b) = (0.0, 0.0);
            for &x in &windowed {
                (a, b) = (x + k * a - b, a);
            }
            a * a + b * b - k * a * b
        })
        .sum();
    below / total
}

/// Eight detuned copies of a high note alias no more than one: what stands
/// under the note, where no harmonic is, stays as low.
#[test]
fn copies_add_no_aliasing() {
    for (name, shape) in [("Saw", 2.0), ("Pulse", 3.0)] {
        // One second, so a transform bin is one hertz wide.
        let share = |copies: f32| share_below(&out(&oscillator(shape, 3_521.0, copies).seconds(1.0)), 3_000);
        let (one, eight) = (share(1.0), share(8.0));
        println!("{name}: one {one:e}, eight {eight:e}");
        assert!(eight < one.max(1e-9) * 1.5, "{name}: {eight:e} against {one:e}");
    }
}

/// With hard sync the copies restart as one filtered edge, so eight of them
/// alias no more than one does. How much one does depends on where in its cycle
/// it is cut, so the worst of four places stands for it. With no detune the
/// copies stand still, and every partial is one of the 3521 Hz master's.
fn synced_copies_are_clean(name: &str, shape: f32) {
    let share = |copies: f32, place: f32| {
        let synced = oscillator(shape, 5_000.0, copies)
            .param(param!(OSCILLATOR, "detune"), 0.0)
            .param(param!(OSCILLATOR, "drift"), 0.0)
            .input(input!(OSCILLATOR, "sync"), Signal::phase(3_521.0))
            .input(input!(OSCILLATOR, "phase_mod"), Signal::constant(place))
            .seconds(0.5);
        share_below(&out(&synced), 3_000)
    };
    let places: Vec<f64> = (0..4).map(|k| share(1.0, k as f32 / 8.0)).collect();
    let (one, eight) = (places.iter().fold(0.0, |a: f64, &b| a.max(b)), share(8.0, 0.0));
    println!("{name}: one {places:?}, eight {eight:.1e}");
    assert!(eight < one * 1.5, "{name}: {eight:e} against {one:e}");
}

/// [`synced_copies_are_clean`] for each shape, one test each.
mod synced_copies_add_no_aliasing {
    use super::synced_copies_are_clean;

    /// A sine.
    #[test]
    fn sine() {
        synced_copies_are_clean("Sine", 0.0);
    }

    /// A saw.
    #[test]
    fn saw() {
        synced_copies_are_clean("Saw", 2.0);
    }
}

/// The size of each tone from 20 Hz to 3 kHz, 4 Hz apart, in a quarter of a
/// second at `rate`, from a Hann window.
fn lows(samples: &[f32], rate: f64) -> Vec<f64> {
    let n = samples.len() as f64;
    let hann = |i: usize| 1.0 - (TAU * i as f64 / n).cos();
    let windowed: Vec<f64> = samples
        .iter()
        .enumerate()
        .map(|(i, &x)| f64::from(x) * hann(i))
        .collect();
    (5..750)
        .map(|bin| {
            let turn = TAU * f64::from(bin * 4) / rate;
            let k = 2.0 * turn.cos();
            let (mut a, mut b) = (0.0, 0.0);
            for &x in &windowed {
                (a, b) = (x + k * a - b, a);
            }
            2.0 * (a * a + b * b - k * a * b).max(0.0).sqrt() / n
        })
        .collect()
}

/// The same with a detune, whose copies move against the master. The sum
/// then holds slow tones of its own below the master, which are no aliasing, so
/// this takes what stands there beside a render at four times the rate.
fn detuned_adds_no_aliasing((name, shape): (&str, f32)) {
    let folded = |copies: f32, place: f32| {
        let at = |rate: f64| {
            let synced = oscillator(shape, 5_000.0, copies)
                .sample_rate(rate as f32)
                .param(param!(OSCILLATOR, "detune"), 50.0)
                .param(param!(OSCILLATOR, "drift"), 0.0)
                .input(input!(OSCILLATOR, "sync"), Signal::phase(3_521.0))
                .input(input!(OSCILLATOR, "phase_mod"), Signal::constant(place))
                .seconds(0.25);
            lows(&out(&synced), rate)
        };
        let (here, above) = (at(RATE), at(4.0 * RATE));
        here.iter()
            .zip(&above)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let places: Vec<f64> = (0..4).map(|k| folded(1.0, k as f32 / 8.0)).collect();
    let (one, eight) = (places.iter().fold(0.0, |a: f64, &b| a.max(b)), folded(8.0, 0.0));
    println!("{name}: one {places:?}, eight {eight:.1e}");
    assert!(eight < one * 1.5, "{name}: {eight:e} against {one:e}");
}

in_cases!(
    /// [`detuned_adds_no_aliasing`] on the smoothest shape and the sharpest.
    synced_and_detuned_copies_add_no_aliasing,
    detuned_adds_no_aliasing,
    { sine = ("Sine", 0.0), saw = ("Saw", 2.0) }
);

/// No change of a unison setting on a sine steps farther than the sine and
/// its copies do by themselves.
#[test]
fn a_change_does_not_click() {
    let steady = largest_step(&out(&oscillator(0.0, 110.0, 1.0).seconds(0.1)));
    for (key, values) in [
        (param!(OSCILLATOR, "unison"), [1.0, 8.0, 2.0]),
        (param!(OSCILLATOR, "unison"), [8.0, 1.0, 3.0]),
        (param!(OSCILLATOR, "detune"), [0.0, 100.0, 5.0]),
        (param!(OSCILLATOR, "drift"), [0.0, 1.0, 0.0]),
        (param!(OSCILLATOR, "drift_speed"), [0.5, 50.0, 1.5]),
        (param!(OSCILLATOR, "seed"), [1.0, 9.0, 77.0]),
    ] {
        let changed = oscillator(0.0, 110.0, 5.0)
            .param(key, values[0])
            .param_at(0.1, key, values[1])
            .param_at(0.2, key, values[2])
            .seconds(0.3);
        let step = largest_step(&out(&changed));
        // Eight copies in line would step √8 times as far.
        assert!(step < 3.0 * steady, "{key}: a step of {step}, steady {steady}");
    }
}

/// Going back to one copy ends on the plain wave, bit for bit, once the last
/// copy has crept home.
#[test]
fn back_to_one_copy_is_the_plain_wave_again() {
    let plain = out(&oscillator(2.0, 440.0, 1.0).seconds(0.7));
    let back = out(&oscillator(2.0, 440.0, 7.0)
        .param_at(0.1, param!(OSCILLATOR, "unison"), 1.0)
        .seconds(0.7));
    // Half a cycle at 5 cents of 440 Hz takes 0.4 s.
    let settled = (0.6 * RATE) as usize;
    assert_eq!(bits(&plain[settled..]), bits(&back[settled..]));
}

/// Another voice, another seed, and another count each play their own way,
/// and the same ones play the same bits.
#[test]
fn seeds_and_voices_differ() {
    let of = |seed: f32, voice: usize| {
        out(&oscillator(2.0, 220.0, 5.0)
            .param(param!(OSCILLATOR, "seed"), seed)
            .voice(voice, 4)
            .seconds(0.05))
    };
    let first = of(1.0, 1);
    assert_eq!(bits(&first), bits(&of(1.0, 1)));
    assert_ne!(first, of(2.0, 1));
    assert_ne!(first, of(1.0, 2));
}

/// A copy of the state goes on with the same bits: with one copy part
/// way in, and with every copy full.
#[test]
fn state_survives_a_swap() {
    for copies in [3.4, 8.0] {
        let harness = oscillator(2.0, 220.0, copies).seconds(0.3);
        assert!(harness.check_copy_state(9_001), "{copies} copies");
    }
}

/// A reset starts the copies at their first places again.
#[test]
fn a_reset_starts_the_same_again() {
    oscillator(2.0, 220.0, 7.0).seconds(0.2).check_reset();
}

/// The copies are detuned by the speed of a phase cable: at a cable's speed
/// they beat as they do at the own phase's, and a cable that stands still
/// holds them still.
#[test]
fn a_phase_cable_carries_the_copies() {
    let still = out(&oscillator(0.0, 220.0, 5.0)
        .input(input!(OSCILLATOR, "phase"), Signal::constant(0.2))
        .seconds(0.3));
    assert!(still.iter().all(|x| x.to_bits() == still[0].to_bits()), "it moved");

    // The level over time shows the beats. A Phase Generator in front gives
    // the same ones, one sample apart at the most.
    let own = out(&oscillator(0.0, 220.0, 5.0).seconds(1.0));
    let cabled = out(&oscillator(0.0, 220.0, 5.0)
        .input(input!(OSCILLATOR, "phase"), Signal::phase(220.0))
        .seconds(1.0));
    let apart = own.iter().zip(&cabled).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    assert!(apart < 2e-3, "{apart} apart");
}

/// A phase cable that jumps back, as a sequencer's does at its reset, takes
/// the copies back with it: after 400 rounds they stand as after the first. A
/// jump of more than half a cycle is the shorter way round a wrap, so it moves
/// them on, as each cycle of a phase does.
#[test]
fn a_phase_that_jumps_does_not_pull_the_copies_apart() {
    const ROUND: usize = 120;
    for (top, back) in [(0.3, true), (0.45, true), (0.7, false)] {
        let y = out(&oscillator(0.0, 220.0, 7.0)
            .param(param!(OSCILLATOR, "detune"), 100.0)
            .param(param!(OSCILLATOR, "drift"), 0.0)
            .input(
                input!(OSCILLATOR, "phase"),
                Signal::from_fn(move |i| top * (i % ROUND) as f32 / ROUND as f32),
            )
            .seconds(1.0));
        let (first, last) = (&y[ROUND..2 * ROUND], &y[398 * ROUND..399 * ROUND]);
        let apart = first.iter().zip(last).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert_eq!(apart < 1e-4, back, "up to {top}: {apart} apart");
    }
}

/// A `sync` cable that never wraps plays the same bits as none, and one that
/// wraps restarts the pitch but not the places of the copies, so the synced
/// tone still moves.
#[test]
fn sync_restarts_the_phase_and_not_the_copies() {
    let free = out(&oscillator(2.0, 220.0, 5.0).seconds(0.2));
    let held = oscillator(2.0, 220.0, 5.0)
        .input(input!(OSCILLATOR, "sync"), Signal::constant(0.0))
        .seconds(0.2);
    assert_eq!(bits(&free), bits(&out(&held)));

    // A master of 100 Hz makes a wave of 480 samples. One copy repeats it.
    let synced = |copies: f32| {
        let y = out(&oscillator(2.0, 270.0, copies)
            .input(input!(OSCILLATOR, "sync"), Signal::phase(100.0))
            .seconds(1.0));
        let (first, last) = (&y[4_800..5_280], &y[43_200..43_680]);
        let apart: Vec<f32> = first.iter().zip(last).map(|(a, b)| a - b).collect();
        rms(&apart) / rms(first)
    };
    assert!(synced(1.0) < 0.05, "one copy moved by {}", synced(1.0));
    assert!(synced(5.0) > 0.2, "five copies moved by {}", synced(5.0));
}

/// Unison sweeps from 1 to 8 with no step: the largest move from one sample
/// to the next stays that of the copies themselves, and the level holds.
#[test]
fn a_sweep_opens_smoothly() {
    let mut sweep = oscillator(0.0, 110.0, 1.0)
        .param(param!(OSCILLATOR, "detune"), 60.0)
        .seconds(8.0);
    for step in 0..700 {
        let at = 0.5 + f64::from(step) * 0.01;
        sweep = sweep.param_at(at, param!(OSCILLATOR, "unison"), 1.0 + step as f32 / 100.0);
    }
    let y = out(&sweep);
    let steady = largest_step(&y[..20_000]);
    // In each tenth of a second, the most eight sines could move is √8 times.
    assert!(largest_step(&y) < 2.9 * steady, "{} for {steady}", largest_step(&y));
}

/// The same patch gives the same bits each time it plays.
#[test]
fn the_same_note_twice_is_the_same_bits() {
    let harness = oscillator(3.0, 330.0, 6.0).seconds(0.2);
    assert_eq!(bits(&out(&harness)), bits(&out(&harness)));
}

/// The left over the right of eight voices on one note with 7 copies at full
/// Stereo, in decibels, over 20 seconds.
fn lean_of_eight_voices(seed: f32) -> f64 {
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(RATE as f32)
    };
    let mut parts = create_engine(kudelma_modules::registry(), config);
    let c = &mut parts.controller;
    // No note comes in, so all eight voices rest at one pitch.
    let note = c.add_module(&NOTE_IN).unwrap();
    c.set(note, param!(NOTE_IN, "voices"), 8.0).unwrap();
    let oscillator = c.add_module(&OSCILLATOR).unwrap();
    for (knob, value) in [
        (param!(OSCILLATOR, "unison"), 7.0),
        (param!(OSCILLATOR, "stereo"), 1.0),
        (param!(OSCILLATOR, "seed"), seed),
    ] {
        c.set(oscillator, knob, value).unwrap();
    }
    let sum = c.add_module(&MERGE).unwrap();
    let quiet = c.add_module(&AMP).unwrap();
    c.set(quiet, param!(AMP, "gain"), 0.05).unwrap();
    let speakers = c.add_module(&io::AUDIO_OUT).unwrap();
    for (from, output, to, input) in [
        (note, output!(NOTE_IN, "pitch"), oscillator, input!(OSCILLATOR, "pitch")),
        (oscillator, output!(OSCILLATOR, "out"), sum, input!(MERGE, "in")),
        (sum, output!(MERGE, "out"), quiet, input!(AMP, "in")),
        (quiet, output!(AMP, "out"), speakers, input!(io::AUDIO_OUT, "in")),
    ] {
        c.connect_ports(from, output, to, input).unwrap();
    }
    c.commit().unwrap();
    let mut power = [0.0; 2];
    for _ in 0..20 * RATE as usize / 512 {
        let mut sides = [[0.0; 512]; 2];
        let [left, right] = &mut sides;
        parts.engine.process(left, right);
        for (power, side) in power.iter_mut().zip(&sides) {
            *power += side.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>();
        }
    }
    assert!(power[0] > 0.0);
    10.0 * (power[0] / power[1]).log10()
}

/// Voices on one note share a copy that starts in step. As every second voice
/// is mirrored, it does not pull the sound to one side.
fn stays_in_the_middle(seed: f32) {
    let lean = lean_of_eight_voices(seed);
    assert!(lean.abs() < 1.5, "seed {seed}: {lean} dB");
}

in_cases!(
    /// [`stays_in_the_middle`] with three seeds.
    voices_on_one_note_stay_in_the_middle,
    stays_in_the_middle,
    { first = 1.0, second = 2.0, third = 3.0 }
);
