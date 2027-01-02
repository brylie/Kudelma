//! Tests for the voice cells' rings, words, and marks (module-faces.md, The
//! voice cells), and for Voice Merge's cells from the engine to the app.

use super::*;
use crate::lights::FADE;

/// Voices with these counts of starts, the held ones as `held` says.
fn voices(starts: &[u32], held: &[bool]) -> VoiceCells {
    let mut cells = VoiceCells {
        count: starts.len(),
        ..VoiceCells::default()
    };
    for (cell, (&starts, &held)) in cells.cells.iter_mut().zip(starts.iter().zip(held)) {
        *cell = VoiceCell {
            held,
            starts,
            pitch: None,
        };
    }
    cells
}

/// Which of the first three voices have a ring.
fn rings(shown: &Shown) -> [bool; 3] {
    [0, 1, 2].map(|voice| shown.rings(voice))
}

/// The first reading rings for nothing. A new start rings for the hold,
/// also one that has ended by the time it is read, and a release does not.
#[test]
fn only_a_new_start_rings() {
    let t = Instant::now();
    let mut shown = Shown::first(voices(&[4, 1, 0], &[true, true, false]));
    assert_eq!(rings(&shown), [false; 3], "the first reading");
    shown.step(voices(&[4, 1, 0], &[true, false, false]), t, FADE, false);
    assert_eq!(rings(&shown), [false; 3], "a release");
    let short = voices(&[4, 1, 1], &[true, false, false]);
    shown.step(short, t, FADE, false);
    assert_eq!(rings(&shown), [false, false, true], "a short note");
    shown.step(short, t + FADE / 2, FADE, false);
    assert_eq!(rings(&shown), [false, false, true]);
    shown.step(short, t + FADE, FADE, false);
    assert_eq!(rings(&shown), [false; 3]);
}

/// A settled wake takes a ring off even when this clock has not run the
/// hold, since no later wake comes. A start read with it still rings.
#[test]
fn settling_takes_a_ring_off() {
    let t = Instant::now();
    let mut shown = Shown::first(voices(&[0, 0], &[false, false]));
    shown.step(voices(&[1, 0], &[true, false]), t, FADE, false);
    shown.step(voices(&[1, 1], &[true, true]), t + FADE / 2, FADE, true);
    assert_eq!(rings(&shown), [false, true, false]);
}

/// A wider or narrower cable, a panic, and a swap that keeps the counts
/// ring for nothing.
#[test]
fn a_width_change_or_a_reset_does_not_ring() {
    let t = Instant::now();
    let mut shown = Shown::first(voices(&[3, 2], &[true, true]));
    for next in [
        voices(&[3, 2, 0], &[true, true, false]),
        voices(&[3], &[true]),
        voices(&[3, 0], &[true, false]),
        voices(&[0, 0], &[false, false]),
    ] {
        shown.step(next, t, FADE, false);
        assert_eq!(rings(&shown), [false; 3], "{next:?}");
    }
}

/// The words name what goes to the output in every mode, and how many notes
/// are held, if any is.
#[test]
fn the_words_say_what_out_carries() {
    let mut cells = voices(&[1, 1, 1, 1, 0, 0], &[true, true, false, true, false, false]);
    for (followed, short, long) in [
        (Followed::Sum, "Out: sum", "Out is the sum. 3 held."),
        (Followed::Average, "Out: average", "Out is the average. 3 held."),
        (Followed::One(3), "Out: voice 4", "Out follows voice 4. 3 held."),
    ] {
        cells.followed = followed;
        assert_eq!(live(&Shown::first(cells)).words, short);
        assert_eq!(live_words(&cells), long);
    }
    assert_eq!(live_words(&VoiceCells::default()), "");
    let mut rest = voices(&[1], &[false]);
    rest.followed = Followed::One(0);
    assert_eq!(live_words(&rest), "Out follows voice 1.");
}

