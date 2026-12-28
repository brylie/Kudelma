//! Tests of the Bit Reducer's face.

use super::*;

/// The default parameters with `values` set.
fn params(values: &[(usize, f32)]) -> Vec<f32> {
    let mut params: Vec<f32> = REDUCER.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in values {
        params[index] = value;
    }
    params
}

/// The rates the tests sweep, low to high over the knob.
const RATES: [f32; 7] = [20.0, 100.0, 500.0, 2_000.0, 8_000.0, 30_000.0, 96_000.0];

/// The knob's place, in bits, at which the picture draws `drawn` bits.
fn bits_for(drawn: f32) -> f32 {
    let most = REDUCER.params[Reducer::BITS].max;
    TRUE_BITS * (most / TRUE_BITS).powf((drawn - TRUE_BITS) / (MOST_DRAWN - TRUE_BITS))
}

/// Where the drawn bits are whole, every level is a whole number of steps, and
/// the picture never leaves the half wave's range at any setting.
#[test]
fn the_levels_are_whole_steps() {
    for rate in RATES {
        for (bits, whole) in [(1.0, Some(1)), (2.0, Some(2)), (8.0, None), (24.0, Some(5))] {
            let params = params(&[(Reducer::BITS, bits), (Reducer::RATE, rate), (Reducer::JITTER, 1.0)]);
            for i in 0..500 {
                let y = stepped(&params, i as f32 / 500.0);
                assert!((0.0..=1.0).contains(&y), "{bits} {rate}: {y}");
                let Some(whole) = whole else { continue };
                let steps = y / step_size(whole as f32);
                assert!((steps - steps.round()).abs() < 1e-3, "{bits} {rate}: {y}");
            }
        }
    }
}

/// While Bits turns, no level jumps: over a turn of a hundredth of a drawn bit
/// each moves by less than a hundredth of a step, and between two whole
/// numbers of drawn bits it moves one way only.
#[test]
fn a_turn_of_bits_moves_every_level_calmly() {
    for rate in RATES {
        let drawn = |bits: f32| Drawn::new(&params(&[(Reducer::BITS, bits), (Reducer::RATE, rate)]));
        for whole in 2..5 {
            for index in -4..=4 {
                let levels: Vec<f32> = (0..=100)
                    .map(|i| drawn(bits_for(whole as f32 + i as f32 / 100.0)).value(index))
                    .collect();
                let step = step_size(whole as f32);
                let moves: Vec<f32> = levels.windows(2).map(|pair| pair[1] - pair[0]).collect();
                assert!(
                    moves.iter().all(|by| by.abs() < 0.01 * step),
                    "{rate} {whole} {index}: {levels:?}"
                );
                let one_way = moves.iter().all(|&by| by > -1e-5) || moves.iter().all(|&by| by < 1e-5);
                assert!(one_way, "{rate} {whole} {index}: {levels:?}");
            }
        }
    }
}

/// The handle stands at the last step up to the top: the wave is at the top
/// or near it just after, and lower just before.
#[test]
fn the_handle_stands_on_a_step() {
    for bits in [1.0, 2.0, 8.0, 16.0, 24.0] {
        for rate in RATES {
            for jitter in [0.0, 1.0] {
                let params = params(&[(Reducer::BITS, bits), (Reducer::RATE, rate), (Reducer::JITTER, jitter)]);
                let [x, y] = corner(&params, 0);
                assert!((0.0..=0.5).contains(&x), "{bits} {rate} {jitter}: {x}");
                let (before, after) = (stepped(&params, x - 1e-3), stepped(&params, x + 1e-3));
                // A handle held at the edge has no step on the plot.
                assert!(
                    y < after && (x == 0.0 || before < after),
                    "{bits} {rate} {jitter}: {before} {y} {after}"
                );
            }
        }
    }
}

/// From 5 bits up a higher rate always moves the handle right, and at any
/// rate more bits always move it up, for every small turn of either knob.
#[test]
fn the_handle_follows_the_knobs() {
    for bits in [5.0, 8.0, 16.0, 24.0] {
        let places: Vec<f32> = (0..=100)
            .map(|i| 20.0 * 4_800.0_f32.powf(i as f32 / 100.0))
            .map(|rate| corner(&params(&[(Reducer::BITS, bits), (Reducer::RATE, rate)]), 0)[0])
            .collect();
        assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{bits}: {places:?}");
    }
    for rate in RATES {
        let heights: Vec<f32> = (0..=92)
            .map(|i| 1.0 + i as f32 * 0.25)
            .map(|bits| corner(&params(&[(Reducer::BITS, bits), (Reducer::RATE, rate)]), 0)[1])
            .collect();
        assert!(heights.windows(2).all(|pair| pair[0] < pair[1]), "{rate}: {heights:?}");
    }
}

/// Jitter makes the holds uneven and keeps their order; without it they are
/// even.
#[test]
fn jitter_makes_the_holds_uneven() {
    let widths = |jitter: f32| -> Vec<f32> {
        let drawn = Drawn::new(&params(&[(Reducer::JITTER, jitter)]));
        (-3..3)
            .map(|i| (drawn.start(i + 1) - drawn.start(i)) / drawn.hold)
            .collect()
    };
    assert!(widths(0.0).iter().all(|w| (w - 1.0).abs() < 1e-4));
    let uneven = widths(1.0);
    assert!(uneven.iter().all(|&w| w > 0.0), "{uneven:?}");
    assert!(uneven.iter().any(|w| (w - 1.0).abs() > 0.1), "{uneven:?}");
}

/// Smooth rounds the corners: just after a step the wave is still between
/// the two levels.
#[test]
fn smooth_rounds_the_corners() {
    let soft = params(&[(Reducer::SMOOTH, 1.0)]);
    let drawn = Drawn::new(&soft);
    let [x, _] = corner(&soft, 0);
    let index = drawn.hold_at(x + 1e-3);
    let (from, to) = (drawn.value(index - 1), drawn.value(index));
    let y = stepped(&soft, x + 0.1 * drawn.hold);
    assert!(from < y && y < to, "{from} {y} {to}");
}

/// The row says Rate and Bits as their knobs do.
#[test]
fn the_row_says_rate_and_bits_as_the_knobs_do() {
    let say = |values: &[(usize, f32)]| {
        words(&PanelRead {
            data: &[],
            displays: &[],
            params: &params(values),
            tempo: 120.0,
            quarters_per_bar: 4.0,
            inputs_cabled: 0,
            link: None,
        })
    };
    assert_eq!(say(&[]), "Rate 8.0 kHz  Bits 8");
    assert_eq!(say(&[(Reducer::BITS, 2.0)]), "Rate 8.0 kHz  Bits 2");
    assert_eq!(
        say(&[(Reducer::BITS, 3.0), (Reducer::RATE, 500.0)]),
        "Rate 500 Hz  Bits 3"
    );
}
