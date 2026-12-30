//! Tests for the taps face in the app: its picture, readouts, words, and
//! band, on the Simple Delay.

use super::*;
use crate::faces::tests::{TEMPO, one};
use crate::faces::{BandSources, band::BandAxis};
use kudelma_core::{input, output, param, param_index};
use kudelma_modules::fx::delay::DELAY;
use kudelma_modules::{fx, lfo, math, time, transport};

/// The axis's end labels are fixed strings with no trailing zeros
/// (module-faces.md, End labels).
#[test]
fn the_end_labels_are_fixed_strings() {
    let labels: Vec<String> = [0.0001, 0.001, 0.2, 2.0, 8.0].into_iter().map(end_label).collect();
    assert_eq!(labels, ["0.1 ms", "1 ms", "200 ms", "2 s", "8 s"]);
}

/// A module's words become a face's sentences, each with its full stop.
#[test]
fn a_modules_words_become_sentences() {
    assert_eq!(sentences("Simple Delay. 200 ms."), ["Simple Delay.", "200 ms."]);
    assert_eq!(
        sentences("Diffuser. 10.0 ms, feedback 50%, a plain delay."),
        ["Diffuser.", "10.0 ms, feedback 50%, a plain delay."]
    );
    assert_eq!(sentences(""), [""]);
}

/// The Simple Delay's face: one stem at its time on 0.1 ms to 2 s, its
/// decades inside, no handle, the "Time 200 ms" readout,
/// and "Simple Delay. 200 ms." (module-faces.md, The taps face, by module).
#[test]
fn the_delay_lines_face_shows_its_time() {
    let (controller, id) = one(&time::DELAY);
    let node = controller.graph().node(id).unwrap();
    let d = node.descriptor;
    let (_, face) = d.face().expect("the Simple Delay has a face");
    let value = crate::faces::value(d, face, node, 48_000.0, TEMPO, &|_| false);
    let kudelma_canvas::FacePicture::Taps(picture) = &value.picture else {
        panic!("a taps picture")
    };
    assert_eq!(picture.ends, ["0.1 ms", "2 s"]);
    let decades: Vec<&str> = picture.decades.iter().map(|d| d.label.as_str()).collect();
    assert_eq!(decades, ["1 ms", "10 ms", "100 ms", "1 s"]);
    let at = log_position(0.2, [0.0001, 2.0]);
    assert_eq!(picture.stems.len(), 1);
    assert!((picture.stems[0].at - at).abs() < 1e-6);
    assert_eq!(picture.stems[0].level, 1.0);
    assert!(!picture.stems[0].faded);
    assert_eq!(picture.first_echo, 0, "no stem at 0");
    assert!(value.handles.is_empty());
    assert_eq!(value.readouts, [("Time".to_string(), "200 ms".to_string())]);
    assert_eq!(value.line, "Simple Delay. 200 ms.");
    let view = crate::faces::view(d, face, 13, 5, &node.params);
    assert_eq!(view.archetype, kudelma_canvas::Archetype::Taps { signed: false });
    assert_eq!(view.name, "Simple Delay taps");
    assert_eq!(view.readout_rows, 1);
}

/// The Diffuser's face: a signed picture on 0.1 ms to 200 ms, `-gain` at
/// the axis start, then its echoes, the first at the height
/// `1 - gain²`; a readout for Time and for Feedback; no handle; and its
/// words (module-faces.md, The taps face, by module).
#[test]
fn the_all_pass_face_shows_its_impulse_response() {
    let (controller, id) = one(&time::ALLPASS);
    let node = controller.graph().node(id).unwrap();
    let d = node.descriptor;
    let (_, face) = d.face().expect("the Diffuser has a face");
    let value = crate::faces::value(d, face, node, 48_000.0, TEMPO, &|_| false);
    let kudelma_canvas::FacePicture::Taps(picture) = &value.picture else {
        panic!("a taps picture")
    };
    assert_eq!(picture.ends, ["0.1 ms", "200 ms"]);
    let decades: Vec<&str> = picture.decades.iter().map(|d| d.label.as_str()).collect();
    assert_eq!(decades, ["1 ms", "10 ms", "100 ms"]);
    assert_eq!(picture.stems.len(), 11, "the stem at 0 and 10 echoes");
    assert_eq!(
        (picture.stems[0].at, picture.stems[0].level),
        (kudelma_canvas::BEFORE_AXIS, -0.5)
    );
    assert!(value.handles.is_empty());
    assert_eq!(picture.first_echo, 1, "the first stem after the one at 0");
    assert_eq!(picture.stems[1].level, 0.75);
    assert_eq!(
        value.readouts,
        [
            ("Time".to_string(), "10.0 ms".to_string()),
            ("Feedback".to_string(), "+50%".to_string())
        ]
    );
    assert_eq!(
        value.line,
        "Diffuser. 10.0 ms, feedback 50%, 10 echoes above minus 60 dB."
    );
    let view = crate::faces::view(d, face, 9, 5, &node.params);
    assert_eq!(view.archetype, kudelma_canvas::Archetype::Taps { signed: true });
    assert_eq!(view.name, "Diffuser taps");
}