/// Only a voice with a note has a cell. In Sum each has its bar; with one
/// chosen, only it has.
#[test]
fn the_bar_marks_the_voices_out_carries() {
    let mut cells = voices(&[1, 1, 1, 0], &[true, false, true, false]);
    let marks = |cells: VoiceCells| live(&Shown::first(cells)).voices.map(|mark| (mark.shown, mark.carried));
    let (none, held, carried) = ((false, false), (true, false), (true, true));
    cells.followed = Followed::Sum;
    assert_eq!(marks(cells)[..4], [carried, none, carried, none]);
    cells.followed = Followed::One(2);
    assert_eq!(marks(cells)[..4], [held, none, carried, none]);
}

/// Plays a Voice Merge for 3 s, as the window does: a frame every 33 ms,
/// with the light thread's wakes and no other message that would refresh
/// the face. The Transport's beat trigger, one sample long, is its gate, so
/// each note is over long before it is read. Gives the time in ms of each
/// frame where the picture changed, whether voice 1 has a ring then, and
/// the words.
fn play(reduced: crate::preferences::ReducedMotion) -> Vec<(u64, bool, String)> {
    use kudelma_core::{input, output, param};
    use kudelma_modules::{transport::TRANSPORT, voice::MERGE};
    let mut app = crate::tests::app();
    app.clock = crate::clock::Clock::stepped(Instant::now());
    let c = &mut app.session.controller;
    let transport = c.transport_module().expect("a Transport");
    let id = c.add_module(&MERGE).unwrap();
    c.connect_ports(transport, output!(TRANSPORT, "on_beat"), id, input!(MERGE, "gate"))
        .unwrap();
    c.set(id, param!(MERGE, "mode"), 2.0).unwrap();
    c.set(transport, param!(TRANSPORT, "run"), 1.0).unwrap();
    app.commit();
    let _ = app.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::VisibleDisplays(
        vec![id.0],
    )));
    let _ = app.send(crate::Message::Preferences(crate::settings::Message::ReducedMotion(
        reduced,
    )));
    let watch = app.watched_lights().expect("the face reads its read-out");
    assert!(watch.lights.is_empty(), "nothing else wakes this face");
    let mut wakes = crate::lights::readouts::Readouts::default();
    let start = Instant::now();
    let mut seen = Vec::new();
    let mut last = None;
    for n in 0..90_u64 {
        app.process(1_584);
        let now = start + Duration::from_millis(n * 33);
        let due = wakes.due(&watch.readouts, now);
        if !due.is_empty() {
            let _ = app.send(crate::Message::Lights(crate::lights::Sent {
                readouts: due.iter().map(|due| (due.module, due.wake)).collect(),
                ..Default::default()
            }));
            wakes.sent(&watch.readouts, &due, now);
        }
        let live = app.session.values.voices_live(id.0, 0).cloned();
        if live != last {
            let words = app.session.values.face_text(id.0, 0).unwrap_or_default().to_string();
            seen.extend(live.as_ref().map(|live| (n * 33, live.voices[0].new, words)));
            last = live;
        }
        app.clock.advance(Duration::from_millis(33));
    }
    seen
}

/// A note one sample long shows from the engine to the app: a ring comes
/// with each beat and goes by itself, though nothing else on screen moves.
#[test]
fn a_one_sample_note_rings_and_the_ring_goes() {
    let seen = play(crate::preferences::ReducedMotion::Off);
    let on: Vec<u64> = seen.iter().filter(|(_, ring, _)| *ring).map(|(ms, ..)| *ms).collect();
    assert!((4..=7).contains(&on.len()), "one for each beat: {seen:?}");
    for pair in seen.windows(2).filter(|pair| pair[0].1) {
        let shown = pair[1].0 - pair[0].0;
        assert!(!pair[1].1 && (99..=165).contains(&shown), "{shown} ms: {seen:?}");
    }
    let (_, _, words) = seen.last().unwrap();
    assert!(
        words.starts_with("Out follows voice 1.") && !words.contains("held"),
        "{words}"
    );
}

