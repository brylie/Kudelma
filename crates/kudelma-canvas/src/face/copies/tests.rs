//! The copies strip's axis, cloud, bands, and ripples.

use super::*;
use crate::face::Archetype;

/// A strip as wide and as high as the Oscillator's, the well's inset with it.
fn layout() -> FaceLayout {
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(220.0, 40.0));
    let mut layout = FaceLayout::curve(area, 0);
    layout.plot = plot(area);
    layout.archetype = Archetype::Copies;
    let least = Archetype::Copies.min_size();
    layout.fits = area.width >= least[0] && area.height >= least[1];
    layout
}

/// The axis is the same to both sides, ends at 120 cents, and gives a small
/// detune room.
#[test]
fn the_axis_is_bent_and_even_sided() {
    assert_eq!(place(0.0), 0.5);
    assert_eq!(place(120.0), 1.0);
    assert_eq!(place(-120.0), 0.0);
    assert_eq!(place(500.0), 1.0, "past the end stays at the end");
    for cents in [1.0, 14.0, 80.0] {
        assert!((place(cents) + place(-cents) - 1.0).abs() < 1e-6, "{cents}");
    }
    // 14 cents stands a third of the way out: 33 px of 98.
    assert!((0.3..0.36).contains(&(2.0 * place(14.0) - 1.0)));
}

/// A picture with a cloud over the left half of the axis, on 11 columns.
fn cloud() -> CopiesPicture {
    let light: Vec<f32> = (0..11).map(|column| f32::from(u8::from(column < 6))).collect();
    let row = |bright: f32| {
        let light = &light;
        (0..11).map(move |column| [bright * light[column], column as f32 / 10.0])
    };
    let points: Vec<[f32; 2]> = row(0.0).chain(row(1.0)).chain(row(0.0)).collect();
    CopiesPicture::new(11, &points, light.clone(), vec![[-120.0, 0.0]])
}

/// Copies at these places and levels, with `ripples` of their ripples.
fn playing(copies: &[(f32, f32)], ripples: f32) -> CopiesLive {
    let mut live = CopiesLive {
        ripples,
        ..CopiesLive::default()
    };
    for (mark, &(cents, level)) in live.marks.iter_mut().zip(copies) {
        *mark = CopyMark { cents, level };
    }
    live
}

/// With increased contrast a copy is a crisp mark as high as its level, never
/// too low to see; a copy that is not heard has none, and there is no ripple.
#[test]
fn with_more_contrast_a_mark_is_as_high_as_its_level() {
    let style = kudelma_style::more_contrast();
    let live = playing(&[(0.0, 1.0), (0.0, 0.5), (0.0, 0.01), (0.0, 0.0)], 1.0);
    let look = &style.faces.copies;
    let heights: Vec<f32> = marks(&layout(), &cloud(), &live, style)
        .iter()
        .map(|shape| shape.rect()[3])
        .collect();
    assert_eq!(heights, [look.mark, look.mark * 0.5, look.least]);
}

/// A copy is one bar in another, all at its place, and one part way in is lower
/// by its level, down to a quarter.
#[test]
fn a_copy_is_a_band_of_nested_bars() {
    let look = &DARK.faces.copies;
    for (level, tall) in [(1.0, 1.0), (0.4, 0.55), (0.001, 0.25)] {
        let bars = marks(&layout(), &cloud(), &playing(&[(14.0, level)], 0.0), &DARK);
        assert_eq!(bars.len(), 6);
        let middle = layout().at(place(14.0), 0.5);
        for (bar, (width, height)) in bars.iter().zip(look.band_width.iter().zip(&look.band_height)) {
            let [x, y, w, h] = bar.rect();
            assert!((x + w * 0.5 - middle.x).abs() < 1e-3 && (y + h * 0.5 - middle.y).abs() < 1e-3);
            assert!(
                (w - width).abs() < 1e-3 && (h - height * tall).abs() < 0.05,
                "{level}: {w} by {h}"
            );
        }
    }
}

