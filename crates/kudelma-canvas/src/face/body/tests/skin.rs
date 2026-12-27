//! A drum's skin: a circle seen from above, at any shape of plot
//! (module-faces.md, The body form, A struck skin).

use super::super::skin::{RADIUS, WIRES, spread};
use super::super::*;
use crate::face::Archetype;
use kudelma_style::DARK;
use kudelma_ui_core::Color;

/// A round skin's layout in a face `width` by `height` px, with one row of
/// readouts.
fn round(width: f32, height: f32) -> FaceLayout {
    let face = crate::face::FaceView {
        bars_below: 0,
        archetype: Archetype::Body { round: true },
        width: 16,
        height: 7,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(10.0, 20.0), Size::new(width, height)), &face)
}

/// The skin's shapes: a wide face, a tall one, and one at the reduced step.
fn layouts() -> [FaceLayout; 3] {
    [round(300.0, 100.0), round(120.0, 200.0), round(150.0, 75.0)]
}

/// A shape's rectangle.
fn area(shape: &Shape) -> Rect {
    let [x, y, width, height] = shape.rect();
    Rect::new(Point::new(x, y), Size::new(width, height))
}

/// A colour as a shape uploads it.
fn paint(color: Color) -> [f32; 4] {
    Shape::new(Rect::default(), 0.0, color, Color::TRANSPARENT, 0.0).fill()
}

/// The distance between two points.
fn apart(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// The skin is a true circle, as wide as it is high in px, at the plot's
/// middle and inside it, whatever the plot's shape: an ellipse made from
/// shares of the plot would fail on the tall face or the wide one.
#[test]
fn a_skin_is_a_circle_at_any_shape() {
    let shape = BodyShape::Skin {
        wires: false,
        hand: false,
    };
    for layout in layouts() {
        let plot = layout.plot;
        let middle = Point::new(plot.x + plot.width * 0.5, plot.y + plot.height * 0.5);
        let radius = RADIUS * plot.width.min(plot.height);
        let rim = stations(plot, shape, 0.5);
        for station in &rim {
            assert!(
                (apart(station.at, middle) - radius).abs() < 1e-3,
                "{plot:?}: {:?}",
                station.at
            );
        }
        let xs = rim.iter().map(|station| station.at.x);
        let ys = rim.iter().map(|station| station.at.y);
        let across = xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min);
        let down = ys.clone().fold(f32::MIN, f32::max) - ys.fold(f32::MAX, f32::min);
        assert!((across - down).abs() < 1e-3, "{plot:?}: {across} by {down}");
        assert!(radius < plot.width.min(plot.height) * 0.5);
    }
}

/// The handle goes from the left rim at 0 to the middle at a half, on the
/// line through the middle, and the dashed line stands where the dot does.
#[test]
fn a_skin_handle_runs_from_the_rim_to_the_middle() {
    let shape = BodyShape::Skin {
        wires: false,
        hand: false,
    };
    for layout in layouts() {
        let rim = stations(layout.plot, shape, 0.5);
        let at = |share| layout.handle_centre(handle_place(shape, share, true));
        let middle = Point::new((rim[0].at.x + rim[PIECES / 2].at.x) * 0.5, rim[0].at.y);
        assert!(apart(at(0.0), rim[0].at) < 1e-3, "{:?}", at(0.0));
        assert!(apart(at(0.5), middle) < 1e-3, "{:?}", at(0.5));
        assert!(at(0.1).x < at(0.3).x, "it moves right as it goes in");
        let value = FaceValue {
            handles: vec![handle_place(shape, 0.2, true)],
            ..FaceValue::default()
        };
        let dashes = crate::face::handle::tests::lit_marks(&layout, &value, &DARK);
        let dash = dashes.first().expect("a dashed line");
        assert!((area(dash).center().x - at(0.2).x).abs() < 1e-3);
    }
}

/// The rings spread from the struck place, each inside the next, up to the
/// rim, and never past it: the rim clips them.
#[test]
fn rings_spread_from_the_place_a_skin_is_struck() {
    let shape = BodyShape::Skin {
        wires: false,
        hand: false,
    };
    for layout in layouts() {
        let rim = stations(layout.plot, shape, 0.5);
        let (middle, radius) = super::super::skin::circle(layout.plot);
        let struck = layout.handle_centre(handle_place(shape, 0.2, true));
        let wide = |by| {
            let ring = spread(&rim, struck, 0.0, by);
            ring[PIECES / 2].x - ring[0].x
        };
        assert!(wide(0.2) > 0.0 && wide(0.6) > wide(0.2));
        for (point, station) in spread(&rim, struck, 0.0, 1.0).into_iter().zip(&rim) {
            assert!(apart(point, station.at) < 1e-3);
        }
        for by in [0.1, 0.5, 0.9] {
            for point in spread(&rim, struck, 0.0, by) {
                assert!(apart(point, middle) < radius + 1e-3, "{by}: {point:?}");
            }
        }
    }
}

