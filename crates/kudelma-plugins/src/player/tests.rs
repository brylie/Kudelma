//! The host-facing tests render stereo into memory, without a device.
use super::*;
use crate::api::OFF;
use std::sync::Arc;

const START: &str = include_str!("../../resources/amber-glass.ron");
const PAD: &str = include_str!("../../../../patch-library/patches/polysynth.ron");

/// A MIDI note held by the first channel.
fn strike() -> Event {
    Event {
        kind: ON,
        key: 60,
        channel: 0,
        id: 33,
        velocity: 0.8,
    }
}

/// Start the production graph without the C ABI.
fn start(s: &Shared) -> Engine {
    Engine::activate(s, 48000.).unwrap()
}

/// The eight starter controls and sound come from an ordinary patch.
#[test]
fn first_sound_is_the_desktop_graph() {
    let s = Shared::new();
    let (graph, info) = Graph::prepare(START, 48000.).unwrap();
    assert_eq!(info.title, "Amber Glass");
    assert_eq!(info.labels.len(), MACROS);
    for (saved, default) in info.defaults.into_iter().zip(DEFAULT) {
        assert!((saved - default).abs() < 1e-6);
    }
    drop(graph);
    let patch = kudelma_patch::Patch::from_ron(START).unwrap();
    assert_eq!(
        patch.upgraded, None,
        "Amber Glass must ship in the current patch format"
    );
    let mut reference = patch
        .prepare(kudelma_modules::registry(), kudelma_core::EngineConfig::default(), None)
        .unwrap()
        .parts;
    let mut e = start(&s);
    let mut peak = 0f32;
    e.begin(&s);
    e.note(&s, strike());
    reference.midi.send(MidiEvent::note_on(0, 0, 60, 102));
    let _mode = kudelma_rt::ScopedFlushDenormals::new();
    for count in [1, 13, 1024, 937, 1024, 1024, 932] {
        let mut left = vec![0.; count];
        let mut right = vec![0.; count];
        reference.engine.process(&mut left, &mut right);
        let samples = e.render(&s, count);
        assert_eq!(&samples[..count], left);
        assert_eq!(&samples[N..N + count], right);
        peak = left.iter().chain(&right).fold(peak, |a, b| a.max(b.abs()));
    }
    assert!(peak > 0.001 && peak < 0.9, "{peak}");
}

/// Every bundled patch must make it through the real loader, including
/// the nested, polyphonic, built-in table and stored pattern examples.
#[test]
fn bundled_patches_prepare_and_play() {
    let _session = Session::new();
    let mut failures = Vec::new();
    let mut tested = 0;
    for entry in std::fs::read_dir("../../patch-library/patches").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "ron") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        match Graph::prepare(&text, 48000.) {
            Ok((mut graph, _)) => {
                let mut run = || {
                    graph.midi.send(MidiEvent::note_on(0, 0, 64, 101));
                    let (mut l, mut r) = ([0.; 513], [0.; 513]);
                    graph.engine.process(&mut l, &mut r);
                    assert!(l.iter().chain(&r).all(|s| s.is_finite()));
                    graph.apply([0.75; COUNT]);
                    graph.midi.send(MidiEvent::note_off(0, 0, 64));
                    graph.engine.process(&mut l, &mut r);
                    assert!(l.iter().chain(&r).all(|s| s.is_finite()));
                    graph.engine.reset_voices();
                };
                #[cfg(debug_assertions)]
                assert_no_alloc::assert_no_alloc(&mut run);
                #[cfg(not(debug_assertions))]
                run();
                tested += 1;
            }
            Err(reason) => failures.push((path, reason)),
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert!(tested > 1);
}

/// Capture the exact state bytes the host writes.
fn save(s: &Shared) -> Vec<u8> {
    let mut bytes = vec![];
    assert!(s.transfer(false, |slice| {
        bytes.extend_from_slice(slice);
        true
    }));
    bytes
}

/// Apply the same all-or-nothing reader as a host.
fn restore(s: &Shared, mut bytes: &[u8]) -> bool {
    use std::io::Read;
    s.transfer(true, |slice| bytes.read_exact(slice).is_ok())
}

