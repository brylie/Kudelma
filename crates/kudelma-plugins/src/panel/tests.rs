//! Native input and drawing tests that do not need a display server.
use super::*;

/// A pedal label sends one complete toggle. Host motion noise cannot undo it.
#[test]
fn label_clicks_never_acquire_the_track() {
    let (mut panel, state) = (Panel::default(), Shared::new());
    for (id, y) in [(DAMPER, 180), (SOFT, 238)] {
        for dx in [0, 1, 150] {
            for target in [1., 0.] {
                let changes = kp_panel_press(&mut panel, &state, 640, y, false);
                assert_eq!(changes.len, 1);
                let edit = changes.edits[0];
                assert!(edit.begin && edit.change && edit.end);
                assert_eq!((edit.id, edit.value), (id as u32, target));
                assert!(state.set(id, edit.value));
                assert_eq!(kp_panel_move(&mut panel, &state, 640 + dx, y, false).len, 0);
                assert_eq!(kp_panel_release(&mut panel, &state, false).len, 0);
                assert_eq!(state.get(id), target);
            }
        }
    }
}

/// A real slider gesture still reaches partial positions and both ends of the track.
#[test]
fn track_drags_are_continuous_and_close_once() {
    let (mut panel, state) = (Panel::default(), Shared::new());
    for (id, y) in [(DAMPER, 203), (SOFT, 260)] {
        let down = kp_panel_press(&mut panel, &state, 710, y, false).edits[0];
        assert!(down.begin && down.change && !down.end);
        assert!(down.value > 0.49 && down.value < 0.51);
        for (x, v) in [(600, 0.), (700, 87. / 193.), (815, 1.)] {
            let edit = kp_panel_move(&mut panel, &state, x, y, true).edits[0];
            assert_eq!(edit.id, id as u32);
            assert!(!edit.begin && edit.change && !edit.end);
            assert_eq!(edit.value, v);
        }
        let up = kp_panel_release(&mut panel, &state, true).edits[0];
        assert!(!up.begin && !up.change && up.end);
        assert_eq!(kp_panel_release(&mut panel, &state, false).len, 0);
    }
}

/// Every scale uses a native pixel surface. An idle timer performs no drawing.
#[test]
fn only_visible_changes_repaint_at_each_scale() {
    let raw = kp_panel_new();
    // SAFETY: this test is the only owner of the panel until the matching delete.
    let panel = unsafe { &mut *raw };
    let state = Shared::new();
    for density in [1, 2, 1] {
        assert!(!kp_panel_pixels(panel, &state, density).is_null());
        assert_eq!(panel.pixels.len(), (WIDTH * HEIGHT * density * density) as usize);
        assert!(kp_panel_pixels(panel, &state, density).is_null());
        assert!(panel.pixels.iter().all(|v| v >> 24 == 255));
        assert!(state.set(MODEL, 1. - state.get(MODEL)));
        assert!(!kp_panel_pixels(panel, &state, density).is_null());
    }
    assert!(kp_panel_pixels(panel, &state, 0).is_null());
    // SAFETY: the unique owner frees the live panel once after the final borrow.
    unsafe { kp_panel_delete(raw) };
}

