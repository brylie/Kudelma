//! A breath gauge and the different playing gestures (wind-instruments.md, Faces).

use super::*;
use kudelma_style::DARK;

/// A stroke has round ends. Its unturned rectangle includes both caps.
/// Keep their centres inside the plot and their full width inside the face.
/// The two ends coincide on a dot.
fn inside(layout: &FaceLayout, shape: &Shape) -> bool {
    let [x, y, w, h] = shape.rect();
    let (sin, cos) = shape.angle().sin_cos();
    let radius = h * 0.5;
    let half = (w - h) * 0.5;
    [-half, half].into_iter().all(|distance| {
        let x = x + w * 0.5 + cos * distance;
        let y = y + radius + sin * distance;
        layout.plot.contains(Point::new(x, y))
            && layout.area.contains(Point::new(x - radius, y - radius))
            && layout.area.contains(Point::new(x + radius, y + radius))
    })
}

/// The fixed body and its moving parts at each end of the range.
#[test]
fn the_part_moves_on_each_instrument() {
    use WindKind::*;
    let layout = layout();
    for kind in [
        Clarinet,
        BassClarinet,
        Flute,
        Piccolo,
        Recorder,
        PanFlute,
        Ocarina,
        Oboe,
        Bassoon,
        Duduk,
        Horn,
        Trombone,
        Trumpet,
        Tuba,
        SopranoSax,
        AltoSax,
        TenorSax,
        BaritoneSax,
    ] {
        let picture = BodyPicture {
            shape: BodyShape::Wind(kind),
            ..BodyPicture::default()
        };
        let value = FaceValue {
            picture: FacePicture::Body(picture.clone()),
            ..FaceValue::default()
        };
        for full in [true, false] {
            let mut shapes = Vec::new();
            build(&layout, &picture, full, &DARK, &mut shapes);
            assert!(!shapes.is_empty(), "{kind:?}");
            let shown = |movement| {
                let live = BodyLive {
                    wind: Some(WindLive { movement, length: 0.6 }),
                    moves: Some(0.25),
                    swing: 0.8,
                    ..BodyLive::default()
                };
                marks(&layout, &value, &live, full, &DARK)
            };
            let first = shown(0.0);
            let middle = shown(0.5);
            let last = shown(1.0);
            assert!(
                first.iter().map(Shape::rect).ne(last.iter().map(Shape::rect)),
                "{kind:?}"
            );
            for shape in shapes.iter().chain(&first).chain(&middle).chain(&last) {
                assert!(inside(&layout, shape), "{kind:?} {:?}", shape.rect());
            }
        }
    }
}

/// A higher note shortens the line, and spending air empties the gauge.
/// The two movements are independent of a hand at rest.
#[test]
fn the_air_and_the_tube_have_separate_scales() {
    let layout = layout();
    let at = |used, length| {
        let live = BodyLive {
            wind: Some(WindLive { movement: 0.5, length }),
            moves: Some(used),
            swing: 0.8,
            ..BodyLive::default()
        };
        super::super::wind::marks(layout.plot, WindKind::Clarinet, 0.5, &live, &DARK)
    };
    let full = at(0.0, 1.0);
    let spent = at(0.8, 1.0);
    let high = at(0.0, 0.2);
    assert!(full[0].rect()[2] > spent[0].rect()[2]);
    assert!(full[1].rect()[2] > high[1].rect()[2]);
    assert_eq!(full[0].rect(), high[0].rect());
    assert_eq!(full[1].rect(), spent[1].rect());
}