/// Saved values can be recalled between instances. No bad stream may
/// change the live graph or even one of its host controls.
#[test]
fn recall_owns_its_source_and_refuses_corruption() {
    let source = Shared::new();
    source.install(PAD.into(), None).unwrap();
    assert_eq!(source.session.details().unwrap().labels[1], "Cutoff");
    source.set(1, 0.73);
    let bytes = save(&source);
    let dest = Shared::new();
    let mut active = start(&dest);
    assert!(restore(&dest, &bytes));
    assert_ne!(save(&Shared::new()), bytes);
    assert_eq!(dest.get(1), 0.73);
    assert_eq!(save(&dest), bytes);
    active.begin(&dest);
    assert_eq!(active.graph.values[1], 0.73);
    for n in (0..100).chain([bytes.len() - 1]) {
        assert!(!restore(&dest, &bytes[..n]));
    }
    for i in [0, 4, 6, 11, 19, 91, 92] {
        let mut bad = bytes.clone();
        bad[i] = 0xff;
        assert!(!restore(&dest, &bad), "{i}");
    }
    assert!(dest.install("not a patch".into(), None).is_err());
    assert_eq!(save(&dest), bytes);
}

/// Large documents do not require a second patch-sized write buffer.
/// A host can fail at any point in a stream without replacing the graph.
#[test]
fn large_projects_write_in_bounded_pieces() {
    let source = Shared::new();
    let text = format!("{START}\n// {}\n", "abc".repeat(12_000));
    source.install(text.clone().into(), None).unwrap();
    let mut chunks = 0;
    let mut bytes = vec![];
    assert!(source.transfer(false, |part| {
        assert!(part.len() <= 8192);
        chunks += 1;
        bytes.extend_from_slice(part);
        true
    }));
    assert!(chunks > 3 && bytes.ends_with(text.as_bytes()));
    let other = Shared::new();
    assert!(restore(&other, &bytes));
    assert_eq!(save(&other), bytes);
    let mut calls = 0;
    assert!(!source.transfer(false, |_| {
        calls += 1;
        calls < 3
    }));
    assert_eq!(calls, 3);
    assert_eq!(save(&source), bytes);
}

/// A project never grants access to the filesystem or loads a partial
/// graph. A bad replacement also leaves the editor and saved values intact.
#[test]
fn unavailable_modules_and_audio_folders_leave_the_playing_patch_alone() {
    let s = Shared::new();
    let mut engine = start(&s);
    s.set(0, 0.33);
    engine.begin(&s);
    engine.note(&s, strike());
    let original = save(&s);
    let linked = r#"Patch(version:1, modules:[
        (id:6, kind:"test.data@1", data:{"audio":Buffer(file:"Song.audio/a-6-audio.1.flac")})
    ])"#;
    let error = s.install(linked.into(), None).unwrap_err();
    assert!(error.contains(".audio"), "{error}");
    let missing = r#"Patch(version:1,modules:[(id:2,kind:"unknown.voice@1")])"#;
    assert!(s.install(missing.into(), None).is_err());
    engine.begin(&s);
    assert!(engine.alive(60, 0, 33));
    assert_eq!(s.session.details().unwrap().title, "Amber Glass");
    assert_eq!(save(&s), original);
}

/// Auditioning another patch keeps the output settings. Recalling a
/// saved project restores its own fader and bypass along with the patch.
#[test]
fn browsing_preserves_the_output_but_forgets_old_auditions() {
    let s = Shared::new();
    let mut engine = start(&s);
    let initial = save(&s);
    engine.begin(&s);
    engine.note(&s, strike());
    assert!(s.held(60) > 0.);
    s.set(LEVEL, 0.24);
    s.set(BYPASS, 1.);
    s.install(PAD.into(), None).unwrap();
    assert_eq!(s.held(60), 0.);
    assert_eq!(s.get(LEVEL), 0.24);
    assert_eq!(s.get(BYPASS), 1.);
    s.set(BYPASS, 0.);
    s.audition(60, 0.9);
    s.install(START.into(), None).unwrap();
    engine.begin(&s);
    assert_eq!(engine.graph.values[LEVEL], 0.24);
    assert_eq!(s.held(60), 0.);
    s.set(BYPASS, 1.);
    assert!(restore(&s, &initial));
    engine.begin(&s);
    assert_eq!(engine.graph.values[LEVEL], 1.);
    assert_eq!(engine.graph.values[BYPASS], 0.);
}

