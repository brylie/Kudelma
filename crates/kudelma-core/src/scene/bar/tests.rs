//! Tests of the bar alone (`docs/design/scene.md`, The bar).

use super::*;

/// A bar with `count` scenes, at the first one.
fn bar(count: usize) -> SceneBar {
    let mut bar = SceneBar::default();
    bar.set_count(count);
    step(&mut bar);
    bar
}

/// One step with no change of time, and no control turned.
fn step(bar: &mut SceneBar) -> SceneStep {
    let mut step = bar.begin_step(SceneCurve::Even);
    bar.end_step(false, &mut step);
    step
}

/// One step with a cable at `value`.
fn cable(bar: &mut SceneBar, value: f32) -> SceneStep {
    bar.read_cable(Some(value));
    step(bar)
}

/// A source that shakes at an end arrives once, and one that stops a hair
/// before it arrives too. The place itself is always exact.
#[test]
fn an_end_is_reached_once() {
    let mut bar = bar(2);
    cable(&mut bar, 0.5);
    let mut arrivals = 0;
    for value in [0.994, 0.996, 0.993, 0.999, 0.991, 1.0, 0.995] {
        let step = cable(&mut bar, value);
        assert_eq!(step.place, value);
        arrivals += usize::from(step.arrived.is_some());
    }
    assert_eq!((arrivals, bar.there()), (1, 1));
    assert!(cable(&mut bar, 0.98).left);
    assert_eq!(cable(&mut bar, 1.0).arrived, Some(1));
}

/// With a cable, a scene goes to the far end at once while the bar is at an
/// end. Between them it waits, a later one takes its place, and a letter that
/// is at an end takes the wait away.
#[test]
fn a_letter_with_a_cable_waits_for_an_end() {
    let mut bar = bar(4);
    cable(&mut bar, 0.0);
    bar.ask(2);
    assert_eq!(bar.state().ends, [Some(0), Some(2)]);
    assert_eq!(bar.state().doing, SceneDoing::Rests);
    cable(&mut bar, 0.5);
    bar.ask(1);
    bar.ask(3);
    let state = bar.state();
    assert_eq!((state.ends, state.coming), ([Some(0), Some(2)], Some(3)));
    assert_eq!(state.doing, SceneDoing::WaitsForEnd);
    cable(&mut bar, 1.0);
    assert_eq!((bar.there(), bar.state().ends), (2, [Some(3), Some(2)]));
    cable(&mut bar, 0.5);
    bar.ask(0);
    bar.ask(3);
    assert_eq!(bar.state().doing, SceneDoing::Held);
    bar.ask(0);
    bar.read_cable(None);
    assert_eq!(bar.state().doing, SceneDoing::Held, "the wait ends with the cable");
    assert_eq!(bar.state().base, 0.5, "and the bar stays");
}

/// An edit of the letter alone puts the bar where that scene is, and gives it
/// a place if it is at neither end.
#[test]
fn an_edit_puts_the_parts_in_order() {
    let mut bar = bar(3);
    for (scene, ends, base) in [(1, [0, 1], 1.0), (0, [0, 1], 0.0), (2, [2, 1], 0.0)] {
        bar.put(0, scene as f32);
        assert!(step(&mut bar).placed);
        let state = bar.state();
        assert_eq!((state.there, state.ends, state.base), (scene, ends.map(Some), base));
        assert!(!bar.take_done(), "nothing arrives");
    }
    bar.set_count(2);
    step(&mut bar);
    let state = bar.state();
    assert_eq!((state.there, state.ends, state.base), (1, [Some(0), Some(1)], 1.0));
    bar.set_count(1);
    step(&mut bar);
    bar.hold(0.5);
    assert_eq!(step(&mut bar).place, 0.0, "one scene has no way to go");
}

/// Only the far end takes another scene, and never the one at the near end.
#[test]
fn only_the_far_end_can_be_chosen() {
    let mut bar = bar(3);
    bar.choose(0, Some(2));
    bar.choose(1, Some(0));
    bar.choose(1, None);
    assert_eq!(bar.state().ends, [Some(0), Some(1)]);
    bar.choose(1, Some(2));
    assert_eq!(bar.state().ends, [Some(0), Some(2)]);
    bar.hold(0.5);
    step(&mut bar);
    bar.choose(1, Some(1));
    assert_eq!(bar.state().ends, [Some(0), Some(2)], "both are part of the mix");
}

/// Edits can reach the bar before the list with their scene does. They count
/// for that list once it is there, and until a press takes their place.
#[test]
fn an_edit_waits_for_its_scene() {
    let mut bar = SceneBar::default();
    bar.set_count(2);
    for (own, value) in [2.0, 2.0, 1.0, 3.0].into_iter().enumerate() {
        bar.put(own, value);
    }
    step(&mut bar);
    assert!(bar.state().there < 2);
    bar.set_count(3);
    step(&mut bar);
    let state = bar.state();
    assert_eq!((state.there, state.ends, state.at), (2, [Some(1), Some(2)], Some(1)));
    bar.hold(0.0);
    step(&mut bar);
    bar.set_count(4);
    step(&mut bar);
    assert_eq!(bar.state().there, 1, "a hand took its place");
}

/// A hand that comes right after an edit of an end has a step of its own, so
/// the bar leaves its end and takes the controls with it.
#[test]
fn a_hand_after_an_edit_has_its_own_step() {
    let mut bar = bar(3);
    bar.put(3, 3.0);
    bar.hold(0.4);
    assert!(bar.has_work());
    let edit = step(&mut bar);
    assert!(edit.placed && edit.place == 0.0 && !edit.left);
    assert!(bar.has_work(), "the hand still waits");
    let hand = step(&mut bar);
    assert!(!hand.placed && hand.place == 0.4 && hand.left);
    assert_eq!(bar.state().ends, [Some(0), Some(2)]);
}

/// A bar put at an end that is "Now" stays there, though the scene that arrived
/// last stands at the other end.
#[test]
fn an_edit_puts_the_bar_at_now() {
    for (at, own) in [(0, [1.0, 0.0, 0.0, 2.0]), (1, [1.0, 2.0, 1.0, 0.0])] {
        let mut bar = bar(2);
        for (index, value) in own.into_iter().enumerate() {
            bar.put(index, value);
        }
        assert!(step(&mut bar).placed);
        assert_eq!((bar.state().own(), bar.state().at), (own, Some(at)));
    }
}
