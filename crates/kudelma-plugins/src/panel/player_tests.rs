//! Exercise the editor through its native entry points. No window server
//! or installed plug-ins are needed.
use super::*;
use std::io::Read;

/// Repeated refreshes do not retain a stale screen or repaint an idle one.
fn paint_once(panel: &mut Panel, state: &Shared, density: i32) {
    assert!(!kp_panel_pixels(panel, state, density).is_null());
    assert_eq!(panel.pixels.len(), (WIDTH * HEIGHT * density * density) as usize);
    assert!(panel.pixels.iter().all(|pixel| pixel >> 24 == 255));
    assert!(kp_panel_pixels(panel, state, density).is_null());
}

/// All files in the bank can be reached by mouse or keyboard. Browsing
/// and cancelling leave both the selected patch and its controls alone.
#[test]
fn the_browser_tracks_focus_and_does_not_change_sound_until_selection() {
    let (mut panel, s) = (Panel::default(), Shared::new());
    let key = |p: &mut Panel, key: Key| kp_panel_key(p, &s, key as u32, false);
    paint_once(&mut panel, &s, 1);
    assert!(kp_panel_press(&mut panel, &s, 460, 28, false).handled);
    assert!(panel.browser.active());
    let expected = std::fs::read_dir("../../patch-library/patches")
        .unwrap()
        .flatten()
        .filter(|item| item.path().extension().is_some_and(|x| x == "ron"))
        .count();
    assert_eq!(panel.browser.entries.len(), 1 + expected);
    assert_eq!(panel.browser.entries[0].name, "Amber Glass");
    paint_once(&mut panel, &s, 1);
    for (x, keys) in [(551, true), (616, false)] {
        assert!(kp_panel_press(&mut panel, &s, x, 30, false).handled);
        assert!(panel.browser.entries.len() > 1 && panel.browser.entries.len() < expected);
        assert!(
            panel
                .browser
                .entries
                .iter()
                .all(|e| if keys { e.keys } else { e.self_playing })
        );
    }
    kp_panel_press(&mut panel, &s, 462, 30, false);
    key(&mut panel, Key::Maximum);
    assert_eq!(panel.browser.first + panel.browser.focus, expected);
    paint_once(&mut panel, &s, 2);
    key(&mut panel, Key::Minimum);
    key(&mut panel, Key::Previous);
    assert!(!kp_panel_boundary(&panel, Key::Previous as u32));
    assert!(!key(&mut panel, Key::Press).replaced);
    assert!(!panel.browser.active());
    assert_eq!(s.session.details().unwrap().title, "Amber Glass");
    paint_once(&mut panel, &s, 2);
    key(&mut panel, Key::Press);
    kp_panel_press(&mut panel, &s, 767, 430, false);
    assert_eq!(panel.browser.first, browser::PAGE);
    kp_panel_press(&mut panel, &s, 660, 430, false);
    assert_eq!(panel.browser.first, 0);
    key(&mut panel, Key::Down);
    let next = panel.browser.entries[1].name.clone();
    let result = key(&mut panel, Key::Press);
    assert!(result.wake && result.replaced && result.handled);
    assert_eq!(s.session.details().unwrap().title, next);
    paint_once(&mut panel, &s, 1);
    kp_panel_press(&mut panel, &s, 460, 28, false);
    assert!(key(&mut panel, Key::Cancel).handled);
    assert!(!key(&mut panel, Key::Cancel).handled);
    assert_eq!(s.session.details().unwrap().title, next);
}