/// The Simple Delay's band runs from T, its time, to `time_now`, on its time
/// axis, only while a cable moves the time; its sentence says the times in
/// the one format with the unit once (module-faces.md, The band shows
/// modulation).
#[test]
fn the_delay_lines_band_runs_from_its_time_to_time_now() {
    const TIME: usize = param_index!(time::DELAY, "time");
    let (controller, line) = one(&time::DELAY);
    let node = controller.graph().node(line).unwrap();
    let face = node.descriptor.face().unwrap().1;
    let (anchor, axis, spec) = crate::faces::band_terms(face, node, TIME, 48_000.0, TEMPO).unwrap();
    assert_eq!(anchor, 0.2);
    assert_eq!(axis, BandAxis::Seconds { ends: [0.0001, 2.0] });
    let still = BandSources {
        input: false,
        note: false,
        assignments: 0,
    };
    assert_eq!(crate::faces::band(still, anchor, Some([0.34; 2]), axis), None);
    let cable = BandSources {
        input: true,
        note: false,
        assignments: 0,
    };
    let band = crate::faces::band(cable, anchor, Some([0.34; 2]), axis).unwrap();
    assert!((band[0] - log_position(0.2, [0.0001, 2.0])).abs() < 1e-6);
    assert!((band[1] - log_position(0.34, [0.0001, 2.0])).abs() < 1e-6);
    assert_eq!(
        crate::faces::band_sentence(cable, &spec, anchor, Some([0.34; 2]), axis).as_deref(),
        Some("Time input moves the time 200 to 340 ms.")
    );
    // A cable down to the 1-sample floor ends the band at the axis start,
    // while the words say the real time.
    let floor = 1.0 / 48_000.0;
    let band = crate::faces::band(cable, anchor, Some([floor; 2]), axis).unwrap();
    assert_eq!(band[1], 0.0, "with one reading the band runs from T to it");
    assert_eq!(
        crate::faces::band_sentence(cable, &spec, anchor, Some([floor; 2]), axis).as_deref(),
        Some("Time input moves the time 0.02 to 200 ms.")
    );
}

/// The Simple Delay's spoken line, and its band in the running app: none
/// with the time still, and with a cable that adds 140 ms, "Simple Delay.
/// 200 ms. Time input moves the time 200 to 340 ms." and a band from 200
/// to 340 ms, read from its `time_now` (module-faces.md, The taps face, by
/// module).
#[test]
fn the_delay_lines_line_and_band_follow_a_cable_on_time() {
    use crate::Message;
    use kudelma_canvas::CanvasEvent;
    let mut app = crate::tests::app();
    let c = &mut app.session.controller;
    let line = c.add_module(&time::DELAY).unwrap();
    let up = c.add_module(&math::CONSTANT).unwrap();
    c.set(up, param!(math::CONSTANT, "value"), 0.14).unwrap();
    app.commit();
    let _ = app.send(Message::Canvas(CanvasEvent::VisibleDisplays(vec![line.0])));
    app.process(4_800);
    let _ = app.send(Message::Lights(app.watched_lights().expect("the face's read").read()));
    assert_eq!(app.face_line(line.0, 0).as_deref(), Some("Simple Delay. 200 ms."));
    assert_eq!(app.session.values.band(line.0, 0, "time"), None, "nothing moves it");

    app.session
        .controller
        .connect_ports(up, output!(math::CONSTANT, "out"), line, input!(time::DELAY, "time"))
        .unwrap();
    app.commit();
    app.process(4_800);
    let _ = app.send(Message::Lights(app.watched_lights().expect("the face's read").read()));
    assert_eq!(
        app.face_line(line.0, 0).as_deref(),
        Some("Simple Delay. 200 ms. Time input moves the time 200 to 340 ms.")
    );
    let [from, to] = app
        .session
        .values
        .band(line.0, 0, "time")
        .expect("a band from the cable");
    let axis = [0.0001, 2.0];
    assert!((from - log_position(0.2, axis)).abs() < 1e-3, "{from}");
    assert!((to - log_position(0.34, axis)).abs() < 1e-3, "{to}");
}

