//! Tests for the split face on the canvas: its stems and the words that
//! have room.

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_ui::paint::packed;

/// The Ring Modulator's face, 13 by 7 units.
fn view() -> FaceView {
    FaceView {
        bars_below: 0,
        archetype: Archetype::Split,
        width: 13,
        height: 7,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    }
}

/// Where its parts lie.
fn layout() -> FaceLayout {
    let grid = DARK.canvas.tile.grid;
    FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(13.0 * grid, 7.0 * grid)),
        &view(),
    )
}

/// A tone in the middle with sides `spacing` of the axis away.
fn picture(spacing: f32, kept: f32, level: f32) -> SplitPicture {
    SplitPicture {
        end: 880.0,
        tone: 0.5,
        kept,
        sides: [0.5 - spacing, 0.5 + spacing],
        level,
        folded: false,
        unknown: false,
        names: ["In 440 Hz", "Difference", "Sum"].map(String::from),
        under: "Under".to_string(),
        live: Vec::new(),
    }
}

/// What the face draws, as each shape's rectangle and
/// colour.
fn drawn(picture: &SplitPicture) -> Vec<([f32; 4], [f32; 4])> {
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    build(&layout(), picture, true, &DARK, &mut out);
    shapes.iter().map(|shape| (shape.rect(), shape.fill())).collect()
}

/// The tone goes in at full height, faint, and what is left of it is bright
/// over it; each side stem has its own height.
#[test]
fn the_stems_stand_at_their_levels() {
    let layout = layout();
    let stems = drawn(&picture(0.2, 0.5, 0.25));
    assert_eq!(stems.len(), 5, "the axis, the tone twice, and two sides");
    let (bright, faint) = (
        packed(DARK.signal(SignalRole::Audio)),
        packed(DARK.trace_faint(SignalRole::Audio)),
    );
    for (stem, colour, share) in [(1, faint, 1.0), (2, bright, 0.5), (3, bright, 0.25), (4, bright, 0.25)] {
        let ([.., height], fill) = stems[stem];
        assert!((height - layout.plot.height * share).abs() < 1e-3, "stem {stem}");
        assert_eq!(fill, colour, "stem {stem}");
    }
}

/// Ring keeps none of the tone, and Dry has no side stems.
#[test]
fn a_silent_part_has_no_stem() {
    assert_eq!(drawn(&picture(0.2, 0.0, 0.5)).len(), 4);
    assert_eq!(drawn(&picture(0.2, 1.0, 0.0)).len(), 3);
}

/// A modulated sum past the axis's end has an arrow at the end, pointing
/// out, and one inside the axis has none.
#[test]
fn a_modulated_sum_past_the_end_has_an_arrow() {
    let at = |hz: f32| {
        drawn(&SplitPicture {
            live: vec![[hz, 0.0], [hz, 0.4]],
            ..picture(0.3, 0.0, 0.5)
        })
    };
    assert_eq!(at(600.0).len(), drawn(&picture(0.3, 0.0, 0.5)).len());
    let past = at(1_600.0);
    assert!(past.len() > at(600.0).len(), "the arrow");
    assert_eq!(past.last().unwrap().1, packed(DARK.roles.assignment));
}

/// The difference and the sum look the same: stems of one size and colour,
/// and a name each, at the same height and the same distance from its stem.
#[test]
fn the_difference_and_the_sum_look_equal() {
    let layout = layout();
    let picture = picture(0.12, 0.0, 0.5);
    let stems_drawn = drawn(&picture);
    let [difference, sum] = [stems_drawn[2], stems_drawn[3]];
    assert_eq!(difference.0[1..], sum.0[1..]);
    assert_eq!(difference.1, sum.1);
    let [_, left, right] = stems(&layout, &picture);
    let names = labels(&layout, &picture);
    let name = |wanted: &str| names.iter().find(|(text, ..)| *text == wanted).expect("its name").1;
    let (a, b) = (name("Difference"), name("Sum"));
    assert_eq!(a.y, b.y);
    assert!(((left - a.x) - (b.x - right)).abs() < 1e-3, "{a:?} {b:?}");
}

/// The modulated sum is dashed in the assignment colour, at its place in Hz,
/// and in the set one's place while a cable's frequency is not known.
#[test]
fn the_modulated_sum_is_dashed() {
    let layout = layout();
    let live = |unknown: bool| {
        let picture = SplitPicture {
            unknown,
            live: vec![[600.0, 0.0], [600.0, 0.4]],
            ..picture(0.3, 0.0, 0.5)
        };
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let mut out = Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        };
        build(&layout, &picture, true, &DARK, &mut out);
        lines
    };
    assert!(!live(false).is_empty());
    assert_ne!(live(false), live(true), "each at its own place");
}

