//! Tests for a number's step buttons and its spin button keys
//! (panel-widgets.md, Number, Step buttons).

use super::*;
use crate::WidgetValue;
use crate::camera::Camera;
use crate::controls::step_buttons;
use crate::scene::{HoverText, ModuleView, PanelView, WidgetView};
use loom_style::DARK;

/// The tile's ID.
const TILE: u32 = 1;
/// The number's widget index.
const NUMBER: usize = 0;
/// The whole steps of the number's range: 1 to 17 steps of a lane.
const STEPS: u32 = 16;

/// A tile with one number with step buttons over a range of [`STEPS`].
fn scene() -> Scene {
    let number = WidgetView {
        kind: WidgetViewKind::Number {
            steps: STEPS,
            key_step: 0.0,
            buttons: true,
        },
        x: 0,
        y: 0,
        label: "Steps 1".into(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: false,
        level: false,
    };
    let tile = ModuleView {
        size: None,
        unknown: false,
        voices: 1,
        id: TILE,
        title: "Rows".into(),
        hover: HoverText::default(),
        icon: None,
        position: Point::ORIGIN,
        inputs: vec![],
        outputs: vec![],
        panel: PanelView {
            width: 7,
            height: 2,
            widgets: vec![number],
            ..PanelView::default()
        },
    };
    Scene::new(vec![tile], Vec::new())
}

/// The number on a canvas at zoom 1, with the app's part played by the
/// test: each value the canvas sets is shown back, as the app does.
struct Rig {
    scene: Scene,
    selected: BTreeSet<u32>,
    values: PanelValues,
    state: CanvasInput,
    reduced: bool,
}

impl Rig {
    /// The number at `step` of [`STEPS`], its tile selected.
    fn at(step: u32) -> Self {
        let mut rig = Self {
            scene: scene(),
            selected: BTreeSet::from([TILE]),
            values: PanelValues::new(),
            state: CanvasInput::default(),
            reduced: false,
        };
        rig.show(step as f32 / STEPS as f32);
        // The first frame frames the patch; the camera then goes back to
        // zoom 1, so a screen point is the world point.
        rig.send(Some(Event::Redraw), None, Instant::now());
        rig.state.camera = Camera {
            origin: Point::ORIGIN,
            zoom: 1.0,
        };
        rig
    }

    /// Shows the number at `position`.
    fn show(&mut self, position: f32) {
        self.values.set(
            TILE,
            NUMBER,
            WidgetValue {
                position,
                ..WidgetValue::default()
            },
        );
    }

    /// Sends `event` with the pointer at `at`, shows each value set, and
    /// returns what the canvas reported.
    fn send(&mut self, event: Option<Event>, at: Option<Point>, now: Instant) -> Vec<CanvasEvent> {
        let model = CanvasModel::new(&self.scene, &self.selected)
            .values(&self.values)
            .reduced_motion(self.reduced);
        let moment = Moment {
            pointer: at,
            bounds: Rect::new(Point::ORIGIN, Size::new(800.0, 600.0)),
            now,
        };
        let out = match &event {
            Some(event) => self.state.handle(&model, event, moment),
            None => self.state.pass(&model, moment),
        };
        drop(model);
        for event in &out.events {
            if let CanvasEvent::SetControl { position, .. } = *event {
                self.show(position);
            }
        }
        out.events
    }

    /// The centre of `button`.
    fn button(&self, button: StepButton) -> Point {
        let rect = self.scene.module(TILE).and_then(|m| m.widget_bounds(NUMBER)).unwrap();
        let (_, square) = step_buttons(rect, &DARK)
            .into_iter()
            .find(|(b, _)| *b == button)
            .unwrap();
        square.center()
    }

    /// A press of the left button at `at`, the pointer moving there first.
    fn press(&mut self, at: Point, now: Instant) -> Vec<CanvasEvent> {
        let mut events = self.send(Some(Event::Pointer(PointerEvent::Moved)), Some(at), now);
        events.extend(self.send(
            Some(Event::Pointer(PointerEvent::Pressed(PointerButton::Left))),
            Some(at),
            now,
        ));
        events
    }

    /// A release of the left button at `at`.
    fn release(&mut self, at: Point, now: Instant) -> Vec<CanvasEvent> {
        self.send(
            Some(Event::Pointer(PointerEvent::Released(PointerButton::Left))),
            Some(at),
            now,
        )
    }

    /// A key press with `modifiers`, with the number focused.
    fn key(&mut self, key: Key, modifiers: Modifiers) -> Vec<CanvasEvent> {
        self.state.focus.set(TILE, NUMBER, true);
        let event = Event::Key(KeyEvent::Pressed {
            key,
            modifiers,
            text: None,
            repeat: false,
            code: loom_ui_core::Code::Other,
        });
        let events = self.send(Some(event), Some(Point::new(700.0, 500.0)), Instant::now());
        self.send(
            Some(Event::Key(KeyEvent::Released {
                key,
                code: loom_ui_core::Code::Other,
            })),
            Some(Point::new(700.0, 500.0)),
            Instant::now(),
        );
        events
    }

    /// The step the number shows now.
    fn step(&self) -> f32 {
        self.values.position(TILE, NUMBER) * STEPS as f32
    }

    /// When a held button next steps. The canvas wakes no later than that.
    fn deadline(&self) -> Option<Instant> {
        let model = CanvasModel::new(&self.scene, &self.selected)
            .values(&self.values)
            .reduced_motion(self.reduced);
        let due = CanvasModel::step_button_due(&self.state);
        if let Some(due) = due {
            assert!(self.state.next_deadline(&model).is_some_and(|wake| wake <= due));
        }
        due
    }
}

/// The steps each event sets, in whole steps.
fn steps(events: &[CanvasEvent]) -> Vec<f32> {
    events
        .iter()
        .filter_map(|event| match *event {
            CanvasEvent::SetControl { position, .. } => Some(position * STEPS as f32),
            _ => None,
        })
        .collect()
}

/// How many gestures start and end in `events`.
fn gestures(events: &[CanvasEvent]) -> (usize, usize) {
    let count = |want: fn(&CanvasEvent) -> bool| events.iter().filter(|e| want(e)).count();
    (
        count(|e| matches!(e, CanvasEvent::GestureStart)),
        count(|e| matches!(e, CanvasEvent::GestureEnd)),
    )
}

/// A press on + steps one at once; held, it repeats after 400 ms, then
/// every 100 ms, and the whole hold is one gesture, so one undo step.
#[test]
fn a_press_steps_one_and_a_hold_repeats_as_one_gesture() {
    let start = Instant::now();
    let mut rig = Rig::at(4);
    let plus = rig.button(StepButton::Up);
    let mut events = rig.press(plus, start);
    assert_eq!(steps(&events), [5.0]);
    assert_eq!(rig.deadline(), Some(start + ARROW_WAIT));
    events.extend(rig.send(None, Some(plus), start + ARROW_WAIT - Duration::from_millis(1)));
    assert_eq!(rig.step(), 5.0, "not before the wait");
    let at = start + ARROW_WAIT;
    events.extend(rig.send(None, Some(plus), at));
    assert_eq!(rig.step(), 6.0);
    assert_eq!(rig.deadline(), Some(at + SCROLL_STEP));
    events.extend(rig.send(None, Some(plus), at + SCROLL_STEP));
    assert_eq!(rig.step(), 7.0);
    events.extend(rig.release(plus, at + SCROLL_STEP));
    assert_eq!(rig.deadline(), None, "the release stops it");
    assert_eq!(gestures(&events), (1, 1));
}

/// With reduced motion a held button still waits 400 ms, then steps every
/// 250 ms; − steps down.
#[test]
fn a_held_button_repeats_at_the_reduced_step() {
    let start = Instant::now();
    let mut rig = Rig::at(8);
    rig.reduced = true;
    let minus = rig.button(StepButton::Down);
    assert_eq!(steps(&rig.press(minus, start)), [7.0]);
    let at = start + ARROW_WAIT;
    rig.send(None, Some(minus), at);
    assert_eq!(rig.step(), 6.0);
    assert_eq!(rig.deadline(), Some(at + REDUCED_SCROLL_STEP));
    rig.send(None, Some(minus), at + SCROLL_STEP);
    assert_eq!(rig.step(), 6.0, "not at the full-motion step");
    rig.send(None, Some(minus), at + REDUCED_SCROLL_STEP);
    assert_eq!(rig.step(), 5.0);
}

/// A button at its end of the range takes no press: no gesture, no value.
/// A hold that reaches the end stops there.
#[test]
fn a_button_at_its_end_takes_no_press() {
    let start = Instant::now();
    let mut rig = Rig::at(STEPS);
    let plus = rig.button(StepButton::Up);
    let events = rig.press(plus, start);
    assert_eq!(steps(&events), Vec::<f32>::new());
    assert_eq!(gestures(&events), (0, 0));
    rig.release(plus, start);
    let mut rig = Rig::at(1);
    let minus = rig.button(StepButton::Down);
    assert_eq!(steps(&rig.press(minus, start)), [0.0]);
    assert_eq!(rig.deadline(), None, "nothing left to repeat");
    assert!(StepButton::Down.at_end(0.0) && !StepButton::Up.at_end(0.0));
}

/// A second quick press on a button is another step, never the reset a
/// double-click gives the rest of the box.
#[test]
fn a_second_press_is_another_step_not_a_reset() {
    let start = Instant::now();
    let mut rig = Rig::at(4);
    let plus = rig.button(StepButton::Up);
    let mut events = rig.press(plus, start);
    events.extend(rig.release(plus, start));
    let soon = start + Duration::from_millis(100);
    events.extend(rig.press(plus, soon));
    events.extend(rig.release(plus, soon));
    assert_eq!(steps(&events), [5.0, 6.0]);
    assert!(!events.iter().any(|e| matches!(e, CanvasEvent::ResetControl { .. })));
    assert_eq!(gestures(&events), (2, 2));
}

/// The spin button's keys: Page Up and Page Down step by 4, Home and End go
/// to the ends, and with the shortcut key Up and Down stand for the Page
/// keys and Left and Right for Home and End. The plain arrows step one, and
/// Shift adds no finer step on a whole number.
#[test]
fn the_spin_button_keys_page_and_go_to_the_ends() {
    let mut rig = Rig::at(8);
    // The shortcut key: Command on a Mac, Ctrl elsewhere.
    let logo = Modifiers {
        meta: true,
        ..Modifiers::NONE
    };
    let shortcut = if logo.shortcut() {
        logo
    } else {
        Modifiers {
            control: true,
            ..Modifiers::NONE
        }
    };
    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    for (key, modifiers, step) in [
        (Key::PageUp, Modifiers::NONE, 12.0),
        (Key::PageDown, Modifiers::NONE, 8.0),
        (Key::Up, shortcut, 12.0),
        (Key::Down, shortcut, 8.0),
        (Key::Up, Modifiers::NONE, 9.0),
        (Key::Up, shift, 10.0),
        (Key::Home, Modifiers::NONE, 0.0),
        (Key::End, Modifiers::NONE, 16.0),
        (Key::Left, shortcut, 0.0),
        (Key::Right, shortcut, 16.0),
        (Key::PageUp, Modifiers::NONE, 16.0),
    ] {
        rig.key(key, modifiers);
        assert_eq!(rig.step(), step, "{key:?} with {modifiers:?}");
    }
}
