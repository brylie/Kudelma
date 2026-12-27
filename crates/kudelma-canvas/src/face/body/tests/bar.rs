//! A struck bar, and the mallet on it (module-faces.md, The body form, A
//! struck bar and The mallet).

use super::super::{StruckBar, UnderBar};
use super::*;
use kudelma_style::DARK;

/// A wooden bar with an arch, over a tube open by `open` percent.
fn wooden(open: u8, shaft: bool) -> StruckBar {
    StruckBar {
        long: 90,
        thick: 20,
        arch: 68,
        wood: true,
        under: UnderBar::Tube { wide: 12, open, shaft },
    }
}

/// The picture of `look`, struck at `place` with a mallet of `hardness`.
fn picture(look: StruckBar, place: f32, hardness: Option<f32>) -> BodyPicture {
    BodyPicture {
        shape: BodyShape::Struck(look),
        place,
        hardness,
        ..BodyPicture::default()
    }
}

/// The shapes at rest.
fn built(look: StruckBar, place: f32, hardness: Option<f32>, full: bool) -> Vec<Shape> {
    let mut shapes = Vec::new();
    build(&layout(), &picture(look, place, hardness), full, &DARK, &mut shapes);
    shapes
}

/// The overlay's shapes while it plays `live`.
fn playing(look: StruckBar, live: &BodyLive, full: bool) -> Vec<Shape> {
    let value = FaceValue {
        picture: FacePicture::Body(picture(look, 0.42, Some(0.5))),
        ..FaceValue::default()
    };
    marks(&layout(), &value, live, full, &DARK)
}

/// The mallet's head: the one shape filled for `hardness`.
fn head(shapes: &[Shape], hardness: f32) -> Rect {
    let fill = kudelma_ui::paint::Shape::new(
        Rect::new(Point::ORIGIN, Size::new(1.0, 1.0)),
        0.0,
        DARK.mallet_head(hardness),
        Color::TRANSPARENT,
        0.0,
    )
    .fill();
    let radius = |shape: &&Shape| shape.fill() == fill && shape.border()[3] > 0.0;
    area(shapes.iter().find(radius).expect("a head"))
}

/// The handle stands on the bar's middle line, from the bar's own left end to
/// its middle, whatever its length.
#[test]
fn position_runs_along_the_bars_own_length() {
    let layout = layout();
    let plot = layout.plot;
    for long in [46, 65, 93] {
        let look = StruckBar {
            long,
            ..wooden(100, false)
        };
        let at = |share| layout.handle_centre(handle_place(BodyShape::Struck(look), share, true));
        let half = plot.width * f32::from(long) / 200.0;
        let middle = plot.x + plot.width * 0.5;
        assert!((at(0.0).x - (middle - half)).abs() < 1e-2, "{long}");
        assert!((at(0.5).x - middle).abs() < 1e-2, "{long}");
        assert!((at(0.0).y - (plot.y + plot.height * super::super::bar::LINE)).abs() < 1e-2);
    }
}

/// A soft head is larger and dimmer than a hard one, it stands on the bar at
/// the place that is struck, and it never shows under a thin bar.
#[test]
fn the_head_says_how_hard_the_mallet_is() {
    let layout = layout();
    for thick in [7, 20] {
        let look = StruckBar {
            thick,
            ..wooden(100, false)
        };
        let struck = layout.handle_centre(handle_place(BodyShape::Struck(look), 0.42, true));
        let half = layout.plot.height * f32::from(thick) / 200.0;
        let heads = [0.0, 0.5, 1.0].map(|hard| head(&built(look, 0.42, Some(hard), true), hard));
        for at in heads {
            assert!((at.center().x - struck.x).abs() < 1e-3);
            let foot = at.y + at.height;
            assert!(foot >= struck.y - half, "it touches: {foot}");
            assert!(foot <= struck.y + half, "it shows under the bar: {foot}");
        }
        assert!(heads[0].width > heads[1].width && heads[1].width > heads[2].width);
    }
    let bright = |hard: f32| DARK.mallet_head(hard).r;
    assert!(bright(0.0) < bright(0.5) && bright(0.5) < bright(1.0));
}

/// The stick ends inside the well, also where the bar is struck at its end.
#[test]
fn the_stick_stays_in_the_well() {
    let layout = layout();
    for place in [0.0, 0.2, 0.5] {
        for hardness in [0.0, 1.0] {
            for shape in built(wooden(100, false), place, Some(hardness), true) {
                let at = centre(&shape);
                let [_, _, width, height] = shape.rect();
                let reach = width.max(height) * 0.5 * std::f32::consts::FRAC_1_SQRT_2;
                if shape.fill() == head_dim() {
                    assert!(at.x - reach >= layout.area.x - 1.0, "{place}: {at:?}");
                    assert!(at.y - reach >= layout.area.y - 1.0, "{place}: {at:?}");
                }
            }
        }
    }
}

/// The paint of a stick, a tube, and a support.
fn head_dim() -> [f32; 4] {
    super::super::super::chain::dot(Point::ORIGIN, 1.0, DARK.surfaces.text_dim, Color::TRANSPARENT, 0.0).fill()
}

/// A tube with a shaft always shows its disc. Without one the disc shows only
/// while the tube is not all open.
#[test]
fn a_disc_shows_while_it_can_shut_the_tube() {
    let count = |look| built(look, 0.42, None, true).len();
    let bare = count(wooden(100, false));
    assert_eq!(count(wooden(99, false)), bare + 1, "a disc");
    assert_eq!(count(wooden(100, true)), bare + 2, "a disc and its shaft");
}

/// At the reduced step the bar and its tube stay, and the mallet, the disc, the
/// shaft, and the cords go.
#[test]
fn the_reduced_step_keeps_the_bar_and_its_tube() {
    let full = built(wooden(50, true), 0.42, Some(0.5), true).len();
    let small = built(wooden(50, true), 0.42, Some(0.5), false).len();
    // A stick, a head, a shaft, a disc, and two cords.
    assert_eq!(full, small + 6);
}

/// At rest the overlay draws nothing. A strike adds a band that starts at the
/// bar's edges and stays in the well, and it dies with the swing.
#[test]
fn a_struck_bar_swings_from_its_edges() {
    let layout = layout();
    let live = |swing| BodyLive {
        swing,
        ..BodyLive::default()
    };
    let look = wooden(100, false);
    assert!(playing(look, &live(0.0), true).is_empty());
    assert!(playing(look, &live(f32::NAN), true).is_empty());
    let highest = |swing| {
        let shapes = playing(look, &live(swing), false);
        area(&shapes[0]).y
    };
    let bar = area(&built(look, 0.42, None, false)[3]).y;
    assert!(highest(0.2) < bar && highest(1.0) < highest(0.2));
    assert!(highest(1.0) > layout.area.y);
    assert_eq!(highest(1.0), highest(4.0));
}

/// A modulated Resonator draws the disc it plays now as dashes in the
/// assignment colour, at rest too, and not at the reduced step.
#[test]
fn a_modulated_tube_draws_the_disc_it_plays() {
    let live = BodyLive {
        open: Some(15),
        ..BodyLive::default()
    };
    let shapes = playing(wooden(50, true), &live, true);
    let fill =
        super::super::super::chain::dot(Point::ORIGIN, 1.0, DARK.roles.assignment, Color::TRANSPARENT, 0.0).fill();
    assert!(!shapes.is_empty() && shapes.iter().all(|shape| shape.fill() == fill));
    assert!(playing(wooden(50, true), &live, false).is_empty());
}