/// A replacement is heard only at a buffer boundary. Another change while
/// audio is suspended supersedes the first, without a queue to exhaust.
#[test]
fn latest_graph_wins_and_an_instance_owns_its_voice() {
    let s = Shared::new();
    let mut e = start(&s);
    e.begin(&s);
    e.note(&s, strike());
    s.install(PAD.into(), None).unwrap();
    s.install(START.into(), None).unwrap();
    let old = e.graph.values;
    s.set(0, 0.91);
    e.render(&s, 63);
    assert_eq!(e.graph.values, old);
    assert!(e.alive(60, 0, 33));
    e.begin(&s);
    assert_eq!(e.graph.values[0], 0.91);
    assert!(!e.alive(60, 0, 33));
    let a = strike();
    e.note(&s, a);
    e.note(&s, Event { id: 34, ..a });
    e.note(&s, Event { channel: 15, ..a });
    e.note(&s, Event { kind: OFF, ..a });
    assert!(e.alive(60, 0, 34) && e.alive(60, 15, 33));
    e.note(
        &s,
        Event {
            kind: OFF,
            channel: -1,
            key: -1,
            ..a
        },
    );
    assert!(e.alive(60, 0, 34) && !e.alive(60, 15, 33));
}

/// A control thread can publish many graphs while playback continues.
/// Destruction must also be safe when a replacement remains unread.
#[test]
fn ownership_survives_concurrent_replacements() {
    fn send<T: Send>() {}
    send::<Graph>();
    let s = Arc::new(Shared::new());
    let mut e = start(&s);
    std::thread::scope(|scope| {
        let next = Arc::clone(&s);
        let publish = scope.spawn(move || {
            for text in [PAD, START].into_iter().cycle().take(12) {
                next.install(text.into(), None).unwrap();
            }
        });
        while !publish.is_finished() {
            e.begin(&s);
            e.render(&s, 128);
        }
        publish.join().unwrap();
        e.begin(&s);
        assert_eq!(e.graph.revision, s.revision.load(Acquire));
    });
    s.install(PAD.into(), None).unwrap();
}

/// Include the first note, control movement, transport, patch handoff,
/// pedals and resets inside the allocation guard.
#[cfg(debug_assertions)]
#[test]
fn replacement_and_render_need_no_heap_change() {
    let s = Shared::new();
    let mut e = start(&s);
    s.install(START.into(), None).unwrap();
    assert_no_alloc::assert_no_alloc(|| {
        e.begin(&s);
        kp_transport(&mut e, true, true, 96., 8., 4, 4, 0.);
        e.note(&s, strike());
        for i in 0..128 {
            s.set(i % MACROS, i as f64 / 128.);
            e.channel_control(&s, 64, 0.6, 0);
            e.render(&s, 32);
        }
        e.note(&s, Event { kind: OFF, ..strike() });
        e.reset(&s);
        e.render(&s, 1024);
    });
}

/// A resolved address cannot outlive its schedule or escape its instance.
/// Switching Range changes the graph and must stay off the host lane.
#[test]
fn controls_belong_to_one_prepared_schedule() {
    use kudelma_core::{EngineConfig, create_engine, param};
    use kudelma_modules::ui::MACRO;
    let mut a = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let mut b = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let knob = a.controller.add_module(&MACRO).unwrap();
    let value = param!(MACRO, "value").index();
    assert!(a.host_control(knob, value).is_none());
    a.controller.commit().unwrap();
    let address = a.host_control(knob, value).unwrap();
    assert!(a.host_control(knob, usize::MAX).is_none());
    assert!(a.host_control(knob, param!(MACRO, "range").index()).is_none());
    assert!(!b.engine.set_host_control(&address, 0.3));
    assert!(!a.engine.set_host_control(&address, f32::NAN));
    assert!(a.engine.set_host_control(&address, 0.3));
    a.controller.add_module(&MACRO).unwrap();
    a.controller.commit().unwrap();
    a.engine.apply_pending();
    assert!(!a.engine.set_host_control(&address, 0.4));
    let fresh = a.host_control(knob, value).unwrap();
    assert!(a.engine.set_host_control(&fresh, 0.4));
}