/// The Delay's face: its repeats on 1 ms to 8 s, the Time and Feedback
/// readouts in Seconds and the Note one in Notes, with the time it gives; no
/// handle; its name with its mode; and its spoken line, from T, the same reading as the
/// stems (delay-effect.md, When the face is built).
#[test]
fn the_delays_face_shows_its_repeats_and_readouts() {
    let (mut controller, id) = one(&fx::delay::DELAY);
    // Seconds with Ping-pong Off, the settings this test was written for. A
    // new Delay starts in Notes with Ping-pong Full.
    controller.set(id, param!(fx::delay::DELAY, "time_mode"), 0.0).unwrap();
    controller.set(id, param!(fx::delay::DELAY, "spread"), 0.0).unwrap();
    let face_value = |controller: &kudelma_core::Controller| {
        let node = controller.graph().node(id).unwrap();
        let (_, face) = node.descriptor.face().expect("the Delay has a face");
        crate::faces::value(node.descriptor, face, node, 48_000.0, TEMPO, &|_| false)
    };
    let value = face_value(&controller);
    let kudelma_canvas::FacePicture::Taps(picture) = &value.picture else {
        panic!("a taps picture")
    };
    assert_eq!(picture.ends, ["1 ms", "8 s"]);
    let decades: Vec<&str> = picture.decades.iter().map(|d| d.label.as_str()).collect();
    assert_eq!(decades, ["10 ms", "100 ms", "1 s"]);
    assert_eq!(
        (picture.stems[0].at, picture.stems[0].level),
        (0.0, 1.0),
        "the dry sound"
    );
    assert_eq!(picture.direct, Some("Dry"));
    assert_eq!(picture.first_echo, 1, "the first repeat never merges");
    assert!(value.handles.is_empty(), "its knobs set the echoes");
    assert_eq!(
        value.readouts,
        [
            ("Time".to_string(), "375 ms".to_string()),
            ("Feedback".to_string(), "40%".to_string())
        ]
    );
    assert_eq!(
        value.line,
        "Delay, Clean. 375 ms, a dotted eighth. Feedback 40%, 8 echoes above minus 60 dB."
    );
    // A face too small for its readouts drops them, and its line still
    // holds their words.
    for (_, words) in &value.readouts {
        assert!(value.line.contains(words.as_str()), "{words} in the line");
    }
    controller.set(id, param!(fx::delay::DELAY, "time_mode"), 1.0).unwrap();
    let value = face_value(&controller);
    assert_eq!(
        value.readouts[0],
        ("Note length".to_string(), "1/8 dotted, 375 ms".to_string())
    );
    controller.set(id, param!(fx::delay::DELAY, "mode"), 4.0).unwrap();
    let value = face_value(&controller);
    assert!(value.line.ends_with("Repeats follow the mode."), "{}", value.line);
    let node = controller.graph().node(id).unwrap();
    let (_, face) = node.descriptor.face().unwrap();
    let view = crate::faces::view(node.descriptor, face, 24, 6, &node.params);
    assert_eq!(view.archetype, kudelma_canvas::Archetype::Taps { signed: false });
    assert_eq!(view.name, "Delay taps, Reverse mode");
}

/// A held time: Notes at 1 bar dotted and 20 BPM holds at 16 s, so the Note
/// readout and the line say "held at 16.0 s" (module-faces.md, Marks outside
/// the axis).
#[test]
fn a_held_note_says_held() {
    let (mut controller, id) = one(&fx::delay::DELAY);
    controller.set(id, param!(fx::delay::DELAY, "time_mode"), 1.0).unwrap();
    let bar = DELAY
        .params
        .iter()
        .find(|p| p.name == "note")
        .and_then(|p| p.options.choices.iter().position(|&c| c == "1 bar dotted"))
        .unwrap();
    controller
        .set(id, param!(fx::delay::DELAY, "note"), bar as f32)
        .unwrap();
    let slow = Tempo {
        bpm: 20.0,
        quarters_per_bar: 4.0,
    };
    let node = controller.graph().node(id).unwrap();
    let (_, face) = node.descriptor.face().unwrap();
    let value = crate::faces::value(node.descriptor, face, node, 48_000.0, slow, &|_| false);
    assert_eq!(
        value.readouts[0],
        ("Note length".to_string(), "1 bar dotted, held at 16.0 s".to_string())
    );
    assert!(value.line.contains("Held at 16.0 s, a dotted bar."), "{}", value.line);
}

/// The Delay's beat ticks: the powers of two of the beat from 1/16 to a
/// whole note, and 1 bar, each at its own place on the axis, a 4/4 bar on
/// the whole note once; the Simple Delay and the Diffuser have none
/// (module-faces.md, The taps face, Beat ticks).
#[test]
fn the_delays_beat_ticks_fall_on_the_beat_and_a_bar() {
    let beats_at = |module: &'static kudelma_core::ModuleDescriptor, tempo: kudelma_core::Tempo| {
        let (controller, id) = one(module);
        let node = controller.graph().node(id).unwrap();
        let (_, face) = node.descriptor.face().unwrap();
        let value = crate::faces::value(node.descriptor, face, node, 48_000.0, tempo, &|_| false);
        let kudelma_canvas::FacePicture::Taps(picture) = value.picture else {
            panic!("a taps picture")
        };
        picture.beats
    };
    let places = |seconds: &[f32]| -> Vec<f32> { seconds.iter().map(|&s| log_position(s, [0.001, 8.0])).collect() };
    // 120 BPM: 1/16 is 125 ms, a whole note and a 4/4 bar 2 s.
    assert_eq!(
        beats_at(&fx::delay::DELAY, TEMPO),
        places(&[0.125, 0.25, 0.5, 1.0, 2.0])
    );
    let three = kudelma_core::Tempo {
        bpm: 120.0,
        quarters_per_bar: 3.0,
    };
    assert_eq!(
        beats_at(&fx::delay::DELAY, three),
        places(&[0.125, 0.25, 0.5, 1.0, 1.5, 2.0]),
        "a 3/4 bar has its own tick"
    );
    // At 20 BPM a whole note is 12 s, past the axis, so it has no tick.
    let slow = kudelma_core::Tempo {
        bpm: 20.0,
        quarters_per_bar: 4.0,
    };
    assert_eq!(beats_at(&fx::delay::DELAY, slow), places(&[0.75, 1.5, 3.0, 6.0]));
    for module in [&time::DELAY, &time::ALLPASS] {
        assert!(beats_at(module, TEMPO).is_empty(), "{module} draws no ticks");
    }
}

