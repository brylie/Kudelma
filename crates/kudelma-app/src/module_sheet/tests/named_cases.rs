//! The named cases that a module adds to its sheet.

use super::*;

/// A case that asks for nothing.
const NOTHING: cases::Case = cases::Case {
    label: "bogus",
    values: &[],
    tempo: None,
    assigned: None,
    focus: None,
    control: None,
    open: false,
    armed: None,
    hover: None,
    held: None,
    also_held: None,
    pushed: None,
    playing: None,
    swept: None,
    zoom: None,
    companions: &[],
    driven: false,
    voices: None,
    seconds: None,
    played: false,
    in_major: false,
    level_db: None,
    chord: None,
    new_notes: None,
    midi: None,
    face_hover: false,
    more_contrast: false,
    scenes: None,
    data: None,
};

/// Each named case holds its values, its tempo, and its pose.
#[test]
fn each_case_holds_what_it_names() {
    let line = sheet(time::DELAY.id, SHORT);
    let time = param!(time::DELAY, "time").index();
    for (words, value) in [("Time 1.0 ms", 0.001), ("Time 200 ms", 0.2), ("Time 2.0 s", 2.0)] {
        assert_eq!(params(&line, &cell(&line, words))[time], value, "{words}");
    }
    let delay = sheet(fx::delay::DELAY.id, SHORT);
    let module = delay.module;
    let notes = cell(
        &delay,
        "Notes, 2 bars dotted at 30 BPM: held at 16.0 s, the band from an LFO on Note",
    );
    let held = params(&delay, &notes);
    let spec = |name| &module.params[module.param_index(name).unwrap()];
    assert_eq!(
        param::format(spec("time_mode"), held[param!(fx::delay::DELAY, "time_mode").index()]),
        "Notes"
    );
    assert_eq!(
        param::format(spec("note"), held[param!(fx::delay::DELAY, "note").index()]),
        "2 bars dotted"
    );
    let graph = delay.patches[notes.patch].session.controller.graph();
    let transport = graph
        .nodes()
        .find(|(_, node)| node.descriptor.id == transport::TRANSPORT.id)
        .map(|(_, node)| node)
        .expect("a Transport");
    let tempo = param!(transport::TRANSPORT, "tempo").index();
    assert_eq!(transport.params[tempo], 30.0);
}

/// A case that names what the module does not have, or a value it cannot hold, is an
/// error that says so.
#[test]
fn a_case_that_does_not_fit_its_module_is_an_error() {
    let module = module_view::find(fx::delay::DELAY.id, true).unwrap();
    use cases::Set;
    let bogus = |case: cases::Case| with_case(module, &case).err().unwrap_or_default();
    for (case, says) in [
        (
            cases::Case {
                values: &[("nothing", Set::Number(1.0))],
                ..NOTHING
            },
            "no parameter",
        ),
        (
            cases::Case {
                values: &[("mode", Set::Choice("Loud"))],
                ..NOTHING
            },
            "no choice",
        ),
        (
            cases::Case {
                values: &[("feedback", Set::Number(500.0))],
                ..NOTHING
            },
            "out of range",
        ),
        (
            cases::Case {
                assigned: Some("nothing"),
                ..NOTHING
            },
            "no parameter",
        ),
        (
            cases::Case {
                held: Some(("nothing", 1.0)),
                ..NOTHING
            },
            "no input",
        ),
        (
            cases::Case {
                playing: Some(("nothing", [1.0; 2])),
                ..NOTHING
            },
            "no input",
        ),
    ] {
        let error = bogus(case);
        assert!(error.contains(says), "{error}");
    }
}

/// Audio Out's cases play into it, each side at its own level, so its meter
/// shows on the sheet: the right bar as the left one or lower, and the light
/// on past 0 dB only (module-faces.md, The meter in a port row).
#[test]
fn audio_outs_cases_move_its_meter() {
    let sheet = sheet(kudelma_modules::io::AUDIO_OUT.id, 24_000);
    let shown = |label: &str| {
        let cell = cell(&sheet, label);
        let value = sheet.patches[cell.patch].session.values.get(module_view::MODULE, 0);
        let value = value.expect("the meter's value");
        (
            value.position,
            value.right.map(|(rms, _)| rms),
            value.clip,
            value.text.clone(),
        )
    };
    let (left, right, clip, text) = shown("Playing at \u{2212}12 dB");
    assert!(
        left > 0.0 && right.is_none_or(|right| right == left),
        "{left} {right:?}"
    );
    assert!(!clip);
    assert_eq!(text, "Peak \u{2212}12.0 dB.");
    let (left, right, clip, _) = shown("Louder on the left");
    assert!(right.expect("a right side") < left);
    assert!(!clip);
    let (_, _, clip, text) = shown("Past 0 dB: the light is on");
    assert!(clip, "{text}");
}