/// A bipolar patch maps its midpoint to zero. Module IDs, not the
/// order of the file, determine which automation lane reaches the output.
#[test]
fn macro_ranges_and_authored_controls_are_respected() {
    let patch = r#"Patch(version:1, modules:[
        PatchModule(id: 5, kind:"core.control.macro@1", label:Some("Second")),
        PatchModule(id: 2, kind:"core.control.macro@1", label:Some("First"),
            params:{"range":"-1 to 1","value":-0.5}),
        PatchModule(id: 7, kind:"core.io.audio-out@1")],
        cables:[PatchCable(from:(2,"out"),to:(7,"in"))])"#;
    let (mut graph, details) = Graph::prepare(patch, 48000.).unwrap();
    assert_eq!(details.labels, ["First", "Second"]);
    assert_eq!(details.defaults[0], 0.25);
    let mut values = details.defaults;
    let (mut left, mut right) = ([0.; 1024], [0.; 1024]);
    graph.engine.process(&mut left, &mut right);
    assert!(left.iter().copied().any(|s| s < -0.01));
    values[0] = 0.8;
    graph.apply(values);
    graph.engine.process(&mut left, &mut right);
    assert!(left.iter().copied().any(|s| s > 0.01));
    let (_, info) = Graph::prepare(PAD, 48000.).unwrap();
    assert_eq!(
        info.labels,
        ["Detune", "Cutoff", "Resonance", "LFO rate", "LFO depth", "Release"]
    );
}

/// Tempo increments belong to the transport event, even when an unrelated
/// note or control splits the audio into several smaller spans.
#[test]
fn host_ramps_preserve_the_clock_across_render_splits() {
    let s = Shared::new();
    let mut e = start(&s);
    e.begin(&s);
    kp_transport(&mut e, true, true, 80., -1., 7, 8, 0.125);
    e.render(&s, 47);
    e.note(&s, strike());
    e.render(&s, 81);
    let mut now = e.graph.engine.transport_info();
    let expected = -1. + (128. * 80. + 0.125 * 127. * 128. / 2.) / (60. * 48000.);
    assert!((now.position() - expected).abs() < 1e-12);
    assert_eq!(now.quarters_per_bar(), 3.5);
    assert_eq!(s.session.clock(), (959, true, true));
    kp_transport(&mut e, true, false, 116., 1.5, 0, 0, 0.);
    e.render(&s, 45);
    now = e.graph.engine.transport_info();
    assert_eq!(now.position(), 1.5);
    assert_eq!(s.session.clock(), (1160, false, true));
    assert!(e.alive(60, 0, 33));
    kp_transport(&mut e, false, false, 0., 0., 0, 0, 0.);
    e.render(&s, 32);
    assert_eq!(s.session.clock(), (1200, true, false));
    assert!(e.graph.engine.transport_info().position() > 1.5);
}

/// The knob on the left comes first, even when it was exposed later
/// and is stored later in the file. The same ranges follow the knobs.
#[test]
fn fallback_controls_follow_the_settled_panel() {
    let swapped = PAD
        .replace("at: (5, 1)", "at: (30, 1)")
        .replace("at: (9, 1)", "at: (5, 1)")
        .replace("at: (30, 1)", "at: (9, 1)");
    let (_, info) = Graph::prepare(&swapped, 48000.).unwrap();
    assert_eq!(
        info.labels,
        ["Detune", "Resonance", "Cutoff", "LFO rate", "LFO depth", "Release"]
    );
    let (_, original) = Graph::prepare(PAD, 48000.).unwrap();
    assert_eq!(info.defaults[1], original.defaults[2]);
    assert_eq!(info.defaults[2], original.defaults[1]);
}

/// A browse operation has no authority over the output controls. Reproduce
/// a host edit between preparing the new dials and publishing the change.
#[test]
fn publishing_macro_defaults_leaves_concurrent_output_edits_alone() {
    let state = Shared::new();
    let defaults = state.snapshot().unwrap();
    assert!(state.set(LEVEL, 0.125));
    assert!(state.set(BYPASS, 1.));
    assert!(state.replace(&defaults[..MACROS], |_| {}));
    assert_eq!(state.get(LEVEL), 0.125);
    assert_eq!(state.get(BYPASS), 1.);
}

/// Closing one of two instruments must not evict the other instrument's
/// registry or tables. A new patch still gets the same prepared resources.
#[test]
fn the_library_keeps_tables_until_the_last_instance_closes() {
    use kudelma_core::{Builtin, builtin_levels, cache_builtin};
    let first = Shared::new();
    let registry = kudelma_modules::registry();
    let levels = cache_builtin(Builtin::Basic);
    let second = Shared::new();
    drop(first);
    let mut player = start(&second);
    assert!(Arc::ptr_eq(&registry, &kudelma_modules::registry()));
    assert!(Arc::ptr_eq(&levels, &builtin_levels(Builtin::Basic).unwrap()));
    player.begin(&second);
    player.note(&second, strike());
    assert!(player.render(&second, 512).iter().any(|v| v.abs() > 0.0001));
}
