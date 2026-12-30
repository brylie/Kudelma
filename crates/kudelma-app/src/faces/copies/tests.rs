//! Tests for the copies strip in the app: its marks are the copies that play
//! (module-faces.md, The copies strip).

use super::*;
use kudelma_core::{EngineConfig, create_engine, output, param, param_index};
use kudelma_modules::{math, osc::OSCILLATOR};

/// The strip among the Oscillator's widgets, and what it draws.
fn strip() -> (usize, &'static CopiesDraw) {
    let faces = OSCILLATOR.panel.widgets.iter().enumerate();
    let mut strips = faces.filter_map(|(index, widget)| match &widget.face_spec()?.draws {
        FaceDraw::Copies(draw) => Some((index, draw)),
        _ => None,
    });
    strips.next().expect("a strip")
}

/// What the strip shows after an Oscillator with `set` and with a Constant
/// that raises `raised.0` by `raised.1` of its range has played 0.1 s.
fn shown(set: &[(&str, f32)], raised: Option<(&str, f32)>) -> CopiesLive {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::with_sample_rate(48_000.0));
    let c = &mut parts.controller;
    let id = c.add_module(&OSCILLATOR).unwrap();
    let index = |name: &str| OSCILLATOR.param_index(name).expect("a parameter");
    for (name, value) in set {
        c.set_param(id, index(name), *value).unwrap();
    }
    if let Some((name, raise)) = raised {
        let one = c.add_module(&math::CONSTANT).unwrap();
        c.set(one, param!(math::CONSTANT, "value"), 1.0).unwrap();
        let from = c.output(one, output!(math::CONSTANT, "out")).unwrap();
        c.add_assignment(from, id, index(name), raise).unwrap();
    }
    c.commit().unwrap();
    let mut out = [[0.0; 4_800]; 2];
    let [left, right] = &mut out;
    parts.engine.process(left, right);
    let (widget, draw) = strip();
    let mut values = kudelma_canvas::PanelValues::new();
    let node = parts.controller.graph().node(id).unwrap();
    fill(
        &mut values,
        &parts.controller,
        &kudelma_patch::Hierarchy::flat(),
        (id, node, widget),
        ("Oscillator copies".to_string(), draw, &Default::default()),
    );
    *values.copies_live(id.0, widget).expect("the strip reads")
}

/// The copies heard with this Unison and no drift, raised by `raise` of its
/// range.
fn marks(unison: f32, raise: f32) -> Vec<CopyMark> {
    let raised = (raise > 0.0).then_some(("unison", raise));
    let live = shown(&[("unison", unison), ("drift", 0.0)], raised);
    live.marks.into_iter().filter(|mark| mark.level > 0.0).collect()
}

/// One copy has no mark. Three have one each, the outer two at Detune's 14
/// cents, and a fourth part way in has a low one.
#[test]
fn the_marks_are_the_copies_that_play() {
    assert!(marks(1.0, 0.0).is_empty());
    let mut three: Vec<f32> = marks(3.0, 0.0).iter().map(|mark| mark.cents).collect();
    three.sort_by(f32::total_cmp);
    assert_eq!(three, [-14.0, 0.0, 14.0]);
    let part = marks(3.4, 0.0);
    assert_eq!(part.len(), 4);
    assert!((part[3].level - 0.4).abs() < 0.02, "{part:?}");
}

/// The marks follow the Unison that sounds, with its modulation: set to 1 and
/// raised by two sevenths of its way, it shows three.
#[test]
fn the_marks_follow_modulation() {
    let raised = marks(1.0, 2.0 / 7.0);
    let full = raised.iter().filter(|mark| mark.level > 0.98).count();
    assert_eq!(full, 3, "{raised:?}");
}