/// A black key takes precedence. A slide releases it before striking the white key.
/// Holding still never repeats a note. Blurring releases the last one.
#[test]
fn the_whole_keybed_obeys_drag_velocity_and_release() {
    use std::sync::atomic::Ordering::Relaxed;

    let (mut panel, state) = (Panel::default(), Shared::new());
    let pending = |i: usize| f32::from_bits(state.pending[i].load(Relaxed));
    for (i, r) in KEYS.iter().enumerate() {
        let x = r.x + r.w / 2;
        let y = r.y + r.h - 1;
        assert!(kp_panel_press(&mut panel, &state, x, y, false).wake);
        assert!(pending(i) > 0.97);
        assert!(!kp_panel_move(&mut panel, &state, x, y, false).wake);
        assert!(kp_panel_release(&mut panel, &state, false).wake);
        assert!(pending(i).is_sign_negative());
    }
    let sharp = KEYS[1];
    let x = sharp.x + 1;
    assert!(kp_panel_press(&mut panel, &state, x, KEY_TOP, false).wake);
    assert_eq!(pending(1), 0.17);
    assert!(kp_panel_move(&mut panel, &state, x, KEY_TOP + sharp.h, false).wake);
    assert!(pending(1).is_sign_negative() && pending(0) > 0.6);
    assert!(kp_panel_move(&mut panel, &state, -1, KEY_TOP, false).wake);
    assert!(pending(0).is_sign_negative());
    assert!(kp_panel_move(&mut panel, &state, x, KEY_TOP, false).wake);
    assert!(kp_panel_release(&mut panel, &state, true).wake);
    assert!(pending(1).is_sign_negative());
    assert!(!kp_panel_release(&mut panel, &state, false).wake);
    state.set(BYPASS, 1.);
    assert!(!kp_panel_press(&mut panel, &state, x, KEY_TOP, false).wake);
}

/// Tab enters, traverses the actual controls and yields at each boundary.
#[test]
fn keyboard_focus_returns_to_the_last_control() {
    let (mut panel, state) = (Panel::default(), Shared::new());
    let key = |p: &mut Panel, k: Key| kp_panel_key(p, &state, k as u32, false);
    assert!(!key(&mut panel, Key::More).handled);
    assert!(!kp_panel_key(&mut panel, &state, u32::MAX, false).handled);
    assert!(key(&mut panel, Key::Next).handled);
    assert!(kp_panel_boundary(&panel, Key::Previous as u32));
    assert!(!key(&mut panel, Key::Previous).handled);
    assert!(!key(&mut panel, Key::Less).handled);
    assert!(key(&mut panel, Key::Next).handled);
    let select = key(&mut panel, Key::Press).edits[0];
    assert_eq!((select.id, select.value), (MODEL as u32, 1.));
    assert!(key(&mut panel, Key::Previous).handled);
    kp_panel_enter(&mut panel, -1);
    assert!(kp_panel_boundary(&panel, Key::Next as u32));
    assert!(!key(&mut panel, Key::Next).handled);
    kp_panel_release(&mut panel, &state, true);
    assert!(!key(&mut panel, Key::Less).handled);
    kp_panel_enter(&mut panel, 0);
    let soft = key(&mut panel, Key::Press).edits[0];
    assert_eq!((soft.id, soft.value), (SOFT as u32, 1.));
    kp_panel_enter(&mut panel, 1);
    assert!(kp_panel_boundary(&panel, Key::Previous as u32));
}

/// One interrupted dial drag can precede a complete reset in the same event.
#[test]
fn reset_closes_the_drag_before_resetting_only_sliders() {
    use std::sync::atomic::Ordering::Relaxed;

    let (mut panel, state) = (Panel::default(), Shared::new());
    let down = kp_panel_press(&mut panel, &state, 60, 220, false).edits[0];
    assert!(down.begin && !down.change && !down.end);
    assert!(!kp_panel_key(&mut panel, &state, Key::Next as u32, false).handled);
    let v = kp_panel_move(&mut panel, &state, 60, 190, false).edits[0].value;
    let fine = kp_panel_move(&mut panel, &state, 60, 188, true).edits[0].value;
    assert_eq!(v, 0.5 + 30. / 145.);
    assert_eq!(fine, v + 2. / 1120.);
    let reset = kp_panel_press(&mut panel, &state, 635, 30, false);
    let first = reset.edits[0];
    assert_eq!(first.id, LID as u32);
    assert!(first.end && !first.change && !first.begin);
    let mut ids = Vec::new();
    for edit in &reset.edits[1..reset.len as usize] {
        assert!(edit.begin && edit.change && edit.end);
        assert_eq!(edit.value, DEFAULT[edit.id as usize]);
        ids.push(edit.id as usize);
    }
    assert_eq!(ids, [LID, HAMMER, RESONANCE, ROOM, ACTION, LEVEL, DAMPER, SOFT]);
    let reset_one = kp_panel_press(&mut panel, &state, 60, 220, true);
    assert_eq!((reset_one.len, reset_one.edits[0].value), (1, DEFAULT[LID]));
    let bypass = kp_panel_press(&mut panel, &state, 785, 30, false).edits[0];
    assert_eq!((bypass.id, bypass.value), (BYPASS as u32, 1.));
    assert!(kp_panel_press(&mut panel, &state, 700, 30, false).wake);
    assert!(state.panic.load(Relaxed));
}

