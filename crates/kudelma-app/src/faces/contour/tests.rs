use super::*;
use crate::faces::tests::one;
use kudelma_modules::env::ENVELOPE;

/// The Envelope's value: it starts and ends at 0.
fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, held: Option<f32>) -> FaceValue {
    super::value(d, face, node, held, Levels::from(0.0))
}

/// An Envelope's node with its defaults, and then `params` set.
fn node(params: &[(&str, f32)]) -> Node {
    let (controller, id) = one(&ENVELOPE);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(name, value) in params {
        let index = ENVELOPE.param_index(name).unwrap();
        node.params[index] = value;
    }
    node
}

/// The Envelope's face.
fn face() -> &'static FaceSpec {
    ENVELOPE.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap()
}

/// The line says the settings the mode shows, in shape order, and leaves
/// out a delay and a hold of 0.
#[test]
fn the_line_says_the_four_stages() {
    let value = value(&ENVELOPE, face(), &node(&[]), None);
    assert_eq!(
        value.line,
        "Envelope contour, ADSR mode. Attack 10.0 ms, decay 200 ms, sustain 0.70, release 300 ms."
    );
    let held = value_words_of(&node(&[("hold", 0.05)]));
    assert!(held.contains("hold 50.0 ms"), "{held}");
}

/// The line of `node`.
fn value_words_of(node: &Node) -> String {
    value(&ENVELOPE, face(), node, None).line
}

/// Each part of the line ends on its corner: the attack's at the peak, the
/// sustain's at its level, and the release's at the end of the axis.
#[test]
fn the_parts_end_on_the_corners() {
    let value = value(&ENVELOPE, face(), &node(&[]), None);
    let [delay, attack, _hold, decay, sustain, release] = value.handles[..] else {
        panic!("six handles");
    };
    assert_eq!((delay.x, delay.y), (0.0, 0.0));
    assert_eq!(attack.y, 1.0);
    assert!((decay.y - 0.7).abs() < 1e-6);
    assert!((sustain.y - 0.7).abs() < 1e-6);
    assert!(sustain.x > decay.x);
    assert!((release.x - 1.0).abs() < 1e-6);
}

/// AR hides the hold, the decay, and the sustain, as their boxes hide.
#[test]
fn a_mode_hides_its_parts() {
    let value = value(&ENVELOPE, face(), &node(&[("mode", 2.0)]), None);
    let shown: Vec<bool> = value.handles.iter().map(|h| h.shown).collect();
    assert_eq!(shown, [true, true, false, false, false, true]);
}

/// A held axis keeps the attack's corner where the drag began: a longer
/// attack under it moves the corner right, where afresh it would rescale.
#[test]
fn a_held_axis_keeps_the_scale() {
    let before = value(&ENVELOPE, face(), &node(&[]), None);
    let seconds = (match face().draws {
        FaceDraw::Contour(draw) => draw.contour,
        _ => unreachable!(),
    })(&node(&[]).params)
    .seconds();
    let longer = node(&[("attack", 0.1)]);
    let held = value(&ENVELOPE, face(), &longer, Some(seconds));
    let afresh = value(&ENVELOPE, face(), &longer, None);
    assert!(held.handles[1].x > before.handles[1].x);
    assert!(
        held.handles[1].x > afresh.handles[1].x,
        "the held axis does not shrink the others"
    );
}

/// The live words name each playing voice by number and stage, one voice
/// as "Voice 1: decay.", and nothing at idle (module-faces.md, One voice).
#[test]
fn the_live_words_name_each_voice_and_stage() {
    assert_eq!(live_words(&[(0, ContourPart::Decay)]), ["Voice 1: decay."]);
    assert_eq!(live_words(&[(2, ContourPart::Release)]), ["Voice 3: release."]);
    let three = [
        (0, ContourPart::Decay),
        (1, ContourPart::Sustain),
        (2, ContourPart::Release),
    ];
    assert_eq!(live_words(&three), ["3 voices: 1 decay, 2 sustain, 3 release."]);
    assert!(live_words(&[]).is_empty());
}

/// Readings for the Envelope's face, module 1 widget `widget`: `count`
/// voices, the voice at each index of `places` at that place.
fn voice_readings(widget: usize, count: usize, places: &[(usize, f32)]) -> FaceReadings {
    let mut readings = FaceReadings::default();
    readings
        .reads
        .insert((1, widget, VOICE_READS + MAX_VOICE_VALUES), count as f32);
    for voice in 0..count {
        let place = places.iter().find(|(v, _)| *v == voice).map_or(0.0, |&(_, p)| p);
        readings.reads.insert((1, widget, VOICE_READS + voice), place);
    }
    readings
}

