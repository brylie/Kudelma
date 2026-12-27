use super::*;
use crate::faces::tests::{face_of, one};
use kudelma_modules::level::AMP;

/// The draw of the Amplifier's face.
fn draw() -> LevelCurveDraw {
    match AMP.face().expect("a face").1.draws {
        kudelma_core::FaceDraw::LevelCurve(draw) => draw,
        _ => panic!("a level curve"),
    }
}

/// These levels, by voice.
fn levels(of: &[f32]) -> LevelsLive {
    let mut live = LevelsLive::default();
    for (slot, &level) in live.levels.iter_mut().zip(of) {
        *slot = Some(level);
    }
    live
}

/// The still words name the face, its response, and the gain as the knob
/// says it, and the 0 dB line is half way up, since the top is a factor of 2.
#[test]
fn the_still_words_name_the_response_and_the_gain() {
    let (controller, id) = one(&AMP);
    let node = controller.graph().node(id).unwrap();
    let value = value(&AMP, face_of(node), &draw(), node);
    assert_eq!(value.line, "Amplifier level curve, Linear response. Gain +0.0 dB.");
    let FacePicture::LevelCurve(picture) = &value.picture else {
        panic!("a level curve");
    };
    assert_eq!(picture.unity, 0.5);
    let points = &value.curves[0].points;
    assert_eq!((points[0], points[POINTS - 1]), ([0.0, 0.0], [1.0, 0.5]));
}

/// The words count the notes and give the loudest after the response and
/// the gain. A silent voice does not count.
#[test]
fn the_words_count_the_notes_and_give_the_loudest() {
    let params = [1.0, 0.0];
    let words = |live: Option<&LevelsLive>| live_words(&draw(), &params, live);
    assert_eq!(words(None), "Level reads 1.");
    assert_eq!(words(Some(&LevelsLive::default())), "No level.");
    assert_eq!(words(Some(&levels(&[0.5]))), "1 note at \u{2212}6 dB.");
    assert_eq!(words(Some(&levels(&[0.1, 1.0, 0.5]))), "3 notes, the loudest at 0 dB.");
    // With Gain at nothing, the notes are there and silent.
    assert_eq!(
        live_words(&draw(), &[0.0, 0.0], Some(&levels(&[1.0]))),
        "1 note at \u{2212}\u{221e} dB."
    );
}

/// With no cable in Level no voice has a dot. With one, each voice over the
/// least level has its own.
#[test]
fn each_voice_has_a_dot_only_under_a_cable() {
    let (mut controller, id) = one(&AMP);
    let widget = AMP.face().unwrap().0;
    let mut readings = FaceReadings::default();
    let mut read = |index: usize, value: f32| {
        readings.reads.insert((id.0, widget, index), value);
    };
    read(VOICE_READS + MAX_VOICE_VALUES, 3.0);
    read(VOICE_READS, 0.8);
    read(VOICE_READS + 1, 0.001);
    read(VOICE_READS + 2, 0.3);
    let live_now = |controller: &Controller| {
        let node = controller.graph().node(id).unwrap();
        live(controller, (id, node, widget, face_of(node)), &draw(), &readings)
    };
    assert_eq!(live_now(&controller), None);
    let source = controller.add_module(&AMP).unwrap();
    controller
        .connect(
            kudelma_core::OutputRef {
                module: source,
                port: 0,
            },
            kudelma_core::InputRef { module: id, port: 1 },
        )
        .unwrap();
    let live = live_now(&controller).expect("a cable");
    assert_eq!(live.levels[..4], [Some(0.8), None, Some(0.3), None]);
}

/// The dashed curve is drawn only where the values in use differ from the
/// knobs' enough to see.
#[test]
fn the_dashed_curve_shows_only_a_change() {
    assert!(live_points(&draw(), &[1.0, 0.0], &[1.0, 0.0]).is_empty());
    let moved = live_points(&draw(), &[1.0, 0.0], &[2.0, 0.0]);
    assert_eq!(moved.last(), Some(&[1.0, 1.0]));
}