/// The Delay's cache key holds the tempo and the quarter notes in a bar;
/// so does the Simple Delay's, and the Diffuser's does not, since it has no
/// tempo (module-faces.md, The
/// taps face, Drawing).
#[test]
fn the_delays_key_holds_the_tempo_and_the_bar() {
    let key = |module: &'static kudelma_core::ModuleDescriptor, tempo: kudelma_core::Tempo| {
        let (controller, id) = one(module);
        let node = controller.graph().node(id).unwrap();
        let (_, face) = node.descriptor.face().unwrap();
        crate::faces::face_key(node.descriptor, face, node, &48_000.0.into(), tempo, &|_| false)
    };
    let faster = kudelma_core::Tempo { bpm: 121.0, ..TEMPO };
    let three = kudelma_core::Tempo {
        quarters_per_bar: 3.0,
        ..TEMPO
    };
    let delay = key(&fx::delay::DELAY, TEMPO);
    assert_ne!(delay, key(&fx::delay::DELAY, faster));
    assert_ne!(delay, key(&fx::delay::DELAY, three));
    assert_ne!(
        key(&time::DELAY, TEMPO),
        key(&time::DELAY, faster),
        "a note follows the tempo"
    );
    assert_eq!(key(&time::ALLPASS, TEMPO), key(&time::ALLPASS, faster));
}

/// The Delay's face under a tempo ramp, an LFO at 8 Hz on the Transport's
/// tempo, in Notes mode: each time its picture moves, in ms from the start,
/// over two seconds of frames 33 ms apart, with lights on every frame.
fn ramp_moves(reduced: bool) -> Vec<u64> {
    use crate::Message;
    use std::time::{Duration, Instant};
    let mut app = crate::tests::app();
    app.clock = crate::clock::Clock::stepped(Instant::now());
    let c = &mut app.session.controller;
    let transport = c.transport_module().expect("a new patch has its Transport");
    let delay = c.add_module(&fx::delay::DELAY).unwrap();
    let lfo = c.add_module(&lfo::LFO).unwrap();
    c.set(lfo, param!(lfo::LFO, "rate"), 8.0).unwrap();
    c.set(delay, param!(fx::delay::DELAY, "time_mode"), 1.0).unwrap();
    c.assign(
        lfo,
        output!(lfo::LFO, "out"),
        transport,
        param!(transport::TRANSPORT, "tempo"),
        0.3,
    )
    .unwrap();
    app.commit();
    if reduced {
        let _ = app.send(Message::Preferences(crate::settings::Message::ReducedMotion(
            crate::preferences::ReducedMotion::On,
        )));
    }
    let index = DELAY
        .panel
        .widgets
        .iter()
        .position(|w| w.face_spec().is_some())
        .unwrap();
    let picture = |app: &crate::App| {
        let face = app.session.values.get(delay.0, index).and_then(|v| v.face.clone());
        let face = face.expect("the Delay's face value");
        let kudelma_canvas::FacePicture::Taps(picture) = face.picture else {
            panic!("a taps picture")
        };
        picture
    };
    let mut moves = Vec::new();
    let mut last = None;
    for n in 0..60_u64 {
        app.process(1_584);
        let _ = app.send(Message::Lights(Vec::new().into()));
        let now = picture(&app);
        if last.as_ref().is_some_and(|last| *last != now) {
            moves.push(n * 33);
        }
        last = Some(now);
        app.clock.advance(Duration::from_millis(33));
    }
    moves
}

