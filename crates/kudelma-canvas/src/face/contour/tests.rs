use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_style::DARK;

/// A contour face's layout in a 400 by 120 px area.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Contour { band: 0, named: false },
        width: 20,
        height: 6,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(400.0, 120.0)), &view)
}

/// At idle there is no dot; while a voice plays there is one, white, as
/// big as its token, centred on its place.
#[test]
fn the_dot_is_white_and_only_while_a_voice_plays() {
    let layout = layout();
    assert!(marks(&layout, &ContourLive::default(), &DARK).is_empty());
    let mut live = ContourLive::default();
    live.dots[0] = Some([0.5, 0.5]);
    let shapes = marks(&layout, &live, &DARK);
    assert_eq!(shapes.len(), 1);
    let [x, _, width, _] = shapes[0].rect();
    assert_eq!(width, DARK.faces.contour.dot);
    let centre = layout.at(0.5, 0.5);
    assert!((x + width * 0.5 - centre.x).abs() < 1e-3);
    assert_eq!(shapes[0].fill(), kudelma_ui::paint::packed(DARK.faces.now));
}

/// Each playing voice has its own dot, in voice order, and an idle voice
/// has none (module-faces.md, One voice).
#[test]
fn each_playing_voice_has_a_dot() {
    let layout = layout();
    let mut live = ContourLive {
        every_voice: true,
        ..ContourLive::default()
    };
    live.dots[0] = Some([0.1, 0.9]);
    live.dots[2] = Some([0.6, 0.5]);
    let shapes = marks(&layout, &live, &DARK);
    assert_eq!(shapes.len(), 2);
    let centre = |shape: &Shape| {
        let [x, y, w, h] = shape.rect();
        (x + w * 0.5, y + h * 0.5)
    };
    let first = layout.at(0.1, 0.9);
    let (x, y) = centre(&shapes[0]);
    assert!((x - first.x).abs() < 1e-3 && (y - first.y).abs() < 1e-3);
    let third = layout.at(0.6, 0.5);
    let (x, _) = centre(&shapes[1]);
    assert!((x - third.x).abs() < 1e-3);
}

/// The corner says "+N" past the dots when every voice is shown, and
/// "voice 1" only for a module that publishes one voice and plays more.
#[test]
fn the_corner_says_plus_n_or_voice_1() {
    let mut live = ContourLive {
        every_voice: true,
        ..ContourLive::default()
    };
    live.dots = [Some([0.5, 0.5]); CONTOUR_DOTS];
    assert_eq!(corner_words(&live, 8), None);
    live.more = 4;
    assert_eq!(corner_words(&live, 12).as_deref(), Some("+4"));
    let mut one = ContourLive::default();
    one.dots[0] = Some([0.5, 0.5]);
    assert_eq!(corner_words(&one, 4).as_deref(), Some("voice 1"));
    assert_eq!(corner_words(&one, 1), None);
    assert_eq!(corner_words(&ContourLive::default(), 4), None);
}

/// The corner words stand in the middle of the title band, clear of a
/// 6-unit control at each end of it (module-faces.md, The contour form,
/// The dots).
#[test]
fn the_corner_words_stand_between_the_band_controls() {
    let grid = kudelma_style::tile::GRID;
    let view = FaceView {
        archetype: Archetype::Contour { band: 2, named: false },
        width: 21,
        height: 9,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(21.0 * grid, 9.0 * grid));
    let layout = FaceLayout::new(area, &view);
    let at = words_place(&layout);
    assert_eq!(at.y, grid, "the middle of a 2-unit band");
    assert!(at.y < layout.plot.y, "above the plot");
    // "+16" at 14 px is far narrower than the 9 units between the controls.
    let (left, right) = (6.0 * grid, 15.0 * grid);
    assert!(at.x - 2.0 * grid > left && at.x + 2.0 * grid < right, "{at:?}");
}

/// A shape that runs past the plot's right edge is cut where it crosses
/// it, keeping its slope, with nothing past it.
#[test]
fn a_shape_past_the_edge_is_cut_at_it() {
    let cut = cut_at_edge(&[[0.0, 0.0], [0.5, 1.0], [1.5, 0.0], [2.0, 0.0]]);
    assert_eq!(cut, vec![[0.0, 0.0], [0.5, 1.0], [1.0, 0.5]]);
    let inside = [[0.0, 0.0], [1.0, 1.0]];
    assert_eq!(cut_at_edge(&inside), inside.to_vec());
}

/// The line at full level is at least `band_clear` below the controls in
/// a 2-unit title band, which are as tall as a button and inset from the
/// well's top by `space.row`
/// (module-faces.md, The contour form).
#[test]
fn a_full_level_clears_the_band_controls() {
    let grid = kudelma_style::tile::GRID;
    let view = FaceView {
        archetype: Archetype::Contour { band: 2, named: false },
        width: 21,
        height: 9,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(21.0 * grid, 9.0 * grid));
    let layout = FaceLayout::new(area, &view);
    let top = layout.at(0.0, 1.0).y - DARK.faces.handle.part * 0.5;
    let controls_bottom = DARK.chrome.space.row + DARK.canvas.controls.button_height;
    assert!(
        top - controls_bottom >= DARK.faces.band_clear - 0.01,
        "{top} under {controls_bottom}"
    );
}

