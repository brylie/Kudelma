use super::*;
use std::ffi::CStr;

/// Read exactly the UTF-8 bytes that cross the native boundary.
fn label(item: &Element) -> &str {
    CStr::from_bytes_until_nul(&item.label).unwrap().to_str().unwrap()
}

/// Locate the item as a screen reader would, using the current page.
fn find(panel: &Panel, name: &str) -> u32 {
    (0..128).find(|&i| label(&kp_panel_element(panel, i)) == name).unwrap()
}

/// A focused dial exposes the painted setting. Each edit is one complete
/// host gesture. A non-finite value or an invalid element makes no edit.
#[test]
fn dials_have_names_focus_values_and_complete_edits() {
    let (mut p, s) = (Panel::default(), Shared::new());
    assert!(kp_panel_element(&p, 0).role == Role::End);
    kp_panel_pixels(&mut p, &s, 2);
    assert!(label(&kp_panel_element(&p, 0)).contains("Amber Glass"));
    let dial = find(&p, "Colour");
    assert!(kp_panel_action(&mut p, &s, dial, FOCUS, 0.).handled);
    kp_panel_pixels(&mut p, &s, 2);
    let item = kp_panel_element(&p, dial);
    assert!(item.role == Role::Dial && item.enabled && item.focused);
    assert_eq!(item.value, 0.45);
    for (action, expected) in [
        (INCREMENT, 0.47),
        (DECREMENT, 0.43),
        (SET, 0.8),
        (PRESS, f64::from(0.45_f32)),
    ] {
        let reply = kp_panel_action(&mut p, &s, dial, action, 0.8);
        let edit = reply.edits[0];
        assert!(reply.handled && reply.len == 1 && edit.begin && edit.change && edit.end);
        assert!(
            (edit.value - expected).abs() < 1e-10,
            "action {action} gave {}",
            edit.value
        );
    }
    assert!(!kp_panel_action(&mut p, &s, dial, SET, f64::NAN).handled);
    assert!(!kp_panel_action(&mut p, &s, u32::MAX, PRESS, 0.).handled);
    let long = Element::new(item.area, Role::Text, &"ä".repeat(300));
    assert_eq!(label(&long).len(), 510);
}

/// The action follows the visible page. Loading a row replaces the list
/// and updates the instrument name. No hidden page commands remain.
#[test]
fn the_browser_tracks_each_page_and_returns_to_the_loaded_sound() {
    let (mut p, s) = (Panel::default(), Shared::new());
    kp_panel_pixels(&mut p, &s, 1);
    for name in ["Library", "Next", "Previous", "Keys"] {
        let button = find(&p, name);
        assert!(kp_panel_action(&mut p, &s, button, PRESS, 0.).handled);
        kp_panel_pixels(&mut p, &s, 1);
        assert!(label(&kp_panel_element(&p, 0)).contains("Patch library"));
        assert_eq!(p.browser.first == PAGE, name == "Next");
    }
    assert_eq!(kp_panel_element(&p, find(&p, "Keys")).value, 1.);
    assert!(kp_panel_action(&mut p, &s, 2, FOCUS, 0.).handled);
    assert!(kp_panel_element(&p, 2).focused);
    let name = p.browser.visible()[1].name.clone();
    assert!(kp_panel_action(&mut p, &s, 2, PRESS, 0.).replaced);
    kp_panel_pixels(&mut p, &s, 1);
    assert!(label(&kp_panel_element(&p, 0)).starts_with(&name));
}

/// Dark keys overlap light keys. Every named key still plays the right
/// note and releases on blur, including the two ends of the keyboard.
#[test]
fn all_88_pitches_can_be_played_and_released() {
    let (mut p, s) = (Panel::default(), Shared::new());
    kp_panel_pixels(&mut p, &s, 1);
    let start = find(&p, "A0");
    for i in 0..VOICES {
        let id = start + i as u32;
        assert!(kp_panel_action(&mut p, &s, id, PRESS, 0.).wake);
        let mut events = Vec::new();
        s.auditions(0, 1, |e| events.push((e.key, e.kind)));
        assert!(kp_panel_release(&mut p, &s, true).wake);
        s.auditions(0, 1, |e| events.push((e.key, e.kind)));
        let pitch = (FIRST + i) as i16;
        assert_eq!(events, [(pitch, crate::api::ON), (pitch, crate::api::OFF)]);
    }
    assert_eq!(label(&kp_panel_element(&p, start + 87)), "C8");
    assert!(kp_panel_element(&p, start + 88).role == Role::End);
}
