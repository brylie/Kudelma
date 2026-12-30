//! The slide rows' places, marks, and words.

use super::*;
use crate::face::{Archetype, FaceView};

/// A face as large as Glide's.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Slides,
        width: 12,
        height: 5,
        bars_below: 0,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::ORIGIN, Size::new(240.0, 100.0)), &view)
}

/// What the rows show with these distances.
fn live(gaps: &[f32]) -> SlidesLive {
    let mut live = SlidesLive::default();
    live.gaps[..gaps.len()].copy_from_slice(gaps);
    live
}

/// The axis is the same to both sides, ends at an octave, and gives a
/// semitone room.
#[test]
fn the_axis_is_bent_and_even_sided() {
    assert_eq!(place(0.0), 0.0);
    assert!((place(12.0) - 1.0).abs() < 1e-6);
    assert_eq!(place(-40.0), -1.0, "a longer way stands at the end");
    assert!((place(1.0) - 0.179).abs() < 1e-3, "{}", place(1.0));
    assert_eq!(place(5.0), -place(-5.0));
}

/// A voice under its note stands left of the line with a bar to it, one over
/// it right, and one that has arrived on it with no bar.
#[test]
fn a_dot_is_where_its_voice_is() {
    let marks = marks(&layout(), &SlidesPicture::Rows(3), &live(&[-5.0, 0.0, 2.0]), &DARK);
    assert_eq!(marks.len(), 5, "three dots and two bars");
    let (left, width) = track(&layout());
    let middle = left + width * 0.5;
    let centre = |shape: &Shape| shape.rect()[0] + shape.rect()[2] * 0.5;
    assert!(centre(&marks[1]) < middle - 40.0);
    assert!((centre(&marks[2]) - middle).abs() < 1e-3);
    assert!(centre(&marks[4]) > middle + 20.0);
}

/// From one voice to 16, every row and dot stays in the plot, and no two dots
/// touch.
#[test]
fn every_number_of_rows_fits() {
    let layout = layout();
    assert!(layout.fits);
    for count in 1..=MAX_SLIDE_ROWS {
        let gaps = [12.0; MAX_SLIDE_ROWS];
        let marks = marks(&layout, &SlidesPicture::Rows(count), &live(&gaps), &DARK);
        let dots: Vec<[f32; 4]> = marks.iter().skip(1).step_by(2).map(Shape::rect).collect();
        assert_eq!(dots.len(), count);
        for pair in dots.windows(2) {
            assert!(pair[1][1] >= pair[0][1] + pair[0][3] - 1e-3, "{count} voices");
        }
        for [x, y, w, h] in dots {
            assert!(y >= layout.plot.y - 1e-3 && y + h <= layout.plot.y + layout.plot.height + 1e-3);
            assert!(x + w <= layout.plot.x + layout.plot.width + 1e-3);
        }
    }
}

/// Up to five rows have numbers, and the time stands under the line.
#[test]
fn five_rows_have_numbers() {
    let texts = |count: usize| -> Vec<String> {
        let mut now = live(&[]);
        now.words = "5.0 s to go".to_string();
        let words = labels(&layout(), &SlidesPicture::Rows(count), Some(&now));
        words.into_iter().map(|word| word.text).collect()
    };
    assert_eq!(texts(5)[..5], ["1", "2", "3", "4", "5"]);
    assert_eq!(texts(6), ["low", "high", "5.0 s to go"]);
}

/// The example has a line for each slide, no live dots, and says the time.
#[test]
fn the_example_says_the_time() {
    let picture = SlidesPicture::Example {
        slides: [[1.0, 1.0], [0.5, 1.0], [0.25, 1.0]],
        word: "new note",
        time: "300 ms".to_string(),
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    build(&layout(), &picture, &DARK, &mut out);
    assert_eq!((lines.len(), over.len()), (3, 3));
    assert!(marks(&layout(), &picture, &live(&[3.0]), &DARK).is_empty());
    let words = labels(&layout(), &picture, None);
    assert_eq!(
        words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(),
        ["new note", "300 ms"]
    );
}
