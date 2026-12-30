use super::ToldAxis;
use crate::input::ControlPart;

/// A handle whose sideways twin is widget 3 and whose upright twin is 7.
const AXES: [Option<(usize, ControlPart)>; 2] = [Some((3, ControlPart::Main)), Some((7, ControlPart::Main))];

/// A press tells the first axis there is.
#[test]
fn a_press_tells_the_first_axis() {
    assert_eq!(ToldAxis::of(&AXES).twin(&AXES), Some(3));
    let upright = [None, AXES[1]];
    assert_eq!(ToldAxis::of(&upright).twin(&upright), Some(7));
    let none: [Option<(usize, ControlPart)>; 2] = [None, None];
    assert_eq!(ToldAxis::of(&none).twin(&none), None);
}

/// A drag up tells the upright value once it is past the click slop, and a
/// hand that shakes sideways after that does not take it back.
#[test]
fn a_drag_tells_the_value_it_moves() {
    let mut told = ToldAxis::of(&AXES);
    told.moved([0.0, 3.0]);
    assert_eq!(told.twin(&AXES), Some(3), "within the slop");
    told.moved([0.0, 3.0]);
    assert_eq!(told.twin(&AXES), Some(7));
    for _ in 0..10 {
        told.moved([1.0, 0.0]);
        told.moved([0.0, 3.0]);
    }
    assert_eq!(told.twin(&AXES), Some(7), "a shaking hand");
}

/// A slanting drag tells one value all along and the other at its end. A
/// straight one has nothing more to tell.
#[test]
fn both_values_are_told_when_both_changed() {
    let mut slanting = ToldAxis::of(&AXES);
    slanting.moved([5.0, 5.0]);
    slanting.moved([5.0, 5.0]);
    assert_eq!(slanting.twin(&AXES), Some(3));
    slanting.ends();
    assert_eq!(slanting.twin(&AXES), Some(7));
    let mut straight = ToldAxis::of(&AXES);
    straight.moved([5.0, 0.0]);
    straight.ends();
    assert_eq!(straight.twin(&AXES), Some(3));
}

/// A control of two values starts on the one its press takes.
#[test]
fn a_pair_starts_on_the_value_it_takes() {
    for part in [ControlPart::Main, ControlPart::Second] {
        assert_eq!(ToldAxis::on(part).part(), part);
    }
    let mut slanting = ToldAxis::on(ControlPart::Second);
    slanting.moved([5.0, 5.0]);
    assert_eq!(slanting.part(), ControlPart::Second);
    slanting.ends();
    assert_eq!(slanting.part(), ControlPart::Main);
}
