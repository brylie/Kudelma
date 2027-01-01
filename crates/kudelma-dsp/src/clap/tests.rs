//! Contact timing and decay, independent of the patch and its envelope.

use super::*;

/// Four claps at 0, 10, 18.8 and 32 ms. Between contacts the snap
/// loses 60 dB every 35 ms. One pair of hands has no delayed hits.
#[test]
fn the_hands_land_in_time() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        let mut hands = Clap::new(rate, 4);
        for spread in [0.0, 1.0] {
            hands.reset(4);
            assert_eq!(hands, Clap::new(rate, 4));
            hands.strike(Strike {
                hz: 900.0,
                spacing: 0.01,
                spread,
                velocity: 1.0,
            });
            let mut last = 0.0;
            let mut peaks = Vec::new();
            for frame in 0..(rate as usize) {
                let x = hands.tick();
                assert!(x.is_finite() && x.abs() < 1.0);
                if hands.levels[0] > last {
                    peaks.push(frame);
                }
                last = hands.levels[0];
                if frame + 1 == (0.035 * rate).round() as usize && spread == 0.0 {
                    assert!((last - 0.001).abs() < 1e-5);
                }
            }
            if spread == 0.0 {
                assert_eq!(peaks, [0]);
            } else {
                assert_eq!(peaks, [0.0, 0.010, 0.0188, 0.032].map(|s| (s * rate).round() as usize));
            }
        }
    }
}