/// A tempo ramp at full motion moves the Delay's picture, its stem and its
/// beat ticks, at most every 100 ms; with reduced motion on, at most every
/// 250 ms (module-faces.md, The taps face, Drawing; Reduced motion). The
/// cap counts from the last move, and the frames come 33 ms apart, so two
/// moves are at least 132 ms apart, four frames, and 264 ms, eight frames,
/// with motion reduced: a cap any shorter fails.
#[test]
fn a_tempo_ramp_moves_the_delays_picture_at_most_every_100_ms() {
    let full = ramp_moves(false);
    assert!(full.len() >= 4, "the ramp moves the picture: {full:?}");
    assert!(
        full.windows(2).all(|pair| pair[1] - pair[0] >= 132),
        "at most every 100 ms: {full:?}"
    );
    let reduced = ramp_moves(true);
    assert!(reduced.len() >= 4, "the ramp still moves it: {reduced:?}");
    assert!(reduced.len() <= 9, "at most four times a second: {reduced:?}");
    assert!(
        reduced.windows(2).all(|pair| pair[1] - pair[0] >= 264),
        "at most every 250 ms: {reduced:?}"
    );
}

/// An edit of the tempo moves the Delay's picture at once, with no wait
/// for a boundary (module-faces.md, The taps face, Drawing).
#[test]
fn the_face_tempo_takes_an_edit_at_once_and_a_ramp_at_a_boundary() {
    use std::time::{Duration, Instant};
    let mut tempo = crate::faces::FaceTempo::default();
    let start = Instant::now();
    let every = crate::faces::FaceTempo::EVERY;
    let at = |bpm: f64| kudelma_core::Tempo { bpm, ..TEMPO };
    assert_eq!(tempo.step((at(120.0), at(120.0)), start, every), at(120.0));
    // A live change 10 ms on waits for the next boundary.
    let soon = start + Duration::from_millis(10);
    assert_eq!(tempo.step((at(120.0), at(125.0)), soon, every), at(120.0));
    let later = start + every;
    assert_eq!(tempo.step((at(120.0), at(125.0)), later, every), at(125.0));
    // An edit 10 ms after that applies at once: the face draws the tempo
    // played, 95 with an assignment on it, not the 90 the settings say.
    let edit = later + Duration::from_millis(10);
    assert_eq!(tempo.step((at(90.0), at(95.0)), edit, every), at(95.0));
    // A live change 10 ms after the edit waits a period from it.
    let soon_after = edit + Duration::from_millis(10);
    assert_eq!(tempo.step((at(90.0), at(96.0)), soon_after, every), at(95.0));
    assert_eq!(tempo.step((at(90.0), at(96.0)), edit + every, every), at(96.0));
}

/// With an assignment on the tempo, the reading played comes from the
/// engine and carries an edit only after its next block. The first live
/// change after the edit is the edit itself, so it shows at once, not as a
/// ramp; the change after it waits a period (module-faces.md, The taps
/// face, Drawing).
#[test]
fn an_edit_shows_at_once_when_its_reading_comes_a_block_later() {
    use std::time::{Duration, Instant};
    let mut tempo = crate::faces::FaceTempo::default();
    let start = Instant::now();
    let every = crate::faces::FaceTempo::EVERY;
    let at = |bpm: f64| kudelma_core::Tempo { bpm, ..TEMPO };
    let ms = |n: u64| start + Duration::from_millis(n);
    // 120 in the settings, the assignment plays 125.
    assert_eq!(tempo.step((at(120.0), at(125.0)), ms(0), every), at(125.0));
    // The edit to 130 at 500 ms: the engine still plays 125.
    assert_eq!(tempo.step((at(130.0), at(125.0)), ms(500), every), at(125.0));
    // 5 ms on, its block carries the edit: 135 shows at once, not as a ramp.
    assert_eq!(tempo.step((at(130.0), at(135.0)), ms(505), every), at(135.0));
    assert_eq!(tempo.ramped_from(), None, "the edit is no ramp");
    // The assignment's next move waits a period from that.
    assert_eq!(tempo.step((at(130.0), at(136.0)), ms(515), every), at(135.0));
    assert_eq!(tempo.step((at(130.0), at(136.0)), ms(605), every), at(136.0));
    assert_eq!(tempo.ramped_from(), Some(at(135.0)));
}

/// The cap counts from the last move, not from fixed boundaries: a live
/// change served late, at 190 ms, holds the next one until 290 ms, so two
/// moves are never closer than 100 ms however the frames fall (module-faces.md,
/// The taps face, Drawing).
#[test]
fn the_face_tempo_waits_its_cap_from_the_last_move() {
    use std::time::{Duration, Instant};
    let mut tempo = crate::faces::FaceTempo::default();
    let start = Instant::now();
    let every = crate::faces::FaceTempo::EVERY;
    let at = |bpm: f64| kudelma_core::Tempo { bpm, ..TEMPO };
    let ms = |n: u64| start + Duration::from_millis(n);
    let edited = at(120.0);
    assert_eq!(tempo.step((edited, at(120.0)), ms(0), every), at(120.0));
    assert_eq!(
        tempo.step((edited, at(121.0)), ms(190), every),
        at(121.0),
        "late, so at once"
    );
    assert_eq!(
        tempo.step((edited, at(122.0)), ms(200), every),
        at(121.0),
        "10 ms on: waits"
    );
    assert_eq!(
        tempo.step((edited, at(122.0)), ms(289), every),
        at(121.0),
        "99 ms on: waits"
    );
    assert_eq!(tempo.step((edited, at(122.0)), ms(290), every), at(122.0), "100 ms on");
}