/// A held input reaches the module as its value, even past the Constant's
/// range, so the Number's long readouts show the number the case names.
#[test]
fn a_held_input_carries_its_value_past_the_constants_range() {
    let module = &display::NUMBER;
    for value in [-1234.567_f32, 0.233_33, 1e-6] {
        let case = cases::Case {
            label: "held",
            values: &[],
            tempo: None,
            assigned: None,
            focus: None,
            control: None,
            open: false,
            armed: None,
            hover: None,
            held: Some(("in", value)),
            also_held: None,
            pushed: None,
            playing: None,
            swept: None,
            zoom: None,
            companions: &[],
            driven: false,
            voices: None,
            seconds: None,
            played: false,
            in_major: false,
            level_db: None,
            chord: None,
            new_notes: None,
            midi: None,
            face_hover: false,
            more_contrast: false,
            scenes: None,
            data: None,
        };
        let patch = with_case(module, &case).expect("the case builds");
        let mut app = open(patch, ReducedMotion::Off).expect("the patch opens");
        app.run_engine(STILL);
        let graph = app.session.controller.graph();
        let (id, _) = graph
            .nodes()
            .find(|(_, node)| node.descriptor.id == module.id)
            .expect("the Number");
        let read = app.session.controller.display(id, 0).expect("its value");
        assert!((read - value).abs() <= value.abs() * 1e-5, "{value}: read {read}");
    }
}

/// A case's handle is found by a parameter it moves, along or across, and
/// one that no handle moves is an error.
#[test]
fn a_case_names_its_handle_by_a_parameter() {
    let eq = sheet(eq::EQ.id, 1);
    let (widget, _) = eq.face_handles().unwrap();
    assert_eq!(eq.handle_of("low_freq"), Some((widget, 1)));
    assert_eq!(eq.handle_of("low_gain"), Some((widget, 1)));
    assert_eq!(eq.handle_of("nothing"), None);
}

/// The link cases put the pictured module in the state their labels name:
/// a companion of its name joins it, and a Send placed first keeps the
/// name (routing.md, Send and receive, rule 10).
#[test]
fn the_link_cases_show_their_states() {
    use kudelma_core::LinkState;
    let state = |module: &'static kudelma_core::ModuleDescriptor, label: &str| {
        let case = cases::of(module)
            .iter()
            .find(|case| case.label.starts_with(label))
            .expect("the case");
        let app = open(with_case(module, case).expect("the case builds"), ReducedMotion::Off).expect("the patch opens");
        app.session
            .controller
            .graph()
            .link_state(kudelma_core::ModuleId(module_view::MODULE))
    };
    let (send, receive) = (&kudelma_modules::route::SEND, &kudelma_modules::route::RECEIVE);
    assert_eq!(state(send, "Joined"), Some(LinkState::Send { receives: 2 }));
    assert_eq!(state(send, "Another Send"), Some(LinkState::SendTaken));
    assert_eq!(state(receive, "Joined"), Some(LinkState::Joined));
}

/// A sheet draws the waves of the table that an empty slot plays, Basic's
/// four, as the app does: its levels are built before the first block
/// (`docs/design/wavetables.md`, rule 15).
#[test]
fn a_wavetable_sheet_shows_the_tables_waves() {
    let patch = with_values(&kudelma_modules::osc::WAVETABLE, &[]);
    let app = open(patch, ReducedMotion::Off).expect("the Wavetable opens");
    let (index, _) = kudelma_modules::osc::WAVETABLE.face().expect("a face");
    let face = app.session.values.get(1, index).and_then(|value| value.face.as_ref());
    let kudelma_canvas::FacePicture::Wave(picture) = &face.expect("a value").picture else {
        panic!("a wave picture");
    };
    assert_eq!(picture.stack.as_ref().map(|stack| stack.waves.len()), Some(4));
}
