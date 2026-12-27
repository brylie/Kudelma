use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_ui_core::{Rect, Size};

/// A decay face's layout `width` by `height` world units.
fn layout(width: f32, height: f32) -> FaceLayout {
    let face = FaceView {
        bars_below: 0,
        archetype: Archetype::Decay,
        width: 20,
        height: 7,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(20.0, 60.0), Size::new(width, height)), &face)
}

/// A picture that runs from `ends`, with a mesh of four points.
fn picture(ends: [f32; 2], times: [&str; 2]) -> DecayPicture {
    DecayPicture {
        mesh: FaceMesh::new(2, &[[1.0, 0.0]; 4]).map(Arc::new),
        outline: vec![[0.1, 0.8], [0.5, 0.5], [0.8, 0.2]],
        live: Vec::new(),
        ends,
        times: times.map(str::to_string),
    }
}

/// The lines over `picture` in `style`.
fn lines(picture: &DecayPicture, style: &Style) -> Vec<Segment> {
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    build(
        &layout(400.0, 140.0),
        picture,
        style,
        &mut Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        },
    );
    assert!(shapes.is_empty() && over.is_empty());
    lines
}

/// The two numbers stand clear of each other and inside the well, however
/// short or long the sound is.
#[test]
fn the_two_numbers_never_touch_or_leave_the_well() {
    let layout = layout(400.0, 140.0);
    let well = layout.image_place();
    let width = |text: &str| crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
    for (ends, times) in [
        ([0.04, 0.05], ["0.00 ms", "100 ms"]),
        ([0.14, 0.15], ["250 ms", "100 ms"]),
        ([0.07, 0.5], ["20.0 ms", "2.8 s"]),
        ([0.14, 0.97], ["250 ms", "1 min"]),
    ] {
        let picture = picture(ends, times);
        let placed = labels(&layout, &picture);
        let [(first, left, _), (last, middle, _)] = placed[..] else {
            panic!("two numbers, and nothing else")
        };
        let half = width(last) / 2.0;
        assert!(left.x >= well.x, "{times:?}");
        assert!(left.x + width(first) < middle.x - half, "{times:?} touch");
        assert!(middle.x + half <= well.x + well.width, "{times:?}");
        assert!(left.y < well.y + well.height);
    }
}

/// The glow needs no edge as it is; more contrast draws it one.
#[test]
fn more_contrast_draws_the_edge() {
    let picture = picture([0.1, 0.8], ["20 ms", "2.8 s"]);
    assert!(lines(&picture, &DARK).is_empty());
    let edge = lines(&picture, kudelma_style::more_contrast());
    assert_eq!(edge.len(), 2, "one line through the three points");
}

/// The values that play are the dashed line in the modulation's own colour.
#[test]
fn the_values_that_play_are_dashed() {
    let mut picture = picture([0.1, 0.8], ["20 ms", "2.8 s"]);
    picture.live = vec![[0.1, 0.5], [0.9, 0.5]];
    let dashes = lines(&picture, &DARK);
    assert!(dashes.len() > 10, "{}", dashes.len());
    let pink = packed(DARK.roles.assignment);
    assert!(dashes.iter().all(|dash| dash.colour() == pink));
}

/// A light shows only while there is one, so a face at rest asks for no
/// frame, and reduced motion lights the whole glow, less strongly.
#[test]
fn a_light_shows_only_while_sound_runs() {
    let layout = layout(400.0, 140.0);
    let of = |live: DecayLive| light(&layout, (1, 0), &live, &DARK);
    assert!(!DecayLive::default().shows());
    assert_eq!(of(DecayLive::default()), None);
    let moving = of(DecayLive {
        at: Some(0.4),
        glow: false,
    })
    .unwrap();
    assert_eq!((moving.at, moving.strength), (Some(0.4), DARK.faces.decay.light));
    let still = of(DecayLive { at: None, glow: true }).unwrap();
    assert_eq!((still.at, still.strength), (None, DARK.faces.decay.light_still));
}

/// The glow fills the well, and a face too small for its picture has none, nor
/// a light.
#[test]
fn a_face_too_small_has_no_glow() {
    let value = FaceValue {
        picture: FacePicture::Decay(picture([0.1, 0.8], ["20 ms", "2.8 s"])),
        ..FaceValue::default()
    };
    let large = layout(400.0, 140.0);
    let drawn = mesh(&large, (1, 0), Some(&value), &DARK).expect("a glow");
    let well = large.image_place();
    assert_eq!(drawn.instance.place, [well.x, well.y, well.width, well.height]);
    let small = layout(100.0, 40.0);
    assert!(!small.fits);
    assert!(mesh(&small, (1, 0), Some(&value), &DARK).is_none());
    let running = DecayLive {
        at: Some(0.5),
        glow: false,
    };
    assert_eq!(light(&small, (1, 0), &running, &DARK), None);
}
