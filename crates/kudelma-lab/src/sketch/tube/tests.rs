//! Pulse responses of the tube on its own.

use super::*;

/// Each reflection spreads a pulse about the same instant, also across the
/// ring boundary. The sum is one, so only the separate loss removes energy
/// from a constant signal.
#[test]
fn a_reflection_has_no_extra_delay() {
    for read in [Wave::reflected, Wave::narrow] {
        let mut wave = Wave::new();
        for _ in 0..2 * PERIOD - 3 {
            wave.push(0.0);
        }
        wave.push(1.0);
        let response: Vec<_> = (0..PERIOD - 1)
            .map(|_| {
                let y = read(&wave, PERIOD / 2);
                wave.push(0.0);
                y
            })
            .collect();
        assert_eq!(response.iter().sum::<f32>(), 1.0);
        assert!(response.iter().eq(response.iter().rev()));
        assert!(response[PERIOD / 2 - 1] > response[PERIOD / 2]);
    }
}

/// One acoustic cycle always evaluates the same number of steps. A host
/// sample can straddle several steps or none, even in a glide.
#[test]
fn the_tube_moves_with_pitch() {
    for rate in [44_100, 48_000, 96_000] {
        let mut tube = Tube::<PERIOD>::new(rate as f32);
        let mut steps = 0_usize;
        for hz in [69, 220, 1_047, 4_999] {
            let before = steps;
            for _ in 0..rate {
                let out = tube.tick(hz as f32, |_| {
                    steps += 1;
                    (0.0, 1.0)
                });
                assert!(out.is_finite());
            }
            assert!((steps - before).abs_diff(hz * PERIOD) <= 1);
            assert_eq!(tube.tick(0.0, |_| unreachable!()), 1.0);
        }
    }
}
