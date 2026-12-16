//! A body face's words and picture (module-faces.md, The body form).

use super::*;
use crate::faces::tests::one;
use loom_core::{ModuleDescriptor, ParamKey, param};
use loom_modules::acoustic::{BARS_AND_BELLS, BOWED_STRING, SHAKER_AND_SCRAPER, STRING_SECTION};

/// What the face says and draws for instrument `index`.
fn shown(index: f32, now: BodyNow, voices: u32) -> FaceValue {
    shown_on(
        &BARS_AND_BELLS,
        param!(BARS_AND_BELLS, "instrument"),
        index,
        now,
        voices,
    )
}

/// The same on the face of `module`, whose instruments are `list`.
fn shown_on(module: &'static ModuleDescriptor, list: ParamKey, index: f32, now: BodyNow, voices: u32) -> FaceValue {
    let (mut controller, id) = one(module);
    controller.set(id, list, index).unwrap();
    let face = module.face().expect("a face").1;
    value(module, face, controller.graph().node(id).unwrap(), now, voices)
}

/// The spoken line: its stable name first, then the place, the ring time,
/// and which voice it is.
#[test]
fn the_line_reads_in_order() {
    let rest = shown(0.0, BodyNow::default(), 1);
    assert_eq!(rest.line, "Bars and Bells body, Marimba instrument. Position 84%.");
    let now = BodyNow {
        swing: 0.4,
        rings: 0.72,
        ..BodyNow::default()
    };
    let rings = shown(0.0, now, 4);
    assert!(
        rings
            .line
            .starts_with("Bars and Bells body, Marimba instrument. Position 84%. Rings 720 ms."),
        "{}",
        rings.line
    );
    assert!(rings.line.ends_with(super::super::VOICE_ONE), "{}", rings.line);
}

/// An instrument struck in one place has no handle and does not name one.
#[test]
fn a_kalimba_has_no_place() {
    let value = shown(6.0, BodyNow::default(), 1);
    assert!(!value.handles[0].shown);
    assert!(!value.line.contains("Position"), "{}", value.line);
}

/// Each instrument draws what it is.
#[test]
fn each_instrument_has_its_shape() {
    use loom_canvas::BodyShape::{Bar, Bowl, Tine, Tube};
    for (index, shape) in [Bar, Bar, Bar, Bar, Tube, Bowl, Tine, Bar].into_iter().enumerate() {
        let FacePicture::Body(picture) = shown(index as f32, BodyNow::default(), 1).picture else {
            panic!("not a body");
        };
        assert_eq!(picture.shape, shape, "{index}");
    }
}

/// A note struck in the app reaches the face: the body swings, and the ring
/// time is told. A moving swing does not build the tile's picture again.
#[test]
fn a_note_moves_the_body() {
    let mut app = crate::module_sheet::open(
        crate::module_view::driven(&BARS_AND_BELLS),
        crate::preferences::ReducedMotion::Off,
    )
    .unwrap();
    app.run_engine(24_000);
    let widget = 0;
    let module = crate::module_view::MODULE;
    let values = &app.session.values;
    let swing = values.body_live(module, widget).expect("a swing").swing;
    assert!(swing > 0.0 && swing <= 1.0, "{swing}");
    let text = values.face_text(module, widget).expect("a description");
    assert!(text.contains("Rings "), "{text}");
}

/// A shaker tells how long its beads take to settle, and a scraper how long its
/// stroke is.
#[test]
fn the_word_before_the_time_suits_the_instrument() {
    let list = param!(SHAKER_AND_SCRAPER, "instrument");
    let line = |index: f32, rings: f32| {
        let now = BodyNow {
            rings,
            ..BodyNow::default()
        };
        shown_on(&SHAKER_AND_SCRAPER, list, index, now, 1).line
    };
    let (shaken, scraped) = (line(0.0, 0.14), line(4.0, 0.417));
    assert!(shaken.contains("Settles 140 ms."), "{shaken}");
    assert!(scraped.contains("Stroke 417 ms."), "{scraped}");
}

/// A bowed string tells how long its bow lasts, and one word when that matters
/// more; a section tells how many play.
#[test]
fn a_bowed_string_says_what_matters() {
    let now = BodyNow {
        rings: 3.2,
        ..BodyNow::default()
    };
    let one = shown_on(&BOWED_STRING, param!(BOWED_STRING, "instrument"), 1.0, now, 1);
    assert_eq!(
        one.line,
        "Bowed String body, Viola instrument. Position 10%. Bow 3.2 s."
    );
    let hard = shown_on(&BOWED_STRING, param!(BOWED_STRING, "weight"), 1.2, now, 1);
    assert!(hard.line.ends_with("Growls."), "{}", hard.line);
    let many = shown_on(&STRING_SECTION, param!(STRING_SECTION, "players"), 5.0, now, 1);
    assert!(many.line.ends_with("12 players."), "{}", many.line);
}
