//! A tuba player can change direction before reaching the pedal.

use super::*;

/// A fingering only holds once the glide ends. Returning the lip
/// to the starting position midway through must let the note recover.
#[test]
fn the_lip_can_reverse_in_mid_slur() {
    let mut fingering = Fingering::default();
    let mut lips = Lips::new(48000.0, 720.0);
    let initial = 65.406;
    let open = [0.0; 3];
    fingering.set(&mut lips, initial, 0.0, open);
    assert_eq!(fingering.key, initial);
    for _ in 0..100 {
        fingering.set(&mut lips, initial, -100.0, open);
    }
    let turning = fingering.key;
    assert!(turning < 60.0 && turning > 40.0);
    fingering.set(&mut lips, initial, 0.0, open);
    assert!(fingering.key > turning && fingering.key < initial);
    for _ in 0..9600 {
        fingering.set(&mut lips, initial, 0.0, open);
    }
    assert!(lips.slur_has_settled());
    assert_eq!(fingering.key, initial);
    fingering.set(&mut lips, initial, 0.0, [0.0, 50.0, 0.0]);
    assert_eq!(fingering.shaded, 1.0);
    assert!(fingering.key < initial);
}
