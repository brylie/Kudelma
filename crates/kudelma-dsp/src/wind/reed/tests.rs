//! The loss and pressure in the reed.
use super::*;

/// On a low bass note changing the shelf must leave the
/// fundamental at the same phase. The correction must pass
/// the full level of the shelf, also on the higher harmonics.
#[test]
fn the_bass_shelf_changes_brightness_without_retuning_the_note() {
    const PERIOD: usize = 300;
    for rate in [22_050.0, 24_000.0, 32_000.0] {
        let hz = rate / PERIOD as f32;
        for tint in [0.0, 1.5, 4.0, 8.0, 14.0] {
            for harmonic in [1, 3, 9] {
                let mut bass = Reed::<true>::new(rate);
                let high = bass.high.share;
                let coefficient = Reed::<true>::bell_coefficient(hz, rate, high, tint, 1.0, 0.0);
                let mut before = 0.0;
                let mut after = 0.0;
                let (mut real, mut imag) = (0.0, 0.0);
                let step = std::f64::consts::TAU * f64::from(harmonic) / PERIOD as f64;
                for i in 0..6 * PERIOD {
                    let (sin, cos) = (step * i as f64).sin_cos();
                    let input = cos as f32;
                    let shelf = input + tint * bass.high.tick(input);
                    let out = f64::from(bass.align(shelf, coefficient));
                    // Measure a full cycle once both filters settle.
                    if i >= 5 * PERIOD {
                        before += f64::from(shelf).powi(2);
                        after += out * out;
                        real += cos * out;
                        imag -= sin * out;
                    }
                }
                assert!(
                    (after / before - 1.0).abs() < 0.0001,
                    "{rate} Hz, tint {tint}, harmonic {harmonic}"
                );
                if harmonic == 1 {
                    // Only the fixed pole of the shelf sets the phase.
                    let lag = ((2.0 / f64::from(high) - 1.0) * (step * 0.5).tan()).atan();
                    assert!((imag.atan2(real) + lag).abs() < 0.0001, "{rate} Hz, tint {tint}");
                }
            }
        }
    }
}

/// Put the answer back into the pressure and flow equation, including
/// reverse flow, very small openings, and a reed pressed shut.
#[test]
fn the_pressure_accounts_for_the_flow() {
    for gap in [0.0, 0.02, 0.212, 0.3752, 0.572] {
        for step in -2_000..=1_200 {
            let open = step as f32 * 0.001;
            let drop = drop_across(open, gap);
            let flow = gap * (1.0 - drop).max(0.0) * drop.abs().sqrt().copysign(drop);
            assert!((drop + flow - open).abs() < 3e-6, "gap {gap}, open {open}");
            if open >= 1.0 {
                assert_eq!(drop, open);
            }
        }
    }
}

/// Opening the reed lets the moving air take some of the
/// pressure. More supply still reaches a reed of fixed width.
/// At closure, the mouth sees the full supply again.
#[test]
fn the_pressure_at_a_fixed_opening_keeps_rising() {
    for width in [0.0, 0.212, 0.3752, 0.572] {
        let mut previous = 0.0;
        for step in 1..=1_100 {
            let supply = step as f32 * 0.001;
            let (load, loss) = player::resistance(supply, width);
            let pressure = supply - load;
            assert!(pressure > previous && load >= loss && loss >= 0.0);
            if width == 0.0 {
                assert_eq!(pressure, supply);
            }
            previous = pressure;
        }
    }
}