/// A copy half way in gives half the light: its band's, and its ripples'.
#[test]
fn a_copy_part_way_in_is_fainter() {
    let light = |level: f32| {
        let bars = marks(&layout(), &cloud(), &playing(&[(-20.0, level)], 1.0), &DARK);
        assert_eq!(bars.len(), 14, "eight of ripples, six of the band");
        let light = |bars: &[Shape]| bars.iter().map(|bar| bar.fill()[3]).sum::<f32>();
        [light(&bars[..8]), light(&bars[8..])]
    };
    let ([ripples, band], [half_ripples, half_band]) = (light(1.0), light(0.5));
    assert!((half_band / band - 0.5).abs() < 1e-3, "{half_band} of {band}");
    assert!(
        (half_ripples / ripples - 0.5).abs() < 1e-3,
        "{half_ripples} of {ripples}"
    );
}

/// Ripples stand on the cloud alone: a copy on it has all four, one at its end
/// those on the cloud's side, and one off it none. The frame budget counts at
/// least what is drawn.
#[test]
fn ripples_stand_on_the_cloud_only() {
    let bars = |cents: f32| {
        let live = playing(&[(cents, 1.0)], 1.0);
        let drawn = marks(&layout(), &cloud(), &live, &DARK).len();
        assert!(drawn <= live.units() as usize);
        drawn - 6
    };
    assert_eq!(bars(-20.0), 8, "on the cloud");
    // The cloud ends six tenths along, which is at 6.7 cents.
    assert_eq!(bars(7.0), 4, "past its end");
    assert_eq!(bars(100.0), 0, "off it");
}

/// The cloud is as wide as the axis, stands on it, and never takes more of a
/// hue than has the light all hues may have. With nothing to draw there is no
/// mesh.
#[test]
fn the_cloud_lies_on_the_axis() {
    let value = |picture| FaceValue {
        picture: FacePicture::Copies(picture),
        ..FaceValue::default()
    };
    let drawn = mesh(&layout(), (1, 2), Some(&value(cloud())), &DARK).expect("a cloud");
    let [x, y, w, h] = drawn.instance.place;
    let ends = [layout().at(0.0, 0.5), layout().at(1.0, 0.5)];
    assert_eq!((x, x + w), (ends[0].x, ends[1].x));
    assert_eq!((y + h * 0.5, h), (ends[0].y, DARK.faces.copies.cloud));
    for column in 0..11 {
        let [bright, hue] = drawn.mesh.points()[11 + column].map(|share| f32::from(share) / f32::from(u16::MAX));
        assert!(bright <= DARK.copies_cloud_most(hue) + 1e-3, "column {column}");
    }
    assert!(mesh(&layout(), (1, 2), Some(&value(CopiesPicture::default())), &DARK).is_none());
}

/// The cloud has an outline with increased contrast, one round each stretch,
/// and at no other time.
#[test]
fn the_cloud_has_an_outline_with_more_contrast_only() {
    let over = |style: &Style| {
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let mut out = Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        };
        build(&layout(), &cloud(), style, &mut out);
        over
    };
    assert_eq!(over(&DARK).len(), 1, "the line at the pitch");
    let outlined = over(kudelma_style::more_contrast());
    assert_eq!(outlined.len(), 2);
    let [x, _, w, _] = outlined[1].rect();
    assert_eq!((x, x + w), (layout().at(0.0, 0.5).x, layout().at(0.5, 0.5).x));
}

/// The numbers stand under the line at the pitch, inside the strip, apart.
#[test]
fn the_numbers_stand_under_the_axis() {
    let layout = layout();
    let (numbers, left) = numbers(&layout);
    assert_eq!(numbers.clone().map(|(words, _)| words), ["0", "10", "100"]);
    let foot = layout.plot.y + layout.plot.height;
    let well = layout.well();
    for (words, at) in &numbers {
        assert!(at.y > foot && at.y < 40.0);
        let half = crate::text_width(words, DARK.canvas.text.label) * 0.5;
        assert!(at.x + half < well.x + well.width, "{words} leaves the well");
    }
    assert!(numbers[0].1.x + 12.0 < numbers[1].1.x);
    assert!(left.x < numbers[0].1.x);
}