/// The ripples follow the Drift speed that plays: a quick drift has none, set
/// or by a cable.
#[test]
fn a_quick_drift_has_no_ripples() {
    let slow = [("unison", 8.0), ("drift", 0.3)];
    assert_eq!(shown(&slow, None).ripples, 1.0);
    assert_eq!(shown(&[("unison", 8.0), ("drift", 0.0)], None).ripples, 0.0);
    assert_eq!(shown(&[("unison", 8.0), ("drift_speed", 50.0)], None).ripples, 0.0);
    assert_eq!(shown(&slow, Some(("drift_speed", 1.0))).ripples, 0.0);
}

/// The cloud is built when Unison, Detune, or Drift is set, once each time, and
/// for nothing else: not for another knob of the tile, not as the copies drift,
/// and not when a cable moves Detune (ADR-0119).
#[test]
fn only_its_own_settings_build_the_cloud() {
    let builds = || kudelma_canvas::stats::RenderCounts::this_thread().mesh_builds;
    let (widget, draw) = strip();
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::with_sample_rate(48_000.0));
    let id = parts.controller.add_module(&OSCILLATOR).unwrap();
    let one = parts.controller.add_module(&math::CONSTANT).unwrap();
    let mut values = kudelma_canvas::PanelValues::new();
    let mut frame = |parts: &mut kudelma_core::EngineParts, set: Option<(usize, f32)>| {
        if let Some((param, value)) = set {
            parts.controller.set_param(id, param, value).unwrap();
        }
        parts.controller.commit().unwrap();
        let mut out = [[0.0; 4_800]; 2];
        let [left, right] = &mut out;
        parts.engine.process(left, right);
        let before = builds();
        fill(
            &mut values,
            &parts.controller,
            &kudelma_patch::Hierarchy::flat(),
            (id, parts.controller.graph().node(id).unwrap(), widget),
            ("Oscillator copies".to_string(), draw, &Default::default()),
        );
        let live = *values.copies_live(id.0, widget).unwrap();
        (builds() - before, live)
    };
    let index = |name: &str| OSCILLATOR.param_index(name).unwrap();
    assert_eq!(frame(&mut parts, None).0, 0, "one copy has no cloud");
    for (name, value) in [("unison", 8.0), ("detune", 30.0), ("drift", 1.0)] {
        assert_eq!(frame(&mut parts, Some((index(name), value))).0, 1, "{name}");
    }
    for (name, value) in [("tune", 0.5), ("stereo", 1.0), ("drift_speed", 9.0), ("seed", 4.0)] {
        assert_eq!(frame(&mut parts, Some((index(name), value))).0, 0, "{name}");
    }
    let (_, before) = frame(&mut parts, None);
    let (built, after) = frame(&mut parts, None);
    assert_eq!(built, 0, "the copies drift");
    assert_ne!(before, after, "the copies drift");
    let from = output!(math::CONSTANT, "out");
    parts
        .controller
        .assign(one, from, id, param!(OSCILLATOR, "detune"), 0.5)
        .unwrap();
    assert_eq!(frame(&mut parts, None).0, 0, "a cable on Detune");
}

/// The axis the module works its cloud out on is the one the strip draws: a
/// copy at the end of Detune is over its own light.
#[test]
fn the_cloud_and_the_bands_share_an_axis() {
    let (_, draw) = strip();
    let mut params: Vec<f32> = OSCILLATOR.params.iter().map(|spec| spec.default).collect();
    params[param_index!(OSCILLATOR, "unison")] = 2.0;
    params[param_index!(OSCILLATOR, "drift")] = 0.01;
    for detune in [5.0, 14.0, 60.0, 100.0] {
        params[param_index!(OSCILLATOR, "detune")] = detune;
        let light = (draw.cloud)(&params).light;
        let right = light.len() / 2..light.len();
        let brightest = right.max_by(|a, b| light[*a].total_cmp(&light[*b])).unwrap();
        let at = brightest as f32 / (light.len() - 1) as f32;
        let band = kudelma_canvas::copy_place(detune);
        assert!((at - band).abs() < 0.011, "{detune} cents: {at} and {band}");
    }
}