/// The face's widget index on the Envelope's panel.
fn widget() -> usize {
    ENVELOPE
        .panel
        .widgets
        .iter()
        .position(|w| w.face_spec().is_some())
        .unwrap()
}

/// Idle voices draw no dot and are not counted past the eighth: twelve
/// voices at rest show nothing, not "+4" (module-faces.md, One voice).
#[test]
fn idle_voices_have_no_dots() {
    let readings = voice_readings(widget(), 12, &[]);
    let (live, stages) = live(ModuleId(1), widget(), face(), &node(&[]), &readings, None);
    assert!(live.every_voice);
    assert!(!live.any());
    assert_eq!(live.more, 0);
    assert!(stages.is_empty());
}

/// Voices that play past the eighth still take the first dots, in voice
/// order, and the line names them by their own numbers.
#[test]
fn late_voices_take_the_first_dots() {
    let readings = voice_readings(widget(), 12, &[(8, 2.5), (9, 4.5), (10, 6.5)]);
    let (live, stages) = live(ModuleId(1), widget(), face(), &node(&[]), &readings, None);
    assert_eq!(live.dots.iter().flatten().count(), 3);
    assert!(live.dots[..3].iter().all(Option::is_some));
    assert_eq!(live.more, 0);
    assert_eq!(live_words(&stages), ["3 voices: 9 attack, 10 decay, 11 release."]);
}

/// Twelve playing voices: eight dots, and "+4" for the rest.
#[test]
fn past_eight_playing_voices_the_rest_are_counted() {
    let places: Vec<(usize, f32)> = (0..12).map(|voice| (voice, 5.5)).collect();
    let readings = voice_readings(widget(), 12, &places);
    let (live, stages) = live(ModuleId(1), widget(), face(), &node(&[]), &readings, None);
    assert!(live.dots.iter().all(Option::is_some));
    assert_eq!(live.more, 4);
    assert_eq!(stages.len(), 12);
}

/// Before any voice values come, the face shows voice 1 from its own read.
#[test]
fn without_voice_values_the_face_shows_voice_1() {
    let mut readings = FaceReadings::default();
    let read = face().reads.iter().position(|r| *r == "place").unwrap();
    readings.reads.insert((1, widget(), read), 4.5);
    let (live, stages) = live(ModuleId(1), widget(), face(), &node(&[]), &readings, None);
    assert!(!live.every_voice);
    assert!(live.dots[0].is_some());
    assert_eq!(live_words(&stages), ["Voice 1: decay."]);
}

/// The parts of the line at `params`.
fn parts(params: &[(&str, f32)]) -> Vec<Vec<[f32; 2]>> {
    picture(&value(&ENVELOPE, face(), &node(params), None)).parts.clone()
}

/// Each stage is the part of the line between its corners, and one ends where the
/// next starts, so the parts are the whole line. A stage of no length has no
/// line: at the defaults the delay and the hold. AR's flat top belongs to no
/// control (module-faces.md, The contour form).
#[test]
fn each_stage_is_a_part_of_the_line() {
    let ends = |part: &Vec<[f32; 2]>| Some((*part.first()?, *part.last()?));
    let six = parts(&[("delay", 0.1), ("hold", 0.05)]);
    assert_eq!(six.len(), 6);
    for pair in six.windows(2) {
        let (before, after) = (ends(&pair[0]).expect("a line"), ends(&pair[1]).expect("a line"));
        assert_eq!(before.1, after.0);
    }
    assert_eq!((six[0][0], six[5].last()), ([0.0, 0.0], Some(&[1.0, 0.0])));
    let is_there = |params: &[(&str, f32)]| parts(params).iter().map(|part| part.len() > 1).collect::<Vec<_>>();
    assert_eq!(is_there(&[]), [false, true, false, true, true, true]);
    let ar = parts(&[("mode", 2.0)]);
    let (attack, release) = (ends(&ar[1]).expect("a line"), ends(&ar[5]).expect("a line"));
    assert!(attack.1[0] < release.0[0], "the flat top between them is no part");
    assert!(ar[2].is_empty() && ar[3].is_empty(), "AR has no hold and no decay");
    let value = value(&ENVELOPE, face(), &node(&[("mode", 2.0)]), None);
    assert!(!value.handles[4].shown, "and no Sustain to drag");
}

