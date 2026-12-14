use super::*;

/// Unity, half gain, and a tenth of full scale agree in both directions.
#[test]
fn decibels_match_known_gains() {
    for (db, gain) in [(0.0, 1.0), (-6.0206, 0.5), (-20.0, 0.1)] {
        assert!((db_to_gain(db) - gain).abs() < 1e-6);
        assert!((gain_to_db(gain) - db).abs() < 1e-5);
        assert!((gain_to_db_f64(f64::from(gain)) - f64::from(db)).abs() < 1e-6);
    }
    assert_eq!(gain_to_db(0.0), f32::NEG_INFINITY);
    assert_eq!(gain_to_db_f64(0.0), f64::NEG_INFINITY);
}

/// `db_to_gain` goes through the exact power of 2: within one `f32` ulp of
/// `10^(db / 20)` worked out in `f64`, over -120 to 24 dB. (The old
/// `10f32.powf(db / 20)` rounded `db / 20` to `f32` first and missed by up
/// to several ulps at -120 dB.)
#[test]
fn db_to_gain_is_close_to_powf_and_pinned() {
    for i in -12_000..=2_400 {
        let db = i as f32 * 0.01;
        let ours = db_to_gain(db);
        let theirs = 10.0_f64.powf(f64::from(db) / 20.0) as f32;
        let ulps = (ours.to_bits() as i64 - theirs.to_bits() as i64).abs();
        assert!(ulps <= 1, "{db} dB: {ours} against {theirs}");
    }
    assert_eq!(db_to_gain(0.0), 1.0);
    assert_eq!(db_to_gain(20.0), 10.0);
    assert_eq!(db_to_gain(f32::NEG_INFINITY), 0.0);
}