/// A skin's picture at rest, struck at `place` with a mallet of `hardness`.
fn built(layout: &FaceLayout, wires: bool, hardness: Option<f32>) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let picture = BodyPicture {
        place: 0.2,
        shape: BodyShape::Skin { wires, hand: false },
        hardness,
        ..BodyPicture::default()
    };
    build(layout, &picture, true, &DARK, &mut shapes);
    shapes
}

/// The wires lie across the skin below its middle, inside the rim, at rest
/// and while they rattle; a skin with none draws none.
#[test]
fn wires_lie_across_the_skin() {
    for layout in layouts() {
        let (middle, radius) = super::super::skin::circle(layout.plot);
        let wires = built(&layout, true, None);
        let plain = built(&layout, false, None);
        assert_eq!(wires.len(), plain.len() + WIRES.len());
        for wire in &wires[plain.len()..] {
            let rect = area(wire);
            assert!(rect.width > rect.height, "straight across: {rect:?}");
            assert!(rect.center().y > middle.y);
            for x in [rect.x, rect.x + rect.width] {
                assert!(apart(Point::new(x, rect.center().y), middle) < radius, "{rect:?}");
            }
        }
    }
}

/// The overlay's shapes of a skin with wires, at `rattle`.
fn rattling(layout: &FaceLayout, rattle: f32) -> Vec<Shape> {
    let value = FaceValue {
        picture: FacePicture::Body(BodyPicture {
            shape: BodyShape::Skin {
                wires: true,
                hand: false,
            },
            ..BodyPicture::default()
        }),
        ..FaceValue::default()
    };
    let live = BodyLive {
        swing: 0.5,
        rattle,
        ..BodyLive::default()
    };
    marks(layout, &value, &live, true, &DARK)
}

/// Rattling wires grow thick in the audio colour, and the area of the swing
/// lies over them.
#[test]
fn rattling_wires_lie_under_the_swing() {
    let audio = DARK.signal(kudelma_style::SignalRole::Audio);
    for layout in layouts() {
        let still = rattling(&layout, 0.0);
        let shapes = rattling(&layout, 1.0);
        assert_eq!(shapes.len(), still.len() + WIRES.len());
        let band = shapes
            .iter()
            .position(|shape| shape.fill() == paint(DARK.faces.body.band))
            .expect("an area");
        for wire in &shapes[..WIRES.len()] {
            assert_eq!(wire.fill(), paint(audio));
            assert!(area(wire).height > DARK.faces.body.edge);
        }
        assert!(band >= WIRES.len());
    }
}

/// The mallet's head lies where the skin is struck: small and bright for a hard
/// one, large and dim for a soft one, with a stick that ends inside the well and
/// past the rim. A bare hand has no stick.
#[test]
fn the_mallet_lies_on_the_skin() {
    for layout in layouts() {
        let plain = built(&layout, false, None);
        let mallet = |hardness| built(&layout, false, Some(hardness)).split_off(plain.len());
        let struck = layout.handle_centre(handle_place(SKIN, 0.2, true));
        let (soft, hard) = (mallet(0.0), mallet(1.0));
        assert_eq!(soft.len(), 3, "the stick, the gap beside it, and the head");
        let (large, small) = (area(&soft[2]), area(&hard[2]));
        assert!(apart(small.center(), struck) < 1e-3 && apart(large.center(), struck) < 1e-3);
        assert!(large.width > small.width);
        assert!(soft[2].fill()[0] < hard[2].fill()[0], "a soft head is dimmer");
        let (middle, radius) = super::super::skin::circle(layout.plot);
        let stick = area(&soft[1]);
        let end = struck + (stick.center() - struck) * 2.0;
        assert!(apart(end, middle) > radius, "it goes over the rim: {end:?}");
        assert!(end.y < layout.area.y + layout.area.height, "{end:?}");
        let mut shapes = Vec::new();
        let picture = BodyPicture {
            shape: BodyShape::Skin {
                wires: false,
                hand: true,
            },
            place: 0.2,
            hardness: Some(0.5),
            ..BodyPicture::default()
        };
        build(&layout, &picture, true, &DARK, &mut shapes);
        assert_eq!(shapes.len(), plain.len() + 1, "a hand has no stick");
    }
}