/// With reduced motion a ring holds 250 ms, and the face changes at most
/// that often.
#[test]
fn with_reduced_motion_the_cells_step_every_250_ms() {
    let seen = play(crate::preferences::ReducedMotion::On);
    assert!(seen.iter().any(|(_, ring, _)| *ring), "it still rings: {seen:?}");
    for pair in seen.windows(2).skip(1) {
        assert!(pair[1].0 - pair[0].0 >= 231, "{seen:?}");
    }
}

/// The line S reads names the module, its mode, and what Out carries, and
/// never says "voice 1" for a face that shows every voice.
#[test]
fn the_spoken_line_names_the_mode() {
    let mut app = crate::tests::app();
    let c = &mut app.session.controller;
    let id = c.add_module(&kudelma_modules::voice::MERGE).unwrap();
    c.set(id, kudelma_core::param!(kudelma_modules::voice::MERGE, "mode"), 4.0)
        .unwrap();
    app.commit();
    app.process(1_024);
    let line = app.face_line(id.0, 0).expect("a spoken line");
    assert_eq!(line, "Voice Merge voice cells, Highest mode. Out follows voice 1.");
}

/// A schedule swap keeps each voice's count of starts, so an edit while a
/// note is held shows no new note.
#[test]
fn a_swap_does_not_ring() {
    use crate::lights::readouts::Wake;
    use kudelma_core::{input, output, param};
    use kudelma_modules::{test_modules::VOICES, voice};
    let mut app = crate::tests::app();
    let c = &mut app.session.controller;
    let id = c.add_module(&voice::MERGE).unwrap();
    // A gate that stays high: with none the cells show no note.
    let gate = c.add_module(&VOICES).unwrap();
    c.set(gate, param!(VOICES, "value"), 1.0).unwrap();
    c.connect_ports(gate, output!(VOICES, "out"), id, input!(voice::MERGE, "gate"))
        .unwrap();
    app.commit();
    app.process(1_024);
    app.take_voices(&[(id.0, Wake::New)]);
    let before = app.session.voice_cells[&id.0];
    assert!(
        before.cells.cells[0].held && before.cells.cells[0].starts > 0,
        "it plays"
    );
    app.session
        .controller
        .add_module(&kudelma_modules::voice::SPREAD)
        .unwrap();
    app.commit();
    app.process(1_024);
    app.take_voices(&[(id.0, Wake::Moved)]);
    let after = &app.session.voice_cells[&id.0];
    assert_eq!(after.cells.cells[0].starts, before.cells.cells[0].starts);
    assert!(!after.rings(0));
}

/// Voices that hold or held these notes, in semitones from middle C.
fn notes(voices: &[(Option<i32>, bool)]) -> VoiceCells {
    let mut cells = VoiceCells {
        count: voices.len(),
        ..VoiceCells::default()
    };
    for (cell, &(note, held)) in cells.cells.iter_mut().zip(voices) {
        *cell = VoiceCell {
            held,
            starts: u32::from(note.is_some()),
            pitch: note.map(|note| note as f32 / 120.0),
        };
    }
    cells
}

/// Cells that name their notes have no words under them, and the spoken line
/// names each held note once, in the cells' order.
#[test]
fn the_spoken_line_names_the_held_notes() {
    let chord = [
        (Some(0), true),
        (Some(2), false),
        (Some(4), true),
        (Some(7), true),
        (None, false),
    ];
    for (voices, spoken) in [
        (&chord[..], "3 held: C4, E4, G4."),
        (&[(Some(0), true); 4], "4 held: C4."),
        (&[(Some(0), false), (None, false)], ""),
        (&[(Some(-13), true)], "1 held: B2."),
    ] {
        let cells = notes(voices);
        assert_eq!(live_notes(&Shown::first(cells)).words, "");
        assert_eq!(note_words(&cells), spoken);
    }
    let live = live_notes(&Shown::first(notes(&chord)));
    assert_eq!(live.names, ["C4", "D4", "E4", "G4", ""]);
    assert!(live.voices.iter().all(|voice| !voice.carried), "no bar");
    assert_eq!(shown(&live), ["C4", "E4", "G4"]);
}