/// A folded difference is faint, and with no known spacing both sides are
/// dashed: more pieces, each no taller than a dash.
#[test]
fn a_fold_is_faint_and_an_unknown_spacing_is_dashed() {
    let folded = SplitPicture {
        folded: true,
        ..picture(0.2, 0.0, 0.5)
    };
    assert_eq!(drawn(&folded)[2].1, packed(DARK.trace_faint(SignalRole::Audio)));
    let unknown = SplitPicture {
        unknown: true,
        ..picture(0.2, 0.0, 0.5)
    };
    let pieces = &drawn(&unknown)[2..];
    assert!(pieces.len() > 4, "{}", pieces.len());
    assert!(pieces.iter().all(|([.., height], _)| *height <= LINE.dash[0] + 1e-3));
}

/// The words never cross a stem or each other, stay inside the face, and
/// say nothing of parts that make no sound.
#[test]
fn the_names_keep_clear_of_every_stem() {
    let layout = layout();
    let size = crate::tile_text::LABEL_SIZE;
    for tone in [0.02, 0.2, 0.5] {
        for step in 0..=20 {
            let spacing = 0.5 * step as f32 / 20.0;
            let mut picture = picture(spacing, 0.5, 0.25);
            picture.tone = tone;
            let xs = stems(&layout, &picture);
            for (text, at, side) in labels(&layout, &picture).into_iter().skip(2) {
                let width = crate::scene::text_width(text, size);
                let from = match side {
                    Side::Start => at.x,
                    Side::Centre => at.x - width * 0.5,
                    Side::End => at.x - width,
                };
                assert!(from >= layout.area.x && from + width <= layout.area.x + layout.area.width);
                // A name over the side stems' tops can cross the tone's alone.
                let over = side == Side::Centre;
                assert!(!over || at.y + size * 0.5 <= layout.at(0.0, picture.level).y);
                assert!(
                    xs[..if over { 1 } else { 3 }]
                        .iter()
                        .all(|x| *x <= from || *x >= from + width),
                    "{text} at {tone} and {spacing}"
                );
            }
        }
    }
    let names = |picture: &SplitPicture| labels(&layout, picture).len();
    for (tone, sides) in [(0.5, [0.216, 0.784]), (0.386, [0.228, 1.0]), (0.021, [0.957, 1.0])] {
        let picture = SplitPicture {
            tone,
            sides,
            ..picture(0.0, 0.0, 0.5)
        };
        assert_eq!(names(&picture), 4, "both side names with the tone at {tone}");
    }
    assert_eq!(names(&picture(0.12, 0.0, 0.5)), 4, "every name at the default");
    assert_eq!(names(&picture(0.12, 1.0, 0.0)), 2, "Dry names the tone alone");
}

/// A face with no handle shows each value it reads out, with the face's own
/// widest text for its box, and leaves out one with no label.
#[test]
fn a_face_with_no_handle_shows_its_readouts() {
    use crate::face::{FaceValue, readouts, widest_readout};
    let pair = |label: &str, words: &str| (label.to_string(), words.to_string());
    let mut value = FaceValue {
        readouts: vec![pair("Frequency", "100 Hz"), pair("Mix", "Ring")],
        widest: vec!["20.0 kHz".to_string(), "10% ring".to_string()],
        ..FaceValue::default()
    };
    assert_eq!(readouts(&view(), &value, None, 1), [[0, 1]]);
    assert_eq!(widest_readout(&view(), &value, 1), Some("10% ring"));
    value.readouts[0] = pair("", "");
    assert_eq!(readouts(&view(), &value, None, 1), [[1]]);
}

/// A face that keeps some handles and shows other values with none has both:
/// the handles' readouts come first, and the others always show, also where
/// three handles show only the picked one's.
#[test]
fn a_value_with_no_handle_shows_beside_the_handles() {
    use crate::face::{AxisView, FaceValue, HandlePlace, HandleView, readouts, widest_readout};
    let handle = HandleView {
        upright: false,
        axes: vec![AxisView {
            label: "Low".to_string(),
            param: "low".to_string(),
            twin: 0,
            second: false,
            widest: "widest low".to_string(),
        }],
    };
    let place = HandlePlace {
        shown: true,
        ..HandlePlace::default()
    };
    let with = |count: usize| {
        let face = FaceView {
            handles: vec![handle.clone(); count],
            ..view()
        };
        let value = FaceValue {
            handles: vec![place; count],
            readouts: vec![("Low".to_string(), "1".to_string()); count + 1],
            widest: vec!["widest mix".to_string()],
            ..FaceValue::default()
        };
        (face, value)
    };
    let (face, value) = with(1);
    assert_eq!(readouts(&face, &value, None, 1), [[0, 1]]);
    assert_eq!(widest_readout(&face, &value, 0), Some("widest low"));
    assert_eq!(widest_readout(&face, &value, 1), Some("widest mix"));
    let (face, value) = with(3);
    assert_eq!(readouts(&face, &value, None, 1), [[3]]);
    assert_eq!(readouts(&face, &value, Some(1), 1), [[1, 3]]);
}
