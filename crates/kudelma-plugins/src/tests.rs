//! Behaviour at the shared boundary, before the two format adapters.
use crate::{engine::*, state::*};

mod api;
mod parameter;
mod performance;

/// An incomplete or corrupt preset may never partly change the instrument.
#[test]
fn preset_is_atomic() {
    let s = Shared::new();
    let mut bytes = [0; BYTES];
    s.set(VOICING, 1.);
    s.set(SOFT, 0.12456789);
    assert!(s.save(&mut bytes));
    s.set(VOICING, 0.);
    let mut bad = bytes;
    bad[BYTES - 8..].copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(!s.load(&bad));
    assert_eq!(s.get(VOICING), 0.);
    assert!(s.load(&bytes));
    assert_eq!(s.get(SOFT), 0.12456789);
    assert_eq!(s.get(VOICING), 1.);
}

/// A late note-off cannot cut a new note on the same strings.
#[test]
fn ownership_is_per_strike() {
    let s = Shared::new();
    let mut e = Engine::new(48000.);
    let event = Event {
        kind: ON,
        key: 60,
        channel: 0,
        id: 23,
        velocity: 0.62,
    };
    e.note(&s, event);
    e.note(&s, Event { id: 24, ..event });
    e.note(&s, Event { kind: CHOKE, ..event });
    assert!(e.alive(60, 0, 24));
    assert!(!e.alive(60, 0, 23));
    e.note(
        &s,
        Event {
            kind: CHOKE,
            key: -1,
            channel: -1,
            id: -1,
            ..event
        },
    );
    assert!(!e.alive(60, 0, 24));
}

#[cfg(debug_assertions)]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

#[cfg(debug_assertions)]
/// A first strike, all 88 keys, repeated blows, the pedals, a model
/// change and a reset must all leave the allocator alone.
#[test]
fn no_heap_changes_during_processing() {
    for rate in [1234.568, 44100., 48000., 192000.] {
        let s = Shared::new();
        let mut e = Engine::new(rate);
        let mut bytes = [0; BYTES];
        s.save(&mut bytes);
        assert_no_alloc::assert_no_alloc(|| {
            for piano in [0., 1.] {
                s.set(MODEL, piano);
                e.begin(&s);
                for pitch in 21..=108 {
                    crate::api::kp_note(&mut e, &s, ON, pitch, 1, i32::from(pitch), 0.83);
                }
                e.controller(&s, 64, 0.49);
                std::hint::black_box(e.render(&s, 77));
                e.controller(&s, 128, 0.6);
                e.controller(&s, 67, 0.57);
                crate::api::kp_note(&mut e, &s, ON, 31, 1, 200, 0.72);
                crate::api::kp_note(&mut e, &s, OFF, -1, -1, -1, 0.);
                s.audition(31, 0.81);
                e.begin(&s);
                std::hint::black_box(e.render(&s, 9));
                e.controller(&s, 120, 0.);
                e.reset(&s);
            }
            s.load(&bytes);
        });
    }
}

/// The editor's audition key and the host's note cannot release each other.
#[test]
fn audition_cannot_steal_a_later_midi_release() {
    let s = Shared::new();
    let mut e = Engine::new(48000.);
    s.audition(60, 0.73);
    e.begin(&s);
    e.note(
        &s,
        Event {
            kind: ON,
            key: 60,
            channel: 3,
            id: 9,
            velocity: 0.86,
        },
    );
    s.audition(60, 0.);
    e.begin(&s);
    assert_eq!(crate::api::kp_held(&s, 60), 0.86);
    e.controller(&s, 123, 0.);
    assert_eq!(crate::api::kp_held(&s, 60), 0.);
}

/// The host can suspend the audio callback between any two editor events.
#[test]
fn silence_cancels_pending_clicks_but_leaves_the_next_click_alone() {
    let s = Shared::new();
    let mut e = Engine::new(48000.);
    s.audition(21, 0.63);
    e.begin(&s);
    s.audition(60, 0.86);
    crate::api::kp_panic(&s);
    s.audition(108, 0.47);
    e.begin(&s);
    assert_eq!(crate::api::kp_held(&s, 21), 0.);
    assert_eq!(crate::api::kp_held(&s, 60), 0.);
    assert_eq!(crate::api::kp_held(&s, 108), 0.47);
}

/// A complete mouse click can arrive before a sleeping host processes
/// its first sample. It must still strike once and leave the damper down.
#[test]
fn a_tap_inside_one_buffer_still_plays() {
    let s = Shared::new();
    let mut e = Engine::new(48000.);
    s.audition(60, 0.75);
    s.audition(60, 0.);
    e.begin(&s);
    assert_eq!(crate::api::kp_held(&s, 60), 0.);
    let samples = &e.render(&s, 1024)[..1024];
    assert!(samples.iter().any(|a| a.abs() > 0.001));
    // A damper stops this key first. The open upper strings can still
    // ring for 3.4 s, followed by the quiet detector's six windows.
    for _ in 0..192 {
        e.begin(&s);
        e.render(&s, 1024);
    }
    assert!(!e.alive(60, 16, -1));
}

/// The browser messages keep their meaning as the lab descriptors evolve.
#[test]
fn worklet_controls_address_the_lab_by_name() {
    use crate::controls as key;
    use kudelma_lab::piano::Kind;

    let names = ["lid", "sustain", "hardness", "soft", "resonance", "action", "seed"];
    for (model, id) in [(Kind::Grand, "piano"), (Kind::Upright, "upright-piano")] {
        let entry = &kudelma_lab::catalogue()[kudelma_lab::find(id).unwrap()];
        assert_eq!(model.controls(), entry.controls);
        assert_eq!(entry.controls.len(), names.len());
        for (index, name) in names.into_iter().enumerate() {
            assert_eq!(entry.controls[key::WORKLET[index]].id, name);
        }
    }
    assert_eq!(
        &key::WORKLET[names.len()..],
        &[key::ROOM, key::VOLUME, key::BEND, key::BASS, key::MODEL, key::SOSTENUTO]
    );
}
