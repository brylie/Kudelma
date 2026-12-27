//! Tests for the copies strip in the app: its marks are the copies that play
//! (module-faces.md, The copies strip).

use super::*;
use kudelma_core::{EngineConfig, create_engine, output, param};
use kudelma_modules::{math, osc::OSCILLATOR};

/// The strip's marks after an Oscillator with `unison`, and with a Constant
/// that raises it by `raise` of its range, has played 0.1 s.
fn marks(unison: f32, raise: f32) -> Vec<CopyMark> {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::with_sample_rate(48_000.0));
    let c = &mut parts.controller;
    let id = c.add_module(&OSCILLATOR).unwrap();
    c.set(id, param!(OSCILLATOR, "unison"), unison).unwrap();
    c.set(id, param!(OSCILLATOR, "drift"), 0.0).unwrap();
    if raise > 0.0 {
        let one = c.add_module(&math::CONSTANT).unwrap();
        c.set(one, param!(math::CONSTANT, "value"), 1.0).unwrap();
        let (from, to) = (output!(math::CONSTANT, "out"), param!(OSCILLATOR, "unison"));
        c.assign(one, from, id, to, raise).unwrap();
    }
    c.commit().unwrap();
    let mut out = [[0.0; 4_800]; 2];
    let [left, right] = &mut out;
    parts.engine.process(left, right);
    let widgets = OSCILLATOR.panel.widgets;
    let index = widgets
        .iter()
        .position(|w| w.face_spec().is_some_and(|face| matches!(face.draws, FaceDraw::Copies)))
        .expect("a strip");
    let mut values = kudelma_canvas::PanelValues::new();
    fill(
        &mut values,
        &parts.controller,
        &kudelma_patch::Hierarchy::flat(),
        (id, index),
        ("Oscillator copies".to_string(), &Default::default()),
    );
    let live = values.copies_live(id.0, index).expect("the strip reads");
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