/// Diffuse with 4 taps and the knob at 10 ms: the time is held at the mode's
/// floor times the taps, so the first repeat's last stem sits at about 65 ms,
/// and the readout and the line say "held at" and that time (module-faces.md,
/// The taps face).
#[test]
fn diffuse_with_four_taps_holds_the_time_and_says_where() {
    let (mut controller, id) = one(&fx::delay::DELAY);
    // The time is in seconds here; a new Delay starts in Notes.
    controller.set(id, param!(fx::delay::DELAY, "time_mode"), 0.0).unwrap();
    controller.set(id, param!(fx::delay::DELAY, "mode"), 2.0).unwrap();
    controller.set(id, param!(fx::delay::DELAY, "taps"), 4.0).unwrap();
    controller.set(id, param!(fx::delay::DELAY, "time"), 0.01).unwrap();
    let node = controller.graph().node(id).unwrap();
    let (_, face) = node.descriptor.face().unwrap();
    let value = crate::faces::value(node.descriptor, face, node, 48_000.0, TEMPO, &|_| false);
    let kudelma_canvas::FacePicture::Taps(picture) = &value.picture else {
        panic!("a taps picture")
    };
    let axis = [0.001, 8.0];
    let first_repeat = picture.stems.iter().rfind(|stem| !stem.faded).expect("stems");
    let (low, high) = (log_position(0.06, axis), log_position(0.07, axis));
    assert!(
        (low..high).contains(&first_repeat.at),
        "the last stem of the first repeat near 65 ms: {}",
        first_repeat.at
    );
    let (label, words) = &value.readouts[0];
    assert_eq!(label, "Time");
    assert!(words.starts_with("10.0 ms, held at 65"), "{words}");
    assert!(value.line.contains("Held at 65"), "{}", value.line);
}

/// The Delay's face widget index on its panel.
fn delay_face_index() -> usize {
    DELAY
        .panel
        .widgets
        .iter()
        .position(|w| w.face_spec().is_some())
        .expect("the Delay has a face")
}

/// An app with a Delay whose Time an LFO at `rate` Hz moves, shown on the
/// canvas, with its clock stepped by hand; with no LFO when `rate` is 0.
fn delay_under_lfo(rate: f32, reduced: bool) -> (crate::App, kudelma_core::ModuleId) {
    delay_with_lfo_on("time", rate, reduced)
}

/// As [`delay_under_lfo`], with the LFO's assignment on parameter `param`;
/// on `note` the Delay is in Notes mode.
fn delay_with_lfo_on(param: &str, rate: f32, reduced: bool) -> (crate::App, kudelma_core::ModuleId) {
    use crate::Message;
    use kudelma_canvas::CanvasEvent;
    let mut app = crate::tests::app();
    app.clock = crate::clock::Clock::stepped(std::time::Instant::now());
    let c = &mut app.session.controller;
    let delay = c.add_module(&fx::delay::DELAY).unwrap();
    // Notes for the note, Seconds for the time: a new Delay starts in Notes.
    let time_mode = if param == "note" { 1.0 } else { 0.0 };
    c.set(delay, param!(fx::delay::DELAY, "time_mode"), time_mode).unwrap();
    if rate > 0.0 {
        let lfo = c.add_module(&lfo::LFO).unwrap();
        c.set(lfo, param!(lfo::LFO, "rate"), rate).unwrap();
        c.add_assignment_named(lfo, "out", delay, param, 0.3).unwrap();
    }
    app.commit();
    if reduced {
        let _ = app.send(Message::Preferences(crate::settings::Message::ReducedMotion(
            crate::preferences::ReducedMotion::On,
        )));
    }
    let _ = app.send(Message::Canvas(CanvasEvent::VisibleDisplays(vec![delay.0])));
    (app, delay)
}

/// One frame of 33 ms: the engine runs, the light thread's `tracker` reads
/// the lights as it does, stepping them with motion reduced, what changed
/// reaches the app, and the clock moves on.
fn delay_frame(app: &mut crate::App, tracker: &mut crate::lights::Tracker) {
    app.process(1_584);
    let watch = app.watched_lights().expect("the face's read");
    let readings: Vec<f32> = watch.read().iter().map(|&(_, r)| r).collect();
    if let Some(change) = tracker.read(&watch.lights, &readings, app.clock.now()) {
        tracker.sent(&change);
        let _ = app.send(crate::Message::Lights(change.snapshot));
    }
    app.clock.advance(std::time::Duration::from_millis(33));
}