/// The names in the cells that are drawn.
fn shown(live: &VoicesLive) -> Vec<&str> {
    let named = live.names.iter().zip(&live.voices);
    named
        .filter(|(_, voice)| voice.shown)
        .map(|(name, _)| name.as_str())
        .collect()
}

/// Adds MIDI Note to a new app, playing: its id.
fn midi_note() -> (crate::App, ModuleId) {
    use kudelma_modules::midi::NOTE_IN;
    let mut app = crate::module_sheet::open(
        crate::module_view::hollow(&NOTE_IN),
        crate::preferences::ReducedMotion::Off,
    )
    .expect("a patch");
    let id = ModuleId(crate::module_view::MODULE);
    app.commit();
    app.run_engine(1_024);
    app.take_voices(&[(id.0, crate::lights::readouts::Wake::New)]);
    (app, id)
}

/// Plays `messages` and gives the live cells and the spoken line then.
fn after(app: &mut crate::App, id: ModuleId, messages: &[kudelma_core::MidiEvent]) -> (VoicesLive, String) {
    app.play_events(messages.iter().copied());
    app.run_engine(1_024);
    app.take_voices(&[(id.0, crate::lights::readouts::Wake::Moved)]);
    app.refresh_values();
    let live = app.session.values.voices_live(id.0, 0).cloned().expect("cells");
    let line = app.face_line(id.0, 0).expect("a spoken line");
    (live, line)
}

/// A chord on a keyboard shows on MIDI Note with no cable on its outputs, and
/// nothing shows before it. The sustain pedal keeps a cell with its key up,
/// until the pedal comes up, and then the cell goes.
#[test]
fn a_played_chord_shows_its_notes() {
    use kudelma_core::MidiEvent;
    let (mut app, id) = midi_note();
    let on = |key| MidiEvent::note_on(0, 0, key, 100);
    let (live, line) = after(&mut app, id, &[]);
    assert!(shown(&live).is_empty());
    assert_eq!((live.words.as_str(), line.as_str()), ("", "MIDI Note voice cells."));
    let (live, line) = after(&mut app, id, &[on(60), on(64), on(67)]);
    assert_eq!(shown(&live), ["C4", "E4", "G4"]);
    assert_eq!(live.words, "");
    assert_eq!(line, "MIDI Note voice cells. 3 held: C4, E4, G4.");
    let pedal = |value| MidiEvent::control_change(0, 0, 64, value);
    let (live, _) = after(&mut app, id, &[pedal(127), MidiEvent::note_off(0, 0, 64)]);
    assert_eq!(shown(&live), ["C4", "E4", "G4"], "the pedal keeps it");
    after(&mut app, id, &[pedal(0)]);
    app.take_voices(&[(id.0, crate::lights::readouts::Wake::Settled)]);
    let (live, line) = after(&mut app, id, &[]);
    assert_eq!(shown(&live), ["C4", "G4"]);
    assert_eq!(line, "MIDI Note voice cells. 2 held: C4, G4.");
}

/// A schedule swap while a key is down rings for nothing on MIDI Note, and
/// after a panic nothing shows.
#[test]
fn a_swap_and_a_panic_on_midi_note_do_not_ring() {
    let (mut app, id) = midi_note();
    let (live, _) = after(&mut app, id, &[kudelma_core::MidiEvent::note_on(0, 0, 60, 100)]);
    assert!(live.voices[0].new);
    after(&mut app, id, &[]);
    app.take_voices(&[(id.0, crate::lights::readouts::Wake::Settled)]);
    app.session
        .controller
        .add_module(&kudelma_modules::voice::SPREAD)
        .unwrap();
    app.commit();
    let (live, _) = after(&mut app, id, &[]);
    assert_eq!((live.voices[0].shown, live.voices[0].new), (true, false));
    let _ = app.send(crate::Message::Panic);
    let (live, line) = after(&mut app, id, &[]);
    assert!(live.voices.iter().all(|voice| *voice == VoiceMark::default()));
    assert_eq!(line, "MIDI Note voice cells.");
}