/// The two corners of the part that repeats at `params`.
fn corners(params: &[(&str, f32)]) -> Option<[[f32; 2]; 2]> {
    let value = value(&ENVELOPE, face(), &node(params), None);
    picture(&value).repeat.as_ref().map(|repeat| repeat.corners)
}

/// With Loop on in ADSR there is no flat part, so the Sustain's part is the
/// level itself, across the part that repeats. The outline follows it.
#[test]
fn a_loops_lower_level_is_the_sustains_part() {
    for sustain in [0.0, 0.45, 0.7, 1.0] {
        let params = [("loop", 1.0), ("sustain", sustain)];
        let looped = parts(&params);
        let [[left, foot], [right, top]] = corners(&params).expect("an outline");
        assert_eq!(looped[4], [[left, sustain], [right, sustain]]);
        assert_eq!((foot, top), (sustain, 1.0));
        assert_eq!(looped[3].last(), looped[4].last(), "it ends with the decay");
        assert_eq!(looped[4].last(), looped[5].first(), "where the release starts");
    }
}

/// The outline is there only while something repeats, and holds the whole hump
/// in AD. Its line is the same with Loop on and off there.
#[test]
fn only_a_loop_has_an_outline() {
    assert_eq!(corners(&[]), None);
    assert_eq!(corners(&[("mode", 2.0), ("loop", 1.0)]), None, "AR has no loop");
    let ad = [("mode", 1.0), ("loop", 1.0)];
    assert_eq!(corners(&ad), Some([[0.0, 0.0], [1.0, 1.0]]));
    let line = |params: &[(&str, f32)]| value(&ENVELOPE, face(), &node(params), None);
    assert_eq!(line(&ad).curves[0].points, line(&ad[..1]).curves[0].points);
    assert_ne!(line(&ad).key, line(&ad[..1]).key, "the switch draws the tile again");
    assert!(!line(&ad).handles[4].shown, "AD has no Sustain to drag");
}

/// The shape that a modulated Loop plays is laid out on its own stages, left to
/// right, also where the set shape has a plateau and it has none.
#[test]
fn a_modulated_loop_draws_no_line_back() {
    let FaceDraw::Contour(draw) = face().draws else {
        panic!("a contour");
    };
    let (off, on) = (node(&[]).params, node(&[("loop", 1.0)]).params);
    for (set, live) in [(&off, &on), (&on, &off)] {
        let points = live_points(draw, set, live, [0.0, 1.0]);
        assert!(!points.is_empty());
        assert!(points.windows(2).all(|pair| pair[0][0] <= pair[1][0]), "{points:?}");
    }
}

/// A Function Generator's value with `params` set and its input at `rest`.
fn rise_and_fall(params: &[(&str, f32)], rest: f32) -> FaceValue {
    let d = &kudelma_modules::env::FUNCTION_GENERATOR;
    let (controller, id) = one(d);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(name, value) in params {
        node.params[d.param_index(name).unwrap()] = value;
    }
    let face = d.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap();
    super::value(d, face, &node, None, Levels::from(rest))
}

/// The contour picture of a value.
fn picture(value: &FaceValue) -> &ContourPicture {
    let FacePicture::Contour(picture) = &value.picture else {
        panic!("a contour picture");
    };
    picture
}

/// A shape that falls to its input stands on the input's level. The plot
/// starts at 0 for an input over 0, and at the input for one under it.
#[test]
fn a_shape_stands_on_its_input() {
    let first = |value: &FaceValue| value.curves[0].points[0][1];
    let at_zero = rise_and_fall(&[], 0.0);
    assert_eq!((first(&at_zero), picture(&at_zero).zero), (0.0, 0.0));
    let above = rise_and_fall(&[], 0.5);
    assert_eq!((first(&above), picture(&above).zero), (0.5, 0.0));
    let below = rise_and_fall(&[], -1.0);
    assert_eq!((first(&below), picture(&below).zero), (0.0, 0.5));
    assert_eq!(picture(&below).rest, Some("In"));
    assert_ne!(at_zero.key, below.key, "a moved input draws again");
}

