//! Tests for the drawing of a phrase picture.

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_ui::paint::packed;

/// A Note Cycle's face, 18 by 6 units.
fn layout() -> FaceLayout {
    let grid = DARK.canvas.tile.grid;
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Phrase { turns: false },
        width: 18,
        height: 6,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(18.0 * grid, 6.0 * grid)),
        &view,
    )
}

/// `bars` bars with three notes, one octave apart from lowest to highest.
fn picture(bars: u32) -> PhrasePicture {
    let note = |index, from, to, next, y| PhraseNote {
        index,
        from,
        to,
        next,
        y,
    };
    PhrasePicture {
        notes: vec![
            note(0, 0.0, 0.25, Some(0.25), 0.0),
            note(2, 0.25, 0.5, None, 0.0),
            note(3, 0.5, 1.0, None, 1.0),
        ],
        bars,
        beats: bars as f32 * 4.0,
        names: ["C5".into(), "C4".into()],
        semitones: 12.0,
        empty: String::new(),
    }
}

/// The shapes of `colour`, as their left, top, width, and height.
fn coloured(shapes: &[Shape], colour: Color) -> Vec<[f32; 4]> {
    let of = shapes.iter().filter(|shape| shape.fill() == packed(colour));
    of.map(|shape| shape.rect()).collect()
}

/// The still picture of `picture`.
fn still(picture: &PhrasePicture) -> Vec<Shape> {
    let mut shapes = Vec::new();
    build(&layout(), picture, &DARK, &mut shapes);
    shapes
}

/// Every note is a bar inside the well and right of the names, a gap keeps two
/// notes of one pitch apart, and the higher note stands higher.
#[test]
fn the_notes_stand_inside_the_well() {
    let area = layout().area;
    let bars = coloured(&still(&picture(2)), DARK.roles.pitch);
    assert_eq!(bars.len(), 3);
    for [x, y, width, height] in &bars {
        assert!(*x >= DARK.faces.phrase.names && x + width <= area.width - WELL_PADDING);
        assert!(*y >= WELL_PADDING - 0.01 && y + height <= area.height - WELL_PADDING + 0.01);
    }
    assert!(bars[0][0] + bars[0][2] < bars[1][0], "two notes of one pitch touch");
    assert!(bars[2][1] < bars[0][1], "the higher note is lower");
}

/// In a phrase of 64 bars, two notes of one pitch two beats apart stand closer
/// than the least width of a bar. A gap still keeps them apart, still and lit.
#[test]
fn notes_closer_than_the_least_width_stay_apart() {
    let mut picture = picture(64);
    let at = |beat: f32| beat / picture.beats;
    let (first, second, end) = (at(1.0), at(3.0), at(4.0));
    (picture.notes[0].from, picture.notes[0].to) = (first, second);
    picture.notes[0].next = Some(second);
    (picture.notes[1].from, picture.notes[1].to) = (second, end);
    let layout = layout();
    let way = layout.at(second, 0.0).x - layout.at(first, 0.0).x;
    assert!(way < DARK.faces.notes.thin, "the two stand {way} px apart");
    for sounds in [false, true] {
        let [first, second] = [0, 1].map(|index| bar(&layout, &picture, &picture.notes[index], sounds, &DARK).rect());
        let gap = second[0] - (first[0] + first[2]);
        assert!(
            gap >= 1.0 && first[2] >= 1.0,
            "sounds {sounds}: {gap} px between, {} px wide",
            first[2]
        );
    }
}

/// A line stands at each bar inside the phrase, and at every second, fourth, or
/// later one where they would crowd. One bar has none.
#[test]
fn the_bar_lines_never_crowd() {
    let lines = |bars| coloured(&still(&picture(bars)), DARK.faces.grid);
    assert!(lines(1).is_empty());
    assert_eq!(lines(2).len(), 1);
    assert_eq!(lines(4).len(), 3);
    for bars in 2..=64 {
        for pair in lines(bars).windows(2) {
            assert!(
                pair[1][0] - pair[0][0] >= DARK.faces.phrase.bar_apart - 0.01,
                "{bars} bars"
            );
        }
    }
}

/// A note that sounds is lit where it stands and reaches a little over and under
/// the others, and the line at the place is over it.
#[test]
fn a_note_that_sounds_is_lit_and_the_line_is_on_top() {
    let (layout, picture) = (layout(), picture(2));
    let live = PhraseLive {
        place: 0.75,
        sounding: vec![2],
    };
    let shapes = marks(&layout, &picture, &live, &DARK);
    let lit = coloured(&shapes, DARK.roles.light_on);
    let [x, y, width, height] = coloured(&still(&picture), DARK.roles.pitch)[2];
    let more = DARK.faces.phrase.lit;
    assert_eq!(lit, [[x, y - more, width, height + 2.0 * more]]);
    assert_eq!(shapes.last().unwrap().fill(), packed(DARK.faces.now));
    let line = coloured(&shapes, DARK.faces.now)[0];
    assert!((line[0] + line[2] * 0.5 - layout.at(0.75, 0.0).x).abs() < 0.01);
}

/// The names stand level with their notes. One pitch has one name, in the
/// middle, and a phrase with no notes has none.
#[test]
fn the_names_stand_beside_their_notes() {
    let layout = layout();
    let both = picture(2);
    let places = labels(&layout, &both);
    assert_eq!(places.iter().map(|(name, _)| *name).collect::<Vec<_>>(), ["C5", "C4"]);
    assert_eq!(places[0].1.y, layout.at(0.0, 1.0).y);
    assert_eq!(places[1].1.y, layout.at(0.0, 0.0).y);
    let one = PhrasePicture {
        names: ["C4".into(), String::new()],
        ..picture(2)
    };
    assert_eq!(labels(&layout, &one)[0].1.y, layout.at(0.0, 0.5).y);
    assert!(labels(&layout, &PhrasePicture::default()).is_empty());
}

/// A phrase with no note that can sound says why in the middle of the well, and
/// no line runs through the words: there is no bar line, and the "now" line is
/// broken there. One with notes says nothing there.
#[test]
fn an_empty_phrase_says_why() {
    let layout = layout();
    assert_eq!(empty(&layout, &picture(2)), None);
    let none = PhrasePicture {
        empty: "All notes are past the end".into(),
        bars: 2,
        ..PhrasePicture::default()
    };
    assert!(still(&none).is_empty());
    let (words, at) = empty(&layout, &none).unwrap();
    assert_eq!(words, "All notes are past the end");
    assert_eq!((at.x, at.y), (layout.area.width * 0.5, layout.area.height * 0.5));
    let live = PhraseLive {
        place: 0.5,
        ..PhraseLive::default()
    };
    let pieces = coloured(&marks(&layout, &none, &live, &DARK), DARK.faces.now);
    let [over, under] = pieces[..] else {
        panic!("one piece over the words and one under them: {pieces:?}");
    };
    let half = DARK.canvas.text.label * 0.5;
    assert!(over[3] > half && over[1] + over[3] < at.y - half, "{over:?}");
    assert!(under[3] > half && under[1] > at.y + half, "{under:?}");
}
