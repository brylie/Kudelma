//! Tests for the split face in the app: where its stems stand, its words,
//! and what a cable in the modulator's place changes.

use super::*;
use crate::a11y::tree::tile_id;
use crate::faces::tests::one;
use crate::ui_test::Ui;
use kudelma_core::{input, output, param};
use kudelma_modules::fx::ring::RING;
use kudelma_modules::osc::OSCILLATOR;
use kudelma_ui_core::Point;

/// The face's value at `frequency` in Hz and `mix`.
fn at(frequency: f32, mix: f32, cabled: bool) -> FaceValue {
    let (controller, id) = one(&RING);
    let mut node = controller.graph().node(id).unwrap().clone();
    node.params[param!(RING, "frequency").index()] = frequency;
    node.params[param!(RING, "mix").index()] = mix;
    let face = RING.face().unwrap().1;
    value(&RING, face, &node, cabled)
}

/// The value's picture.
fn picture(value: &FaceValue) -> &SplitPicture {
    let FacePicture::Split(picture) = &value.picture else {
        panic!("a split picture");
    };
    picture
}

/// Up to the tone's own 440 Hz the axis ends at 880 Hz, so the tone stands in
/// the middle, and the difference and the sum at equal distances from it.
#[test]
fn the_sides_stand_at_equal_distances_from_the_tone() {
    for frequency in [50.0, 100.0, 440.0] {
        let value = at(frequency, 1.0, false);
        let picture = picture(&value);
        assert_eq!(picture.tone, 0.5);
        let [difference, sum] = picture.sides;
        assert!((sum - 0.5 - frequency / 880.0).abs() < 1e-6, "{frequency}: {sum}");
        assert!((0.5 - difference - frequency / 880.0).abs() < 1e-6, "{frequency}");
        assert!(!picture.folded, "{frequency}");
    }
}

/// Above the tone's frequency the axis ends at the sum, and the difference
/// is folded back past 0 Hz, where it sounds.
#[test]
fn above_the_tone_the_axis_follows_the_sum_and_the_difference_folds() {
    let value = at(2_000.0, 1.0, false);
    let picture = picture(&value);
    let [difference, sum] = picture.sides;
    assert_eq!(sum, 1.0);
    assert!((difference - 1_560.0 / 2_440.0).abs() < 1e-6);
    assert!((picture.tone - 440.0 / 2_440.0).abs() < 1e-6);
    assert!(picture.folded);
    assert!(value.line.contains(FOLDED), "{}", value.line);
}

/// Mix sets the heights: Dry is the tone alone, AM the tone at a half with a
/// quarter on each side, and Ring a half on each side with no tone left.
#[test]
fn mix_sets_the_heights() {
    for (mix, kept, side) in [(0.0, 1.0, 0.0), (0.5, 0.5, 0.25), (1.0, 0.0, 0.5)] {
        let value = at(100.0, mix, false);
        assert_eq!((picture(&value).kept, picture(&value).level), (kept, side), "mix {mix}");
    }
}

/// However small the spacing, the side stems stay the least gap from the
/// tone, on both sides of it.
#[test]
fn close_stems_stop_at_the_least_distance() {
    let width = crate::faces::transfer::own_plot_width(&RING, RING.face().unwrap().1, &[]);
    let gap = kudelma_style::DARK.chrome.space.gap;
    // A slow sine, and a difference folded back to beside the tone.
    for frequency in [0.1, 5.0, 879.0, 881.0] {
        let value = at(frequency, 1.0, false);
        let picture = picture(&value);
        for side in picture.sides {
            assert!((side - picture.tone).abs() * width >= gap - 1e-3, "{frequency}");
        }
    }
}

/// The modulated sum is drawn where the module plays it, and not where it
/// stands with the set one.
#[test]
fn a_modulated_sum_is_drawn_where_it_plays() {
    let FaceDraw::Split(draw) = RING.face().unwrap().1.draws else {
        panic!("a split face");
    };
    let set: Vec<f32> = RING.params.iter().map(|p| p.default).collect();
    let mut live = set.clone();
    assert!(live_points(&RING, draw, &set, &live).is_empty());
    live[param!(RING, "frequency").index()] = 300.0;
    assert_eq!(live_points(&RING, draw, &set, &live), [[740.0, 0.0], [740.0, 0.5]]);
}

/// Below 20 Hz the row under the axis and the words say tremolo and its
/// rate, except when dry, where nothing trembles.
#[test]
fn a_slow_spacing_reads_as_tremolo() {
    let slow = at(5.0, 0.5, false);
    assert!(
        picture(&slow).under.starts_with("Tremolo 5"),
        "{}",
        picture(&slow).under
    );
    assert!(slow.line.contains("Tremolo 5"), "{}", slow.line);
    assert_eq!(picture(&at(5.0, 0.0, false)).under, "");
    assert_eq!(picture(&at(20.0, 0.5, false)).under, "");
}

