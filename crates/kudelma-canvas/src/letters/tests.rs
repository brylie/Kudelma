use super::*;
use kudelma_style::DARK;
use kudelma_ui_core::{Point, Size};

/// The widget's area as a panel gives it: 27 by 2 grid units of 20 px.
fn area() -> Rect {
    Rect::new(Point::new(40.0, 60.0), Size::new(540.0, 40.0))
}

/// The letters of `count` phrases out of eight.
fn view(count: usize) -> LettersView {
    LettersView { count, most: 8 }
}

/// Each button has a number that stays its own as phrases come and go, so the
/// keyboard and a screen reader keep their place.
#[test]
fn a_number_is_one_button() {
    for count in 1..=8 {
        let view = view(count);
        let add = usize::from(count < 8);
        assert_eq!(view.parts().count(), count + 2 + add, "\"+\" only while one more fits");
        for part in view.parts() {
            assert_eq!(view.part(view.number(part)), part, "{count} phrases");
        }
    }
    // The keys that were on "+" go to the last letter when the eighth comes, and are
    // on "+" again when one goes.
    let add = view(7).number(LetterPart::Add);
    assert_eq!(view(1).number(LetterPart::Add), add);
    assert_eq!(view(8).part(add), LetterPart::Phrase(7));
    assert_eq!(view(7).part(add), LetterPart::Add);
}

/// Every button is a target of 24 by 24 px or more (WCAG 2.2, SC 2.5.8), in the
/// area, and takes a press in its middle. None lies on another.
#[test]
fn every_button_takes_its_press() {
    for count in 1..=8 {
        let mut right = 0.0;
        for part in view(count).parts() {
            let place = view(count).place(area(), part, &DARK);
            assert!(place.width >= 24.0 && place.height >= 24.0);
            assert!(place.x >= right, "{part:?} is right of the one before");
            assert!(place.x + place.width <= area().x + area().width);
            assert!(place.y >= area().y && place.y + place.height <= area().y + area().height);
            assert_eq!(view(count).part_at(area(), place.center(), &DARK), Some(part));
            right = place.x + place.width;
        }
    }
}

/// The words after the buttons have room for the longest ones, with seven phrases
/// and "+", and with eight.
#[test]
fn the_words_have_room() {
    for count in [7, 8] {
        let (at, width) = view(count).words_place(area(), &DARK);
        let last = view(count).place(area(), view(count).last(), &DARK);
        assert!(at.x > last.x + last.width);
        assert!(width > 100.0, "{width}");
    }
}

/// The keys go from button to button and stop at the ends.
#[test]
fn a_step_stops_at_the_ends() {
    let view = view(2);
    assert_eq!(view.step(LetterPart::Previous, false), LetterPart::Previous);
    assert_eq!(view.step(LetterPart::Next, true), LetterPart::Phrase(0));
    assert_eq!(view.step(LetterPart::Phrase(1), true), LetterPart::Add);
    assert_eq!(view.step(LetterPart::Add, true), LetterPart::Add);
}
