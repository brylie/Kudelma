//! Tests for the stereo field face in the app: its words and what it shows
//! now.

use super::*;
use kudelma_core::ModuleDescriptor;
use kudelma_modules::mix::{PAN, WIDTH};

/// A module of type `d` with its one knob at `value`, and what its face
/// shows for the display values `reads`, in the face's order.
fn at(d: &'static ModuleDescriptor, value: f32, reads: &[f32]) -> (FaceValue, FieldLive, String) {
    let (controller, id) = crate::faces::tests::one(d);
    let mut node = controller.graph().node(id).unwrap().clone();
    node.params[0] = value;
    let (widget, face) = d.face().unwrap();
    let FaceDraw::Field(draw) = face.draws else {
        panic!("a stereo field face");
    };
    let mut readings = FaceReadings::default();
    for (index, &read) in reads.iter().enumerate() {
        readings.reads.insert((id.0, widget, index), read);
    }
    let live = live((id, &node), widget, face, draw, &readings);
    let words = live_words(&node, draw, &live);
    (super::value(d, face, &node), live, words)
}

/// Pan's white mark always stands where the
/// sound sits, from the first frame, and the word "now" shows only while that
/// differs from the set place.
#[test]
fn the_mark_stands_where_the_sound_sits() {
    let (value, live, words) = at(&PAN, 0.2, &[0.5, 1.0, 0.1]);
    assert_eq!(value.line, "Pan stereo field. Pan R 20%.");
    assert!(value.handles.is_empty());
    assert!((live.now.unwrap() - 0.75).abs() < 1e-6);
    assert_eq!(words, "Now R 50%. Left 0 dB, right \u{2212}20 dB.");
    let (_, live, words) = at(&PAN, 0.2, &[0.2, 1.0, 0.0]);
    assert!((live.now.unwrap() - 0.6).abs() < 1e-6, "the set place");
    assert!(
        (at(&PAN, 0.2, &[]).1.now.unwrap() - 0.6).abs() < 1e-6,
        "before a reading"
    );
    assert_eq!(words, "Left 0 dB, right silent.");
}

/// With nothing coming in, both faces say so, and Width does not call silence
/// mono.
#[test]
fn silence_is_not_mono() {
    assert_eq!(at(&PAN, 0.0, &[0.0, 0.0, 0.0]).2, "No input.");
    let (_, live, words) = at(&WIDTH, 1.0, &[0.0, 0.0]);
    assert!(!live.mono);
    assert_eq!(words, "No input.");
}

/// A sound with no side part is mono, and one with a side part gives its
/// level.
#[test]
fn a_sound_with_no_side_part_is_mono() {
    let (value, live, words) = at(&WIDTH, 1.2, &[0.5, 0.0]);
    assert_eq!(value.line, "Width stereo field. Width 120%.");
    let FacePicture::Field(FieldPicture::Wide { reach, .. }) = value.picture else {
        panic!("a band");
    };
    assert!((reach - 0.6).abs() < 1e-6);
    assert!(live.mono);
    assert_eq!(words, "Mono.");
    let (_, live, words) = at(&WIDTH, 1.2, &[0.5, 0.1]);
    assert!(!live.mono);
    assert_eq!(words, "Side part \u{2212}20 dB.");
}

/// A modulated Width dashes the band in use, and a modulated Pan does not:
/// its white mark says it.
#[test]
fn a_modulated_width_dashes_the_band_in_use() {
    let points = |d: &'static ModuleDescriptor, set, live| {
        let face = d.face().unwrap().1;
        let FaceDraw::Field(draw) = face.draws else {
            panic!("a stereo field face");
        };
        live_points(d, draw, &[set], &[live])
    };
    assert_eq!(points(&WIDTH, 1.0, 1.5), [[0.0, 0.75], [1.0, 0.75]]);
    assert!(points(&WIDTH, 1.0, 1.0).is_empty());
    assert!(points(&PAN, 0.0, 0.5).is_empty());
}
