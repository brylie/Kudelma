//! An elastic blow reverses the hammer's momentum.

use super::Contact;

/// A shorter contact makes a higher peak and has the same impulse.
/// The felt stops pushing as soon as the hammer leaves the string.
#[test]
fn the_hammer_gives_the_whole_impulse() {
    let mut previous = f32::INFINITY;
    for samples in [16, 49, 193, 401] {
        let mut hammer = Contact::new(samples as f32, 0.75);
        let mut peak = 0.0_f32;
        let mut sum = 0.0;
        for _ in 0..samples {
            let force = hammer.tick();
            assert!(force >= 0.0);
            peak = peak.max(force);
            sum += force;
        }
        assert!((sum - 0.75).abs() < 0.001, "{samples}: {sum}");
        assert!(peak < previous);
        previous = peak;
        assert_eq!(hammer.tick(), 0.0);
    }
}
