//! The host can format and parse values without loading a window or an SDK.
use crate::{
    api::{kp_format, kp_name, kp_parse, kp_stepped},
    parameter::{Key, format, kp_drag, kp_key_value, parse},
    state::*,
};
use std::ffi::CStr;

/// Test the same caller-owned storage as the host with a sentinel at each end.
#[test]
fn labels_fit_exactly_and_short_buffers_stay_terminated() {
    for (id, value, label) in [
        (MODEL, 0., "Concert Grand"),
        (MODEL, 0.5, "Upright"),
        (VOICING, 0., "Warm"),
        (VOICING, 1., "Deep"),
        (BYPASS, -1., "Off"),
        (BYPASS, 1., "On"),
        (DAMPER, 0.0000001, "0.00001%"),
        (ROOM, 0.003, "0.3%"),
        (LEVEL, 0.8395123, "83.95123%"),
        (LEVEL, 0.99999997, "100%"),
        (LEVEL, -1., "0%"),
    ] {
        for size in 0..=label.len() + 1 {
            let mut out = [0xff; 20];
            // SAFETY: the passed subslice holds size writable bytes.
            let ok = unsafe { kp_format(id as u32, value, out[1..].as_mut_ptr(), size as u32) };
            assert_eq!(ok, size > label.len());
            assert_eq!(out[0], 0xff);
            assert_eq!(out[1 + size], 0xff);
            if size > 0 {
                assert_eq!(&out[1..size], &label.as_bytes()[..size - 1]);
                assert_eq!(out[size], 0);
            }
        }
    }
}

/// All decimal digits use the same interpretation in the host and the saved controls.
#[test]
fn host_text_round_trips_and_rejects_partial_numbers() {
    let mut buffer = [0; 16];
    for (id, value) in DEFAULT.into_iter().enumerate() {
        // SAFETY: every returned name has static storage and ends with a zero.
        let name = unsafe { CStr::from_ptr(kp_name(id as u32)) };
        assert!(!name.is_empty());
        assert_eq!(kp_stepped(id as u32), matches!(id, MODEL | VOICING | BYPASS));
        assert!(format(id, value, &mut buffer));
        let mut read = -1.;
        // SAFETY: format terminated the text and read is separate writable storage.
        assert!(unsafe { kp_parse(id as u32, buffer.as_ptr().cast(), &mut read) });
        assert_eq!(read, value);
    }
    for i in 0..=10000 {
        let v = f64::from(i) / 10000.;
        assert!(format(LID, v, &mut buffer));
        let text = CStr::from_bytes_until_nul(&buffer).unwrap().to_str().unwrap();
        assert!((parse(LID, text).unwrap() - v).abs() < 1e-14);
    }
    for text in [
        "",
        "%",
        ".",
        "..",
        ".5%0",
        " 3",
        "7%%",
        "1e2",
        "-1",
        "101",
        "100.01",
        "NaN",
        "4,1",
    ] {
        assert_eq!(parse(LID, text), None);
    }
    assert_eq!(parse(SOFT, ".5%"), Some(0.005));
    assert_eq!(parse(MODEL, "1"), Some(1.));
    assert_eq!(parse(BYPASS, "0"), Some(0.));
    assert_eq!(parse(VOICING, "Warm%"), None);
    assert_eq!(parse(COUNT, "50"), None);
    assert!(!format(COUNT, 1., &mut buffer));
    assert!(!format(ROOM, f64::NAN, &mut buffer));
    let mut v = 0.25;
    // SAFETY: all non-null arguments refer to separate live storage for the call.
    unsafe {
        assert!(!kp_format(0, 0., std::ptr::null_mut(), 4));
        assert!(!kp_parse(0, std::ptr::null(), &mut v));
        assert!(!kp_parse(0, c"1".as_ptr(), std::ptr::null_mut()));
        assert!(!kp_parse(0, c"\xff".as_ptr(), &mut v));
    }
    assert_eq!(v, 0.25);
}

/// Keyboard steps and incremental pointer travel use the same rules in AppKit and the portable panel.
#[test]
fn dials_clip_steps_and_pedals_toggle() {
    assert_eq!(kp_key_value(2, LID as u32, 0.5, true), 0.498);
    assert_eq!(kp_key_value(3, LID as u32, 0.5, false), 0.52);
    assert_eq!(kp_key_value(100, LID as u32, 0.5, true), 0.5);
    assert_eq!(Key::Less.value(LID, 0.01, false), 0.);
    assert_eq!(Key::More.value(LID, 1., true), 1.);
    assert_eq!(Key::Press.value(LEVEL, 0.1, false), DEFAULT[LEVEL]);
    for pedal in [DAMPER, SOFT] {
        assert_eq!(Key::Press.value(pedal, 0., true), 1.);
        assert_eq!(Key::Press.value(pedal, 0.1, false), 0.);
    }
    let coarse = kp_drag(0.5, 0., 29., false);
    assert_eq!(coarse, 0.7);
    assert_eq!(kp_drag(coarse, 0., 0., true), coarse);
    assert!(kp_drag(coarse, 10., 0., true) < kp_drag(coarse, 10., 0., false));
    assert_eq!(kp_drag(0., -1000., 0., false), 0.);
    assert_eq!(kp_drag(1., 0., 1000., false), 1.);
}