/// Loop has an outline round the whole shape, from the input's level to 1, also
/// for an input over 1. Hold draws no fall, and with it nothing repeats. The
/// words say both. The picture has no handles.
#[test]
fn a_loop_and_a_hold_show_and_are_said() {
    let corners = |value: &FaceValue| picture(value).repeat.as_ref().map(|repeat| repeat.corners);
    let once = rise_and_fall(&[], 0.0);
    assert!(corners(&once).is_none() && once.handles.is_empty());
    for (rest, foot, top) in [(0.0, 0.0, 1.0), (0.5, 0.5, 1.0), (-1.0, 0.0, 1.0), (2.0, 0.5, 1.0)] {
        let looping = rise_and_fall(&[("loop", 1.0)], rest);
        assert_eq!(corners(&looping), Some([[0.0, foot], [1.0, top]]), "In at {rest}");
        assert!(looping.line.ends_with(", loops."), "{}", looping.line);
    }
    let held = rise_and_fall(&[("hold", 1.0), ("loop", 1.0)], 0.0);
    assert!(corners(&held).is_none());
    assert!(held.line.ends_with(", holds at the top."), "{}", held.line);
}

/// A shape with no handles still says its times: in seconds, or as the notes
/// that Notes sets them to.
#[test]
fn a_rise_and_a_fall_say_their_times() {
    let seconds = rise_and_fall(&[], 0.0);
    assert_eq!(seconds.line, "Function Generator contour. Rise 10.0 ms, fall 200 ms.");
    let notes = rise_and_fall(&[("time_mode", 1.0), ("loop", 1.0)], 0.0);
    assert_eq!(
        notes.line,
        "Function Generator contour. Rise note 1/16, fall note 1/4, loops."
    );
}

/// The Function Generator's dots with its input at `rest`, for voices each
/// at a place and a level, and the axis they stand on.
fn dots(rest: f32, voices: &[[f32; 2]]) -> (Vec<[f32; 2]>, Levels) {
    let d = &kudelma_modules::env::FUNCTION_GENERATOR;
    let (controller, id) = one(d);
    let node = controller.graph().node(id).unwrap();
    let widget = d.panel.widgets.iter().position(|w| w.face_spec().is_some()).unwrap();
    let face = d.panel.widgets[widget].face_spec().unwrap();
    let mut readings = FaceReadings::default();
    let mut read = |index: usize, value: f32| readings.reads.insert((id.0, widget, index), value);
    read(face.reads.iter().position(|name| *name == "in").unwrap(), rest);
    read(VOICE_READS + MAX_VOICE_VALUES, voices.len() as f32);
    for (voice, &[place, level]) in voices.iter().enumerate() {
        read(VOICE_READS + voice, place);
        read(SECOND_READS + voice, level);
    }
    let (live, _) = live(id, widget, face, node, &readings, None);
    let levels = Levels::now((id, widget), face, d, &readings);
    (live.dots.into_iter().flatten().collect(), levels)
}

/// Each voice's dot stands at its own level: two voices halfway through falls
/// to 0 and to 0.5 are at 0.5 and 0.75, at one place across.
#[test]
fn each_voice_has_a_height_of_its_own() {
    let (dots, _) = dots(0.0, &[[9.5, 0.5], [9.5, 0.75]]);
    assert_eq!([dots[0][1], dots[1][1]], [0.5, 0.75]);
    assert_eq!(dots[0][0], dots[1][0]);
}

/// A rise that starts from 0 while the input is at 0.5 has its dot at the
/// level that plays, under the line, as far across as the rise is.
#[test]
fn a_rise_from_another_level_leaves_the_line() {
    let (at_start, _) = dots(0.5, &[[7.0, 0.0]]);
    let (halfway, _) = dots(0.5, &[[7.5, 0.5]]);
    assert_eq!([at_start[0][1], halfway[0][1]], [0.0, 0.5]);
    // The rise is 10 ms of the 210 ms across.
    assert!((halfway[0][0] - 0.5 * 10.0 / 210.0).abs() < 1e-5, "{halfway:?}");
}

/// A voice that plays past the plot takes that end of the axis to the next
/// whole number, so its dot shows, and the axis stays while the voice moves.
/// One at rest does not.
#[test]
fn a_voice_past_the_plot_makes_room() {
    for level in [-0.3, -0.6] {
        let (dots, levels) = dots(0.0, &[[9.5, 0.5], [9.5, level]]);
        assert_eq!(levels.axis, [-1.0, 1.0]);
        assert!((dots[1][1] - (level + 1.0) / 2.0).abs() < 1e-6, "{dots:?}");
    }
    for level in [1.3, 1.6] {
        let (dots, levels) = dots(0.0, &[[9.5, 0.5], [9.5, level]]);
        assert_eq!(levels.axis, [0.0, 2.0]);
        assert!((dots[1][1] - level / 2.0).abs() < 1e-6, "{dots:?}");
    }
    assert_eq!(dots(0.0, &[[9.5, 0.5], [0.0, -0.6]]).1.axis, [0.0, 1.0]);
}