/// The Delay's band under an assignment on its Time runs from T, the knob,
/// to `time_now`, the time it moves to; with the time unmodulated there is
/// none (module-faces.md, The band shows modulation).
#[test]
fn an_assignment_on_the_delays_time_shows_a_band_from_t_to_time_now() {
    let index = delay_face_index();
    let (mut still, id) = delay_under_lfo(0.0, false);
    let mut tracker = crate::lights::Tracker::default();
    for _ in 0..4 {
        delay_frame(&mut still, &mut tracker);
    }
    assert_eq!(still.session.values.band(id.0, index, "time"), None, "nothing moves it");
    let (mut app, id) = delay_under_lfo(2.0, false);
    let mut tracker = crate::lights::Tracker::default();
    for _ in 0..8 {
        delay_frame(&mut app, &mut tracker);
    }
    let [from, to] = app
        .session
        .values
        .band(id.0, index, "time")
        .expect("a band from the assignment");
    let axis = [0.001, 8.0];
    assert!((from - log_position(0.375, axis)).abs() < 1e-3, "from T: {from}");
    // `time_now` as the face last read it: the light's reading, which the
    // readout hold keeps up to 100 ms.
    let time_now = *app.session.lights.get(&(id.0, index, 0)).expect("time_now's reading");
    assert!(
        (to - log_position(time_now, axis)).abs() < 1e-3,
        "to {to}, time now {time_now}"
    );
    assert!(
        app.face_line(id.0, index)
            .is_some_and(|line| line.contains("moves the time"))
    );
}

/// In Notes mode an assignment on Note moves the time too, so the band
/// runs from T to `time_now` and the sentence says it in times, not note
/// names (module-faces.md, The band shows modulation).
#[test]
fn an_assignment_on_note_in_notes_mode_shows_a_band_and_says_it() {
    let index = delay_face_index();
    let (mut app, id) = delay_with_lfo_on("note", 2.0, false);
    let mut tracker = crate::lights::Tracker::default();
    for _ in 0..12 {
        delay_frame(&mut app, &mut tracker);
    }
    let time_now = *app.session.lights.get(&(id.0, index, 0)).expect("time_now's reading");
    assert!((time_now - 0.375).abs() > 1e-3, "the LFO moved the note: {time_now}");
    let [from, to] = app
        .session
        .values
        .band(id.0, index, "time")
        .expect("a band from the assignment on Note");
    let axis = [0.001, 8.0];
    assert!((from - log_position(0.375, axis)).abs() < 1e-3, "from T: {from}");
    assert!(
        (to - log_position(time_now, axis)).abs() < 1e-3,
        "to {to}, time now {time_now}"
    );
    let sentence = "1 assignment moves the time 375 to 500 ms.";
    let line = app.face_line(id.0, index).expect("its line");
    assert!(line.contains(sentence), "{sentence:?} in {line:?}");
    let text = app.session.values.face_text(id.0, index).expect("its description");
    assert!(text.contains(sentence), "{sentence:?} in {text:?}");
}