/// Host notes, live pedals, keyboard focus and the mute switch all affect paint.
#[test]
fn the_pixels_follow_the_sound_and_the_active_control() {
    use std::sync::atomic::Ordering::Relaxed;

    let (mut panel, state) = (Panel::default(), Shared::new());
    let draw = |p: &mut Panel| {
        assert!(!kp_panel_pixels(p, &state, 1).is_null());
        assert!(kp_panel_pixels(p, &state, 1).is_null());
    };
    draw(&mut panel);
    let index = |x: i32, y: i32| (WIDTH * y + x) as usize;
    let white = index(20, 380);
    let black = index(KEYS[1].x + 5, 335);
    let idle = [panel.pixels[white], panel.pixels[black]];
    for key in &state.keys[..2] {
        key.store(0.7_f32.to_bits(), Relaxed);
    }
    draw(&mut panel);
    assert_ne!(idle[0], panel.pixels[white]);
    assert_ne!(idle[1], panel.pixels[black]);
    state.keys[0].store(0.25_f32.to_bits(), Relaxed);
    assert!(kp_panel_pixels(&mut panel, &state, 1).is_null());
    for key in &state.keys {
        key.store(0.9_f32.to_bits(), Relaxed);
    }
    for pedal in &state.pedals {
        pedal.store(0.8_f32.to_bits(), Relaxed);
    }
    draw(&mut panel);
    for (x, y) in [(50, 124), (60, 220), (710, 203)] {
        kp_panel_press(&mut panel, &state, x, y, false);
        draw(&mut panel);
        kp_panel_release(&mut panel, &state, true);
        draw(&mut panel);
    }
    state.set(BYPASS, 1.);
    draw(&mut panel);
}

/// Interleave pointer, keyboard, capture loss and close across twelve windows.
/// Every value change must lie inside one matching host gesture, even on Reset.
#[test]
fn interrupted_gestures_keep_the_host_balanced() {
    let state = Shared::new();
    let mut seed = 28_934u64;
    let mut next = |limit: u64| {
        seed = (seed * 48_271) % 2_147_483_647;
        (seed % limit) as i32
    };
    for _ in 0..12 {
        let mut panel = Panel::default();
        let mut active = None;
        for i in 0..=2000 {
            let (x, y) = (next(1000) - 70, next(700) - 56);
            let reply = match next(8) {
                _ if i == 2000 => kp_panel_release(&mut panel, &state, true),
                0 | 1 => kp_panel_press(&mut panel, &state, x, y, next(5) == 0),
                2 | 3 => kp_panel_move(&mut panel, &state, x, y, next(2) == 0),
                4 | 5 => kp_panel_release(&mut panel, &state, next(2) == 0),
                _ => kp_panel_key(&mut panel, &state, next(7) as u32, next(2) == 0),
            };
            for e in &reply.edits[..reply.len as usize] {
                if e.begin {
                    assert!(active.replace(e.id).is_none());
                }
                assert_eq!(active, Some(e.id));
                if e.change {
                    assert!((0.0..=1.0).contains(&e.value) && state.set(e.id as usize, e.value));
                }
                if e.end {
                    active = None;
                }
            }
        }
        assert_eq!(active, None);
    }
}
