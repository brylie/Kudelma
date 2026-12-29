//! Tests for the slide rows in the app, on Glide (module-faces.md, The slide
//! rows).

use super::*;
use kudelma_core::{input, output, param};
use kudelma_modules::{math::CONSTANT, pitch::GLIDE};

/// What Glide's face shows at `each_slide`, with a cable in or not and with
/// `voices` as each voice's distance and time left: its value, its dots, and
/// its line.
fn shown(each_slide: f32, cabled: bool, voices: &[(f32, f32)]) -> (FaceValue, SlidesLive, String) {
    let (mut controller, id) = crate::faces::tests::one(&GLIDE);
    controller.set(id, param!(GLIDE, "each_slide"), each_slide).unwrap();
    if cabled {
        let note = controller.add_module(&CONSTANT).unwrap();
        controller
            .connect_ports(note, output!(CONSTANT, "out"), id, input!(GLIDE, "pitch"))
            .unwrap();
    }
    controller.commit().unwrap();
    let (widget, face) = GLIDE.face().expect("a face");
    let FaceDraw::Slides(draw) = face.draws else {
        panic!("not slide rows");
    };
    let mut readings = FaceReadings::default();
    if !voices.is_empty() {
        let count = voices.len() as f32;
        readings
            .reads
            .insert((id.0, widget, VOICE_READS + MAX_VOICE_VALUES), count);
    }
    for (voice, &(gap, left)) in voices.iter().enumerate() {
        readings.reads.insert((id.0, widget, VOICE_READS + voice), gap);
        readings.reads.insert((id.0, widget, SECOND_READS + voice), left);
    }
    let mut values = PanelValues::new();
    let node = controller.graph().node(id).unwrap().clone();
    let from = (id, &node, widget, face);
    fill(&mut values, &controller, &Hierarchy::flat(), from, (&draw, &readings));
    let value = values
        .get(id.0, widget)
        .and_then(|v| v.face.clone())
        .expect("a picture");
    let live = values.slides_live(id.0, widget).cloned().expect("dots");
    (value, live, line_now(&controller, from, &draw, &readings))
}

/// With no cable in it is the example: three lines that arrive together, or
/// the longer way later, and the time that is set.
#[test]
fn with_no_cable_it_shows_what_the_choice_does() {
    let (value, live, line) = shown(0.0, false, &[]);
    let FacePicture::Slides(SlidesPicture::Example { slides, word, .. }) = value.picture else {
        panic!("{:?}", value.picture);
    };
    assert_eq!(slides.map(|slide| slide[1]), [1.0; 3]);
    assert_eq!((word, live.words.as_str()), ("new note", ""));
    assert_eq!(line, "Glide slides. No cable in. Each slide takes 300 ms.");
    let (value, _, line) = shown(1.0, false, &[]);
    let FacePicture::Slides(SlidesPicture::Example { slides, word, .. }) = value.picture else {
        panic!("{:?}", value.picture);
    };
    assert_eq!(word, "1 octave");
    assert!(
        slides[0][1] == 1.0 && slides[1][1] < 0.6 && slides[2][1] < 0.3,
        "{slides:?}"
    );
    assert!(
        line.starts_with("Glide slides. No cable in. One octave takes 1."),
        "{line}"
    );
}

/// With a cable, a dot is as far from its note as its voice, and the words
/// say how long is left, rounded up.
#[test]
fn a_dot_and_the_time_are_the_voice_s() {
    let (value, live, line) = shown(0.0, true, &[(-5.0, 7.41)]);
    assert_eq!(value.picture, FacePicture::Slides(SlidesPicture::Rows(1)));
    assert_eq!((live.gaps[0], live.words.as_str()), (-5.0, "7.5 s to go"));
    assert_eq!(line, "Glide slides. 1 voice, 1 sliding. 7.5 seconds to go.");
}

/// A voice that has arrived stands on its note, also when the last time that
/// was sent is a hair over 0.
#[test]
fn an_arrived_voice_stands_on_its_note() {
    for last in [(0.0, 0.0), (-0.004, 0.01)] {
        let (_, live, line) = shown(0.0, true, &[last]);
        assert_eq!((live.gaps[0], live.words.as_str()), (0.0, "All there"));
        assert_eq!(line, "Glide slides. 1 voice, there.");
    }
}

/// A time is rounded up to a tenth, and a whole tenth stays.
#[test]
fn the_time_left_is_rounded_up() {
    for (seconds, shown) in [(5.0, 5.0), (0.3, 0.3), (0.31, 0.4), (0.03, 0.1), (119.96, 120.0)] {
        assert!(
            (tenths_up(seconds) - shown).abs() < 1e-4,
            "{seconds}: {}",
            tenths_up(seconds)
        );
    }
    let words = live_words(
        &SlidesLive {
            words: "7.5 s to go".to_string(),
            ..SlidesLive::default()
        },
        5,
        4,
    );
    assert_eq!(words, "5 voices, 4 sliding. 7.5 seconds to go.");
}