/// With reduced motion on, the Delay's band under an LFO at 8 Hz moves only
/// on the first frame past each 250 ms boundary; with nothing moving it and
/// a still tempo, the face's picture is the same with motion reduced and
/// not (module-faces.md, Reduced motion).
#[test]
fn with_reduced_motion_the_delays_band_steps_and_a_still_face_is_the_same() {
    let index = delay_face_index();
    let (mut app, id) = delay_under_lfo(8.0, true);
    let mut tracker = crate::lights::Tracker::default();
    let mut moves = Vec::new();
    let mut last = None;
    for n in 0..60_u64 {
        delay_frame(&mut app, &mut tracker);
        let band = app.session.values.band(id.0, index, "time");
        if last.is_some() && last != Some(band) {
            moves.push(n * 33);
        }
        last = Some(band);
    }
    assert!(moves.len() >= 3, "the band still moves: {moves:?}");
    assert!(moves.len() <= 9, "at most four times a second: {moves:?}");
    assert!(
        moves.windows(2).all(|pair| pair[1] - pair[0] >= 250 - 33),
        "at most every 250 ms: {moves:?}"
    );
    let face_of = |reduced: bool| {
        let (mut app, id) = delay_under_lfo(0.0, reduced);
        let mut tracker = crate::lights::Tracker::default();
        (0..20)
            .map(|_| {
                delay_frame(&mut app, &mut tracker);
                app.session.values.get(id.0, index).and_then(|v| v.face.clone())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(face_of(true), face_of(false), "a still face draws the same frames");
}

/// The band's sentence on the Delay in Notes mode says the shared unit
/// once, from T, the note's time, to the time used: "1 assignment moves
/// the time 375 to 500 ms." (module-faces.md, The band shows modulation).
#[test]
fn the_delays_band_sentence_in_notes_says_the_unit_once() {
    let (mut controller, id) = one(&fx::delay::DELAY);
    controller.set(id, param!(fx::delay::DELAY, "time_mode"), 1.0).unwrap();
    let node = controller.graph().node(id).unwrap();
    let face = node.descriptor.face().unwrap().1;
    let time = param_index!(DELAY, "time");
    let (anchor, axis, spec) = crate::faces::band_terms(face, node, time, 48_000.0, TEMPO).unwrap();
    assert_eq!(anchor, 0.375, "a dotted eighth at 120 BPM");
    let one_assignment = BandSources {
        input: false,
        note: false,
        assignments: 1,
    };
    assert_eq!(
        crate::faces::band_sentence(one_assignment, &spec, anchor, Some([0.5; 2]), axis).as_deref(),
        Some("1 assignment moves the time 375 to 500 ms.")
    );
}

mod tempo;

/// The Modulated Delay's face with `mode`, at rest.
fn modulated(mode: f32) -> FaceValue {
    let (mut controller, id) = one(&fx::modulated_delay::MODULATED_DELAY);
    let index = param_index!(fx::modulated_delay::MODULATED_DELAY, "mode");
    controller.set_param(id, index, mode).unwrap();
    let node = controller.graph().node(id).unwrap();
    let (_, face) = node.descriptor.face().expect("the Modulated Delay has a face");
    crate::faces::value(node.descriptor, face, node, 48_000.0, TEMPO, &|_| false)
}

/// The Modulated Delay's face: the dry sound, the rest stem with the Delay
/// handle, and the Depth handle on the band's far end, clear of it.
#[test]
fn the_modulated_delays_face_shows_its_sweep() {
    let value = modulated(0.0);
    let kudelma_canvas::FacePicture::Taps(picture) = &value.picture else {
        panic!("a taps picture")
    };
    assert_eq!(picture.ends, ["0.5 ms", "80 ms"]);
    assert_eq!(picture.direct, Some("Dry"));
    assert_eq!(picture.stems.len(), 2);
    let band = picture.sweep.expect("a band").band;
    assert!(band[0] < picture.stems[1].at && picture.stems[1].at < band[1]);
    assert!(value.handles.is_empty());
    let kudelma_canvas::FacePicture::Taps(vibrato) = modulated(4.0).picture else {
        panic!("a taps picture")
    };
    assert_eq!(vibrato.stems.len(), 1, "Vibrato has no dry sound");
}

/// Each copy's place comes from its own reading, and with reduced motion
/// there is none.
#[test]
fn the_copies_stand_still_with_reduced_motion() {
    let d = &fx::modulated_delay::MODULATED_DELAY;
    let (widget, face) = d.face().unwrap();
    let id = kudelma_core::ModuleId(7);
    let mut readings = crate::faces::FaceReadings::default();
    let first = face.reads.iter().position(|read| *read == "copy1").unwrap();
    readings.reads.insert((id.0, widget, first), 0.4);
    let moving = live(id, widget, face, &readings);
    assert_eq!(moving.copies, [0.4, 0.0, 0.0, 0.0, 0.0, 0.0]);
    readings.reduced = true;
    assert!(!live(id, widget, face, &readings).shows());
}

/// The app hands the face the copies its light thread read: a sweep is one
/// of the pictures that move from display values.
#[test]
fn the_apps_readings_hold_the_sweeps_copies() {
    let mut app = crate::tests::app_with_text(
        r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "core.fx.modulated-delay@1")])"#,
    );
    let (widget, face) = fx::modulated_delay::MODULATED_DELAY.face().unwrap();
    let copy = face.reads.iter().position(|read| *read == "copy1").unwrap();
    app.session.lights.insert((1, widget, copy), 0.4);
    let live = live(kudelma_core::ModuleId(1), widget, face, &app.face_readings());
    assert_eq!(live.copies[0], 0.4);
}

/// The Diffuser shows both its values in one row, and its direct sound has
/// a column of its own: at the shortest time it is inside the well,
/// left of the axis, where the first echo stands (delay.md, the Diffuser).
#[test]
fn the_diffusers_direct_sound_has_its_own_column() {
    let (mut controller, id) = one(&time::ALLPASS);
    controller
        .set_param(id, param_index!(time::ALLPASS, "time"), 0.0)
        .unwrap();
    let node = controller.graph().node(id).unwrap();
    let (_, face) = node.descriptor.face().unwrap();
    let layout = crate::faces::own_layout(node.descriptor, face, &node.params).expect("its panel has the face");
    assert_eq!(layout.readout_rows, 1, "one row holds both");
    let value = crate::faces::value(node.descriptor, face, node, 48_000.0, TEMPO, &|_| false);
    assert_eq!(value.readouts.len(), 2);
    let kudelma_canvas::FacePicture::Taps(picture) = &value.picture else {
        panic!("a taps picture")
    };
    let at = |stem: usize| kudelma_canvas::echo_x(&layout, picture.stems[stem].at);
    assert!(at(0) > kudelma_style::DARK.faces.well.inset, "inside the well");
    assert!(at(0) < layout.plot.x && layout.plot.x <= at(1), "left of the axis");
}
