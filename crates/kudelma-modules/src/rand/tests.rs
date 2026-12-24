use super::*;
use kudelma_core::ModuleConfig;
use kudelma_core::testing::run;

/// Runs the module over the inputs in blocks of `block` frames.
fn process(mode: f32, input: &[f32], trigger: &[f32], block: usize) -> Vec<f32> {
    let ModuleRole::Dsp(create) = SAMPLE_HOLD.role else {
        unreachable!()
    };
    let mut m = create(&ModuleConfig {
        sample_rate: 48_000.0,
        max_block: block,
    });
    m.set_param(0, mode);
    m.reset();
    let mut out = vec![0.0; input.len()];
    for start in (0..input.len()).step_by(block) {
        let end = (start + block).min(input.len());
        run(
            m.as_mut(),
            48_000.0,
            &[&input[start..end], &trigger[start..end]],
            &[true, true],
            &mut [&mut out[start..end]],
            &[],
        );
    }
    out
}

/// Sample takes the input on the frame of the rising edge, at any block
/// size; Track follows the input while the trigger is high.
#[test]
fn samples_on_the_edge_and_tracks_while_high() {
    let input: Vec<f32> = (0..12).map(|i| i as f32).collect();
    let mut trigger = vec![0.0; 12];
    trigger[3..6].fill(1.0);
    trigger[9] = 1.0;
    let sampled = [0.0, 0.0, 0.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 9.0, 9.0, 9.0];
    let tracked = [0.0, 0.0, 0.0, 3.0, 4.0, 5.0, 5.0, 5.0, 5.0, 9.0, 9.0, 9.0];
    for block in [1, 5, 12] {
        assert_eq!(process(0.0, &input, &trigger, block), sampled, "sample, block {block}");
        assert_eq!(process(1.0, &input, &trigger, block), tracked, "track, block {block}");
    }
}

/// A stream's word holds the seed, side, lane, and voice below the module's
/// key, and different voices, sides, and lanes give different streams.
#[test]
fn voice_streams_have_distinct_identity_bits() {
    // Random uses one lane; two are declared here to check the lane bits.
    let streams = Streams::of(&RANDOM, 2);
    let key = u64::from(key_of(RANDOM.id)) << 32;
    let fold = kudelma_dsp::random::fold_wide;
    assert_eq!(streams.word(42, 0, 0), fold(key | 42));
    assert_eq!(RANDOM_STREAMS.word(42, 0, 0), fold(key | 42));
    assert_eq!(streams.word(42, 1, 1), fold(key | 42 | 1 << 16 | 1 << 17));
    assert_eq!(streams.word(42, 2, 0), fold(key | 42 | 1 << 24));
    let mut words = Vec::new();
    for voice in 0..16 {
        for side in 0..2 {
            for lane in 0..2 {
                let next = streams.word(42, voice * 2 + side, lane);
                assert!(!words.contains(&next));
                words.push(next);
            }
        }
    }
}

/// The key is the 32-bit FNV-1a hash of the ID: its published start value
/// for no bytes, and a published result for "a".
#[test]
fn a_key_is_the_ids_fnv_hash() {
    assert_eq!(key_of(""), 0x811C_9DC5);
    assert_eq!(key_of("a"), 0xE40C_292C);
}

/// Two modules at the same seed, side, and lane draw different numbers.
#[test]
fn modules_draw_apart_at_the_same_seed() {
    assert_ne!(RANDOM_STREAMS.rng(1, 0, 0), CHANCE_STREAMS.rng(1, 0, 0));
}