/// A face with a title band shows its line as text when its plot would be
/// shorter than `faces.min.band_plot`, even above its kind's minimum size: the
/// band takes the room a plot needs (module-faces.md, The title band).
#[test]
fn a_banded_face_too_short_for_its_plot_shows_text() {
    let view = FaceView {
        archetype: Archetype::Contour { band: 2, named: false },
        width: 21,
        height: 9,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    let at = |height: f32| FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(160.0, height)), &view);
    let kind = DARK.faces.min.contour[1];
    assert!(!at(kind).fits, "its kind's minimum leaves too short a plot");
    let least = (0..400).map(|h| h as f32).find(|h| at(*h).fits).unwrap();
    assert!(least > kind && at(least).plot.height >= DARK.faces.min.band_plot);
}

/// The dots of the outline round the part between `corners`: their middles, on
/// the plot of [`layout`].
fn outlined(corners: [[f32; 2]; 2]) -> Vec<Point> {
    let picture = ContourPicture {
        repeat: Some(RepeatPicture { corners, level: None }),
        ..ContourPicture::default()
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut pictures = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    outline(&layout(), &picture, &DARK, &mut pictures);
    assert!(lines.is_empty(), "round dots and no dashes");
    for dot in &shapes {
        let [_, _, wide, high] = dot.rect();
        assert_eq!([wide, high], [DARK.faces.contour.repeat_dot; 2]);
        assert_eq!(dot.fill(), kudelma_ui::paint::packed(DARK.canvas.port_label));
    }
    let middle = |shape: &Shape| {
        let [x, y, wide, high] = shape.rect();
        Point::new(x + wide * 0.5, y + high * 0.5)
    };
    shapes.iter().map(middle).collect()
}

/// The outline stands 5 px outside the part that repeats on every side, with
/// one dot on each corner and the rest evenly about 5 px apart. A part of no
/// height has a flat one, 10 px high.
#[test]
fn the_outline_stands_outside_the_part_that_repeats() {
    let (layout, look) = (layout(), &DARK.faces.contour);
    for foot in [0.0, 0.4, 1.0] {
        let dots = outlined([[0.1, foot], [0.6, 1.0]]);
        let (low, high) = (layout.at(0.1, foot), layout.at(0.6, 1.0));
        let (left, right) = (low.x - look.repeat_gap, high.x + look.repeat_gap);
        let (top, bottom) = (high.y - look.repeat_gap, low.y + look.repeat_gap);
        for corner in [(left, top), (left, bottom), (right, top), (right, bottom)] {
            let corner = Point::new(corner.0, corner.1);
            let on = dots.iter().filter(|dot| dot.distance(corner) < 0.01).count();
            assert_eq!(on, 1, "a dot on {corner:?}, foot {foot}");
        }
        let round = dots.iter().zip(dots.iter().cycle().skip(1));
        for (a, b) in round {
            let apart = a.distance(*b);
            assert!((apart - look.repeat_step).abs() < 0.5, "{apart} px apart, foot {foot}");
        }
    }
}

/// While a drag holds the axis, the part can go on past the plot's right edge.
/// The outline stops there with no right side, and one that starts past the edge
/// is not drawn.
#[test]
fn an_outline_past_the_edge_is_open() {
    let edge = layout().at(1.0, 0.0).x;
    let dots = outlined([[0.1, 0.4], [1.5, 1.0]]);
    assert!(dots.iter().all(|dot| dot.x <= edge + 0.01));
    let at_edge = dots.iter().filter(|dot| (dot.x - edge).abs() < 0.01).count();
    assert_eq!(at_edge, 2, "the ends of its top and its foot");
    assert!(outlined([[1.1, 0.4], [1.5, 1.0]]).is_empty());
    // A sum of shares that rounds to just over 1 still ends on the edge.
    let whole = outlined([[0.0, 0.0], [1.000_001, 1.0]]).len();
    assert_eq!(whole, outlined([[0.0, 0.0], [1.0, 1.0]]).len());
}

/// The outline fits in the well under the controls of the title band, on a face
/// with a name at the plot's left too, and stands clear of that name.
#[test]
fn an_outline_clears_the_controls_and_the_name() {
    let grid = kudelma_style::tile::GRID;
    let look = &DARK.faces.contour;
    let reach = look.repeat_gap + look.repeat_dot * 0.5;
    for named in [false, true] {
        let view = FaceView {
            archetype: Archetype::Contour { band: 2, named },
            width: 21,
            height: 9,
            handles: Vec::new(),
            readout_rows: 0,
            readout_widths: Vec::new(),
            measured: false,
            bars_below: 0,
            name: String::new(),
        };
        let area = Rect::new(Point::new(0.0, 0.0), Size::new(21.0 * grid, 9.0 * grid));
        let layout = FaceLayout::new(area, &view);
        let (low, high) = (layout.at(0.0, 0.0), layout.at(1.0, 1.0));
        let controls = DARK.chrome.space.row + DARK.canvas.controls.button_height;
        assert!(high.y - reach >= controls, "{} under {controls}", high.y - reach);
        assert!(low.y + reach <= area.height && high.x + reach <= area.width);
        let picture = ContourPicture {
            rest: Some("In"),
            ..ContourPicture::default()
        };
        let name = label(&layout, &picture).expect("a name").1.x;
        let left = if named { name + DARK.faces.handle.gap } else { 0.0 };
        assert!(low.x - reach >= left, "{} past {left}", low.x - reach);
    }
}
