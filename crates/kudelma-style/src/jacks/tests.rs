use super::*;
use crate::DARK;

/// The rings' sizes are the visual system's: the activity ring is 7 px
/// larger than the jack, and the hover ring 7 px larger than that.
#[test]
fn the_rings_are_the_sizes_the_spec_gives() {
    for (shape, activity, hover) in [
        (JackShape::Circle, (22.0, 22.0), (29.0, 29.0)),
        (JackShape::PhaseRing, (22.0, 22.0), (29.0, 29.0)),
        (JackShape::Diamond, (23.0, 23.0), (30.0, 30.0)),
        (JackShape::Pill, (17.0, 24.0), (24.0, 31.0)),
        (JackShape::Square, (21.0, 21.0), (28.0, 28.0)),
    ] {
        assert_eq!(DARK.activity_ring(shape), activity, "{shape:?}");
        assert_eq!(DARK.hover_ring(shape, 1.0), hover, "{shape:?}");
    }
}

/// Two jacks in neighbouring rows, of any two shapes, both carrying a
/// signal: their activity rings are 2 px or more apart.
#[test]
fn rings_in_neighbouring_rows_stay_apart() {
    for a in JackShape::ALL {
        for b in JackShape::ALL {
            let room = crate::floors::PORT_ROW - (DARK.activity_ring(a).1 + DARK.activity_ring(b).1) * 0.5;
            assert!(room >= 2.0, "{a:?} over {b:?}: {room}");
        }
    }
}

/// The square's ring runs beside the square: its corners have the same
/// centre. The other rings are round.
#[test]
fn a_ring_follows_its_jack() {
    let ring = DARK.activity_ring(JackShape::Square);
    assert_eq!(DARK.round_jack(JackShape::Square, ring), DARK.canvas.jack.corner + 3.5);
    assert_eq!(
        DARK.round_jack(JackShape::Pill, DARK.activity_ring(JackShape::Pill)),
        8.5
    );
}

/// The diamond is a turned square with 1 px corners, whose tips are 16 px
/// apart.
#[test]
fn the_diamond_is_a_turned_square() {
    assert!((DARK.diamond_side() - 11.9).abs() < 0.05, "{}", DARK.diamond_side());
    assert_eq!(DARK.jack_reach(JackShape::Diamond), 8.0);
}

/// A restyle that grows a jack moves its rings with it, keeping the gap.
#[test]
fn a_larger_jack_moves_its_rings() {
    let mut big = DARK;
    big.canvas.jack.circle += 4.0;
    let circle = JackShape::Circle;
    assert_eq!(big.activity_ring(circle).0, DARK.activity_ring(circle).0 + 4.0);
    assert_eq!(big.hover_ring(circle, 1.0).0, DARK.hover_ring(circle, 1.0).0 + 4.0);
}

/// Zoomed out to 10%, one screen pixel is ten world units: the hover ring's
/// gap and width grow by that, so they stay their tokens' size on screen,
/// while the activity ring inside keeps its world size.
#[test]
fn the_hover_ring_keeps_its_gap_and_width_in_screen_pixels() {
    let ring = DARK.canvas.hover_ring;
    let out = DARK.hover_ring(JackShape::Circle, 10.0).0;
    let grown = out - DARK.activity_ring(JackShape::Circle).0;
    assert!((grown - 2.0 * (ring.gap + ring.width) * 10.0).abs() < 1e-3, "{grown}");
}