/// With a cable the side stems keep their spacing, dashed; the row under the
/// axis says what sets the spacing now; and no word or readout names
/// Frequency.
#[test]
fn a_cable_takes_the_spacing_away() {
    let value = at(100.0, 1.0, true);
    assert!(picture(&value).unknown);
    assert_eq!(picture(&value).sides, picture(&at(100.0, 1.0, false)).sides);
    assert_eq!(picture(&value).under, CABLE_SPACING);
    assert_eq!(value.readouts[0], (String::new(), String::new()));
    assert_eq!(value.readouts[1].0, "Mix");
    assert!(value.line.contains(CABLED), "{}", value.line);
    assert!(!value.line.to_lowercase().contains("frequency"), "{}", value.line);
    assert_ne!(value.key, at(100.0, 1.0, false).key);
}

/// The module's face finds the cable in the graph.
#[test]
fn the_face_sees_the_cable_in_the_graph() {
    let (mut controller, id) = one(&RING);
    let face = RING.face().unwrap().1;
    assert!(!cabled(controller.graph(), id, &RING, face));
    let osc = controller.add_module(&OSCILLATOR).unwrap();
    controller
        .connect_ports(osc, output!(OSCILLATOR, "out"), id, input!(RING, "modulator"))
        .unwrap();
    assert!(cabled(controller.graph(), id, &RING, face));
}

/// The whole spoken line at the defaults.
#[test]
fn the_line_says_both_settings() {
    assert_eq!(
        at(100.0, 1.0, false).line,
        "Ring Modulator sum and difference. Frequency 100 Hz, mix Ring."
    );
}

/// The face has no handle, and still reads out both values, each with room
/// for its widest text, in one row.
#[test]
fn a_face_with_no_handle_reads_out_its_values() {
    let value = at(100.0, 1.0, false);
    assert!(value.handles.is_empty());
    let readout = |label: &str, words: &str| (label.to_string(), words.to_string());
    assert_eq!(value.readouts, [readout("Frequency", "100 Hz"), readout("Mix", "Ring")]);
    assert_eq!(value.widest.len(), 2);
    let (index, face) = RING.face().unwrap();
    let (width, height) = RING.widget_size(&RING.panel.widgets[index]);
    let view = crate::faces::view(&RING, face, width, height, &[]);
    assert_eq!(view.readout_rows, 1);
}

/// The face is a focus stop with its spoken line and no slider, and a drag
/// of the Frequency knob moves the picture's axis with it.
#[test]
fn the_picture_follows_the_knob_and_the_face_keeps_its_stop() {
    let mut app = crate::tests::app();
    let ring = app.session.controller.add_module(&RING).unwrap();
    app.commit();
    let mut ui = Ui::with_app(app);
    ui.centre_on(ring.0);
    let face = tile_id(ring.0).with("face");
    ui.a11y_action(&face, accesskit::Action::Focus);
    let _ = ui.redraw();
    let tree = ui.a11y_tree();
    assert_eq!(tree.focused().ui_id(), Some(&face));
    let words = tree.node_by_id(&face).description().expect("its line").to_string();
    assert!(words.contains("Frequency 100 Hz, mix Ring."), "{words}");
    assert!(!tree.has_part_under(&face.clone().with("frequency")), "no slider");
    let end = |ui: &Ui| {
        let value = ui.app().session.values.get(ring.0, 0).unwrap();
        picture(value.face.as_ref().unwrap()).end
    };
    assert_eq!(end(&ui), 880.0);
    let knob = {
        let snapshot = ui.app().ui_snapshot();
        let tile = snapshot.tiles.iter().find(|t| t.id == ring.0).unwrap();
        let spot = tile.widgets[1].bounds.unwrap();
        Point::new(spot.x + spot.width / 2.0, spot.y + spot.height / 2.0)
    };
    let knob = crate::faces::tests::on_screen(&mut ui, knob);
    ui.move_to(knob);
    ui.press();
    for step in 1..=8 {
        ui.move_to(Point::new(knob.x, knob.y - 10.0 * step as f32));
    }
    let node = ui.app().session.controller.graph().node(ring).unwrap();
    let frequency = node.params[param!(RING, "frequency").index()];
    assert!(frequency > 440.0, "past the tone: {frequency}");
    assert_eq!(end(&ui), 440.0 + frequency, "the axis moves during the drag");
    ui.release();
}
