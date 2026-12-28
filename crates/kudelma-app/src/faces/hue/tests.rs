//! Tests for the hues of a picture's lines and the small shapes that go with
//! them.

use super::*;
use kudelma_canvas::GRID;
use kudelma_modules::filter;
use kudelma_style::text::text_width_in;

/// Every built-in module that draws several responses in one graph has a
/// small shape for each, beside a name that still fits whole; the hues run
/// over the whole scale in the order of the output list, and they are at most
/// four (visual-system.md, A scale of hues).
#[test]
fn every_sibling_response_has_its_shape_and_its_hue() {
    let mut found = Vec::new();
    for d in kudelma_modules::registry().iter() {
        let Some((_, face)) = d.face() else { continue };
        let count = face.responses().len();
        let mut app = crate::tests::app();
        // The transport is there already, and it has one response.
        let Ok(id) = app.session.controller.add_module(d) else {
            assert!(count < 2, "{}", d.id);
            continue;
        };
        app.commit();
        let module = app.session.scene.module(id.0).expect("on the canvas");
        assert!(module.inputs.iter().all(|port| port.response.is_none()), "{}", d.id);
        let shown: Vec<_> = module.outputs.iter().filter_map(|port| port.response).collect();
        if count < 2 {
            assert!(shown.is_empty(), "{}: one response needs no shape", d.id);
            continue;
        }
        assert_eq!(shown.len(), count, "{}", d.id);
        assert!(count <= 4, "{}: more hues than a player can tell apart", d.id);
        assert_eq!((shown[0].hue, shown[count - 1].hue), (0.0, 1.0), "{}", d.id);
        assert!(shown.windows(2).all(|two| two[0].hue < two[1].hue), "{}", d.id);
        for (index, port) in module.outputs.iter().enumerate() {
            let text = &kudelma_style::DARK.canvas.text;
            let wide = text_width_in(&port.label, text.label, text.label_weight);
            // As a tile gives it: a name may run a little into the gap.
            let room = module.label_width(true, index) + kudelma_style::DARK.canvas.label_overrun;
            assert!(wide <= room, "{}: {} is {wide} wide in {room}", d.id, port.label);
        }
        let params = d.default_params();
        let hues: Vec<_> = (0..count).filter_map(|index| of(face, d, &params, index)).collect();
        assert_eq!(hues, shown.iter().map(|port| port.hue).collect::<Vec<_>>(), "{}", d.id);
        let widget = module.panel.widgets.iter().position(|w| w.face().is_some()).unwrap();
        assert!(module.widget_bounds(widget).unwrap().height > 5.0 * GRID);
        found.push(d.id);
    }
    found.sort_unstable();
    assert_eq!(found, [filter::CROSSOVER.id, filter::ONEPOLE.id, filter::SVF.id]);
}

/// What a gate is set to has the hue of its place among the openings behind
/// it, and past the ends it has the end's.
#[test]
fn a_gates_setting_stands_among_its_openings() {
    let near = |value: f32, place: f32| {
        let got = among(&[0.3, 0.6, 1.0], value);
        assert!((got - place).abs() < 1e-6, "{value}: {got}, not {place}");
    };
    near(0.0, 0.0);
    near(0.3, 0.0);
    near(0.45, 0.25);
    near(0.6, 0.5);
    near(0.8, 0.75);
    near(1.0, 1.0);
    let d = &filter::low_pass_gate::LOW_PASS_GATE;
    let (_, face) = d.face().expect("a face");
    assert!(of(face, d, &d.default_params(), 0).is_some());
    let (_, ladder) = filter::LADDER.face().expect("a face");
    assert_eq!(of(ladder, &filter::LADDER, &filter::LADDER.default_params(), 0), None);
}