/// Only a successful load notifies the host. A project stores its patch
/// privately even if the musician moves or deletes the original later.
#[test]
fn open_file_survives_removal_and_reports_broken_files() {
    let (mut panel, s) = (Panel::default(), Shared::new());
    let dir = std::env::temp_dir().join(format!("kudelma-picker-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let data = dir.join("sound.ron");
    std::fs::write(&data, "broken").unwrap();
    panel.browser.directory = dir.clone();
    kp_panel_press(&mut panel, &s, 560, 30, false);
    assert_eq!(panel.browser.entries.len(), 1);
    assert!(!kp_panel_press(&mut panel, &s, 44, 99, false).replaced);
    assert!(!panel.browser.error.is_empty());
    assert_eq!(s.session.details().unwrap().title, "Amber Glass");
    paint_once(&mut panel, &s, 1);
    let patch = STARTER.replace("Amber Glass", "Yötaivas").replace("0.45}", "0.68}");
    std::fs::write(&data, patch).unwrap();
    assert!(kp_panel_press(&mut panel, &s, 44, 99, false).replaced);
    assert_eq!(s.session.details().unwrap().title, "Yötaivas");
    s.set(0, 0.1);
    let double = kp_panel_press(&mut panel, &s, 55, 211, true);
    assert!((double.edits[0].value - 0.68).abs() < 1e-6);
    let mut bytes = vec![];
    assert!(s.transfer(false, |b| {
        bytes.extend_from_slice(b);
        true
    }));
    std::fs::remove_file(data).unwrap();
    std::fs::remove_dir(dir).unwrap();
    let restored = Shared::new();
    let mut input = bytes.as_slice();
    assert!(restored.transfer(true, |b| input.read_exact(b).is_ok()));
    assert_eq!(restored.session.details().unwrap().title, "Yötaivas");
    assert_eq!(restored.get(0), 0.1);
    paint_once(&mut panel, &restored, 2);
}

/// A slot without a target never publishes a gesture. Reset still
/// restores Level and ends the previous drag before opening new edits.
#[test]
fn reset_only_targets_bound_dials() {
    let (mut panel, s) = (Panel::default(), Shared::new());
    assert_eq!(kp_panel_press(&mut panel, &s, 55, 211, false).len, 1);
    let reset = kp_panel_press(&mut panel, &s, 640, 32, false);
    assert_eq!(reset.len as usize, COUNT);
    assert!(reset.edits[0].end && !reset.edits[0].change);
    s.install("Patch(version:1, modules:[], cables:[])".into(), None)
        .unwrap();
    assert_eq!(kp_panel_press(&mut panel, &s, 55, 211, false).len, 0);
    assert_eq!(kp_panel_key(&mut panel, &s, Key::More as u32, false).len, 0);
    let reset = kp_panel_press(&mut panel, &s, 640, 32, false);
    assert_eq!(reset.len, 1);
    assert_eq!(reset.edits[0].id, LEVEL as u32);
    paint_once(&mut panel, &s, 1);
}

/// A directory can change during enumeration. Files read successfully
/// remain available and an incomplete list has a visible explanation.
#[test]
fn listing_a_partly_readable_directory_keeps_good_entries() {
    let mut panel = Panel::default();
    let entries = std::fs::read_dir("resources").unwrap();
    let failed = Err(std::io::Error::other("Directory changed"));
    panel.browser.list(std::iter::once(failed).chain(entries));
    assert!(panel.browser.error.contains("Directory changed"));
    assert!(
        panel
            .browser
            .visible()
            .iter()
            .any(|entry| entry.name == "amber-glass.ron")
    );
}

/// A dialog may ask about Escape several times before delivering it.
#[test]
fn escape_goes_to_the_editor_only_with_an_open_list() {
    let (mut panel, state) = (Panel::default(), Shared::new());
    let escape = Key::Cancel as u32;
    assert!(kp_panel_boundary(&panel, escape));
    panel.browser.open(true);
    assert!(!kp_panel_boundary(&panel, escape));
    assert!(!kp_panel_boundary(&panel, escape));
    assert!(kp_panel_key(&mut panel, &state, escape, false).handled);
    assert!(kp_panel_boundary(&panel, escape));
    assert!(!kp_panel_key(&mut panel, &state, escape, false).handled);
}