/// While the handle shows, the head opens to a ring round it, which the handle
/// and its gap never cover.
#[test]
fn the_head_opens_round_the_handle() {
    let handle = &DARK.faces.handle;
    for layout in layouts() {
        for hardness in [0.0, 0.5, 1.0] {
            let picture = BodyPicture {
                shape: SKIN,
                place: 0.2,
                hardness: Some(hardness),
                ..BodyPicture::default()
            };
            let place = handle_place(SKIN, 0.2, true);
            let ring = opened(&layout, &picture, place, &DARK).expect("a ring");
            assert!(apart(area(&ring).center(), layout.handle_centre(place)) < 1e-3);
            let inner = area(&ring).width * 0.5 - ring.border_width();
            assert!(inner >= handle.size * 0.5 + handle.gap - 1e-3, "{inner} px");
        }
    }
}

/// While the skin swings, the mallet lies over the area that spreads from it.
#[test]
fn the_mallet_lies_over_the_swing() {
    for layout in layouts() {
        let value = FaceValue {
            picture: FacePicture::Body(BodyPicture {
                shape: SKIN,
                place: 0.2,
                hardness: Some(0.0),
                ..BodyPicture::default()
            }),
            ..FaceValue::default()
        };
        let live = BodyLive {
            swing: 0.5,
            ..BodyLive::default()
        };
        let shapes = marks(&layout, &value, &live, true, &DARK);
        let last = shapes.last().expect("a head");
        assert_eq!(last.fill(), paint(DARK.mallet_head(0.0)));
    }
}

/// A soft stroke shows too: its area starts at the head's edge, so it reaches
/// past the head, open or not, at every hardness, and it still ends at the rim.
#[test]
fn a_small_swing_shows_round_the_head() {
    let layout = round(300.0, 200.0);
    let rim = stations(layout.plot, SKIN, 0.4);
    let struck = layout.handle_centre(handle_place(SKIN, 0.4, true));
    for hardness in [0.0, 0.5, 1.0] {
        let head = crate::face::mallet::opened_radius(hardness, &DARK);
        for by in [0.05, 0.2] {
            for point in spread(&rim, struck, head, by) {
                assert!(apart(point, struck) > head, "{hardness}, {by}: {point:?}");
            }
        }
        for (point, station) in spread(&rim, struck, head, 1.0).into_iter().zip(&rim) {
            assert!(apart(point, station.at) < 1e-3);
        }
    }
    // Struck at the rim, the rim cuts the circle off.
    let struck = layout.handle_centre(handle_place(SKIN, 0.0, true));
    let (middle, radius) = super::super::skin::circle(layout.plot);
    for by in [0.0, 0.3, 1.0] {
        for point in spread(&rim, struck, 13.0, by) {
            assert!(apart(point, middle) < radius + 1e-3, "{by}: {point:?}");
        }
    }
}

/// The drawn overlay keeps that too: at a small swing its area is wider than
/// the head, soft or hard.
#[test]
fn the_overlay_shows_a_small_swing_past_the_head() {
    let layout = round(300.0, 200.0);
    let band = paint(DARK.faces.body.band);
    for hardness in [0.0, 0.5, 1.0] {
        let value = FaceValue {
            picture: FacePicture::Body(BodyPicture {
                shape: SKIN,
                place: 0.4,
                hardness: Some(hardness),
                ..BodyPicture::default()
            }),
            handles: vec![handle_place(SKIN, 0.4, true)],
            ..FaceValue::default()
        };
        let live = BodyLive {
            swing: 0.1,
            ..BodyLive::default()
        };
        let shapes = marks(&layout, &value, &live, true, &DARK);
        let slices = shapes.iter().filter(|shape| shape.fill() == band).map(area);
        let (left, right) = slices.fold((f32::MAX, f32::MIN), |(left, right), slice| {
            (left.min(slice.x), right.max(slice.x + slice.width))
        });
        let head = area(shapes.last().expect("a head"));
        assert!(
            left < head.x && right > head.x + head.width,
            "{hardness}: {left} to {right}, {head:?}"
        );
    }
}

/// A skin with no wires, struck with a mallet.
const SKIN: BodyShape = BodyShape::Skin {
    wires: false,
    hand: false,
};

/// A place across the world reads back as the handle's share of the skin,
/// the inverse of where the handle stands, so a dragged dot with a track
/// stays under the pointer; a flat body reads a share of the plot.
#[test]
fn a_skin_reads_the_pointer_along_its_handle() {
    let shape = BodyShape::Skin {
        wires: false,
        hand: false,
    };
    for layout in layouts() {
        for share in [0.0, 0.2, 0.5] {
            let at = layout.handle_centre(handle_place(shape, share, true));
            assert!((layout.handle_share(at.x) - share).abs() < 1e-4, "{share}");
        }
    }
    let flat = super::layout();
    let plot = flat.plot;
    assert!((flat.handle_share(plot.x + plot.width * 0.3) - 0.3).abs() < 1e-6);
}
