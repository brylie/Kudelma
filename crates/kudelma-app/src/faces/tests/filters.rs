//! Tests for the filters' still curves (module-faces.md, Multimode Filter's
//! responses; Where a filter starts to sing; Biquad's curve).

use super::*;
use crate::Message;
use kudelma_canvas::CanvasEvent;
use kudelma_modules::math;

/// The face's value for `id` in `controller`, with nothing cabled.
fn at_rest(controller: &Controller, id: ModuleId) -> FaceValue {
    let node = controller.graph().node(id).unwrap();
    let context = ResponseContext::from(48_000.0);
    value(node.descriptor, face_of(node), node, context, TEMPO, &|_| false)
}

/// With no cable every response is lit, in the picture and in the spoken
/// line. With one, that output's is, and the others are behind it.
#[test]
fn every_response_is_lit_until_one_is_patched() {
    for (d, count) in [(&filter::SVF, 4), (&filter::ONEPOLE, 2), (&filter::LADDER, 1)] {
        let (controller, id) = one(d);
        let value = at_rest(&controller, id);
        assert_eq!((value.curves.len(), value.resting.len()), (count, 0), "{}", d.name);
        assert_eq!(value.line.contains("high-pass"), count > 1, "{}", value.line);
        let node = controller.graph().node(id).unwrap();
        let first = d.outputs[0].name;
        let one = super::value(
            d,
            face_of(node),
            node,
            48_000.0,
            TEMPO,
            &|port| matches!(port, Port::Out(output) if output == first),
        );
        assert_eq!((one.curves.len(), one.resting.len()), (1, count - 1), "{}", d.name);
        assert!(!one.line.contains("high-pass"), "{}", one.line);
    }
}

/// Gentle Filter's low half and high half have one height at its cutoff, 3 dB
/// down.
#[test]
fn the_gentle_halves_cross_at_the_cutoff() {
    let (controller, id) = one(&filter::ONEPOLE);
    let value = at_rest(&controller, id);
    let cutoff = controller.graph().node(id).unwrap().params[kudelma_core::param_index!(filter::ONEPOLE, "cutoff")];
    let at = axis_position(cutoff);
    let near = |points: &[[f32; 2]]| {
        let apart = |point: &&[f32; 2]| (point[0] - at).abs();
        points.iter().min_by(|a, b| apart(a).total_cmp(&apart(b))).unwrap()[1]
    };
    let (low, high) = (near(&value.curves[0].points), near(&value.curves[1].points));
    assert!((low - high).abs() < 0.02, "{low} and {high}");
    let down = height(-3.01, [-48.0, 24.0]);
    assert!((low - down).abs() < 0.02, "{low} at {down}");
}

/// The Ladder's readouts say Drive, and at full Resonance that it can sing;
/// under the tick, and on the 12 dB slope, it says no such thing.
#[test]
fn the_ladder_says_where_it_can_sing() {
    let (mut controller, id) = one(&filter::LADDER);
    let said = |controller: &Controller| {
        let value = at_rest(controller, id);
        let words: Vec<_> = value
            .readouts
            .iter()
            .map(|(label, words)| format!("{label} {words}"))
            .collect();
        (words.join(", "), value.line)
    };
    let (readouts, line) = said(&controller);
    assert!(readouts.contains("Drive"), "{readouts}");
    assert!(
        !readouts.contains("sing") && !line.contains("sing"),
        "{readouts}: {line}"
    );
    controller.set(id, param!(filter::LADDER, "resonance"), 1.0).unwrap();
    let (readouts, line) = said(&controller);
    assert!(readouts.contains(", can sing"), "{readouts}");
    assert!(line.contains("Can sing."), "{line}");
    controller.set(id, param!(filter::LADDER, "slope"), 0.0).unwrap();
    assert!(!said(&controller).0.contains("sing"));
}

/// An app with `target`, and a constant of `level` cabled into its `port`.
fn app_with(target: &'static kudelma_core::ModuleDescriptor, port: &str, level: f32) -> (crate::App, ModuleId) {
    let mut app = crate::tests::app();
    let c = &mut app.session.controller;
    let id = c.add_module(target).unwrap();
    let constant = c.add_module(&math::CONSTANT).unwrap();
    c.set(constant, param!(math::CONSTANT, "value"), level).unwrap();
    c.connect_named(constant, "out", id, port).unwrap();
    app.commit();
    let _ = app.send(Message::Canvas(CanvasEvent::VisibleDisplays(vec![id.0])));
    (app, id)
}

/// Plays and takes the display values the app watches.
fn play_and_read(app: &mut crate::App) {
    app.process(24_000);
    let lights = app.watched_lights().expect("the face's reads").read();
    let _ = app.send(Message::Lights(lights));
}

/// A Ladder that rings says so; at a low Resonance it does not.
#[test]
fn a_singing_ladder_says_so() {
    for (resonance, sings) in [(1.0, true), (0.5, false)] {
        let (mut app, id) = app_with(&filter::LADDER, "in", 0.5);
        let c = &mut app.session.controller;
        c.set(id, param!(filter::LADDER, "resonance"), resonance).unwrap();
        app.commit();
        play_and_read(&mut app);
        assert_eq!(app.session.values.is_singing(id.0, 0), sings, "resonance {resonance}");
        let value = app.session.values.get(id.0, 0).and_then(|value| value.face.as_ref());
        let (place, words) = value.and_then(|value| value.singing.clone()).expect("its words");
        assert_eq!(value.unwrap().readouts[place].0, "Resonance");
        assert!(words.ends_with(", singing"), "{words}");
    }
}

/// A cable into a Biquad's coefficient moves its live curve.
#[test]
fn a_cable_into_a_coefficient_moves_the_live_curve() {
    let (mut app, id) = app_with(&filter::biquad::BIQUAD, "forward1", 0.8);
    play_and_read(&mut app);
    assert_eq!(app.session.values.live_curves(id.0, 0).len(), 1);
}
