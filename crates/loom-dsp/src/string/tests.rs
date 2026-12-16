//! The string's losses, and its state. The lab measures its pitch, its stiffness,
//! and how long its partials ring.

use super::*;

/// A nylon string near `hz`.
fn nylon(hz: f32, stiffness: f32) -> Make {
    Make {
        hz,
        ring: 4.0,
        middle_ring: 3.0,
        high_ring: 0.8,
        middle_hz: 900.0,
        high_hz: 2500.0,
        stiffness,
    }
}

/// On a string without stiffness the loss changes a little when the pitch does:
/// nothing steps as a note slides.
#[test]
fn the_loss_follows_a_slide() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        // What the filter leaves of a wave at 6 kHz in one turn.
        let left = |hz: f32| {
            let (loss, keep) = nylon(hz, 0.0).losses(rate, &|_| 0.0);
            keep * loss.does(TAU * 6000.0 / rate).0
        };
        let mut hz = 100.0;
        while hz < 5000.0 {
            let next = hz * 1.0005;
            let change = (left(next) / left(hz)).ln().abs();
            assert!(change < 0.002, "{hz} Hz at {rate}: {change}");
            hz = next;
        }
    }
}

/// A string that was reset is a new one, and a copy goes on as the first does. A
/// longer string takes nothing.
#[test]
fn a_reset_string_is_new_and_a_copy_goes_on() {
    let rate = 48_000.0;
    let play = |wire: &mut Wire, push: f32| -> Vec<f32> {
        (0..2000)
            .map(|i| wire.tick(if i == 0 { push } else { 0.0 }, 1.0))
            .collect()
    };
    let mut wire = Wire::new(30.0, rate);
    wire.set(Loop::new(nylon(200.0, 1e-4), rate), true);
    let first = play(&mut wire, 1.0);
    wire.set(Loop::new(nylon(210.0, 1e-4), rate), false);
    let mut copy = Wire::new(30.0, rate);
    assert!(copy.copy_from(&wire));
    assert_eq!(play(&mut copy, 0.0), play(&mut wire, 0.0));
    wire.reset();
    assert_eq!(wire, Wire::new(30.0, rate));
    wire.set(Loop::new(nylon(200.0, 1e-4), rate), true);
    assert_eq!(play(&mut wire, 1.0), first);
    let mut longer = Wire::new(5.0, rate);
    assert!(!longer.copy_from(&wire));
    assert_eq!(longer, Wire::new(5.0, rate));
}
