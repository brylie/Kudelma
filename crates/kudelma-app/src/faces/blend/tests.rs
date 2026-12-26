//! Tests for the blend face in the app, on Crossfade (module-faces.md, The
//! blend face).

use super::*;
use kudelma_core::param;
use kudelma_modules::mix::CROSSFADE;

/// What Crossfade's face draws.
fn draw() -> BlendDraw {
    match CROSSFADE.face().unwrap().1.draws {
        FaceDraw::Blend(draw) => draw,
        _ => panic!("a blend face"),
    }
}

/// Crossfade's face at `mix`, and its picture.
fn at(mix: f32, linear: bool) -> (FaceValue, BlendPicture) {
    let (controller, id) = crate::faces::tests::one(&CROSSFADE);
    let mut node = controller.graph().node(id).unwrap().clone();
    node.params[param!(CROSSFADE, "mix").index()] = mix;
    node.params[param!(CROSSFADE, "curve").index()] = f32::from(u8::from(linear));
    let value = value(&CROSSFADE, CROSSFADE.face().unwrap().1, &node);
    let FacePicture::Blend(picture) = value.picture.clone() else {
        panic!("a blend picture");
    };
    (value, picture)
}

/// A falls from full to nothing while B rises, and the two meet at half under
/// Linear and high under Equal power.
#[test]
fn the_two_laws_meet_at_their_own_height() {
    for (linear, meets) in [(true, 0.5), (false, std::f32::consts::FRAC_1_SQRT_2)] {
        let (value, picture) = at(0.5, linear);
        let (a, b) = (&value.curves[0].points, &picture.second);
        assert!(a.windows(2).all(|p| p[1][1] < p[0][1]), "A falls");
        assert!(b.windows(2).all(|p| p[1][1] > p[0][1]), "B rises");
        let ends = [a[0][1], b[0][1], a[a.len() - 1][1], b[b.len() - 1][1]];
        let full = [1.0, 0.0, 0.0, 1.0];
        assert!(ends.iter().zip(full).all(|(x, y)| (x - y).abs() < 1e-6), "{ends:?}");
        for [x, y] in picture.crossings {
            assert!(x == 0.5 && (y - meets).abs() < 1e-6, "{y}");
        }
    }
}

/// The handle stands on the floor at Mix, and the rings on both curves there.
#[test]
fn the_line_stands_at_mix() {
    let (value, picture) = at(0.25, true);
    assert_eq!((value.handles[0].x, value.handles[0].y), (0.25, 0.0));
    assert_eq!(picture.crossings, [[0.25, 0.75], [0.25, 0.25]]);
    assert_eq!(picture.names, ["A", "B"]);
}

/// The words say Mix, the law, and how loud each input is.
#[test]
fn the_words_say_how_loud_each_input_is() {
    assert_eq!(
        at(0.25, true).0.line,
        "Crossfade blend. Mix 0.25, curve Linear. A 75%, B 25%."
    );
    assert_eq!(
        at(0.5, false).0.line,
        "Crossfade blend. Mix 0.50, curve Equal power. A 71%, B 71%."
    );
}

/// A modulated Mix draws its own line, and none while it stands on the set
/// one.
#[test]
fn a_modulated_mix_draws_its_line() {
    let params = |mix| at(mix, true).0.handles[0].x;
    assert_eq!(params(0.25), 0.25);
    let (set, live) = ([0.25, 1.0], [0.75, 1.0]);
    assert!(live_points(&CROSSFADE, draw(), &set, &set).is_empty());
    assert_eq!(live_points(&CROSSFADE, draw(), &set, &live), [[0.75, 0.0], [0.75, 1.0]]);
}
