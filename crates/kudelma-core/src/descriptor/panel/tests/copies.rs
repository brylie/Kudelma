//! The registry's checks of a panel that shows more once an amount rises: a
//! condition on an amount, and the copies strip (panels.md, An amount as a
//! condition; module-faces.md, The copies strip).

use super::contour_faces::BANDED;
use super::*;

/// A control and a display that wait for an amount show while it is above its
/// lowest value, on a panel that then has their rows; and the registry turns
/// down a condition on a choice, or on nothing (panels.md, An amount as a
/// condition).
#[test]
fn a_widget_can_wait_for_an_amount() {
    const COUNT: ParamSpec = param("count", 1.0, 8.0, 1.0, "");
    const VIEW: ParamSpec = param("view", 0.0, 1.0, 0.0, "").integer().choices(&["Off", "On"]);
    const fn waits(on: &'static str) -> [ParamSpec; 3] {
        [COUNT, VIEW, param("width", 0.0, 1.0, 0.0, "").shown_above_min(on)]
    }
    static GOOD: [ParamSpec; 3] = waits("count");
    static NOTHING: [ParamSpec; 3] = waits("nothing");
    static A_CHOICE: [ParamSpec; 3] = waits("view");
    static AND_ANOTHER: [ParamSpec; 3] = [COUNT, VIEW, waits("count")[2].or_when("view", &[1])];
    static WIDGETS: [Widget; 3] = [
        Widget::knob(0, 0, "count"),
        Widget::toggle(3, 0, "view"),
        Widget::knob(0, 3, "width"),
    ];
    let descriptor = |params| ModuleDescriptor {
        params,
        panel: Panel::new(6, 6, &WIDGETS),
        ..NAMED
    };
    let good = descriptor(&GOOD);
    assert!(good.check_panel().is_ok());
    for bad in [&NOTHING, &A_CHOICE, &AND_ANOTHER] {
        assert!(descriptor(bad).check_panel().unwrap_err().contains("shown when"));
    }
    for (count, shown, size) in [(1.0, false, (6, 3)), (1.01, true, (6, 6)), (8.0, true, (6, 6))] {
        let values = [count, 0.0, 0.0];
        assert_eq!(good.is_shown(2, &values), shown, "{count}");
        assert_eq!(good.is_widget_shown(&WIDGETS[2], &values), shown, "{count}");
        assert_eq!(good.panel_size(&values), size, "{count}");
    }
}

/// A display waits for an amount by a check of its own: it may name an amount,
/// and the registry turns down a choice and a parameter that is not there
/// (panels.md, An amount as a condition).
#[test]
fn a_display_can_wait_for_an_amount() {
    static PARAMS: [ParamSpec; 2] = [
        param("count", 1.0, 8.0, 1.0, ""),
        param("view", 0.0, 1.0, 0.0, "").integer().choices(&["Off", "On"]),
    ];
    const fn waits(on: &'static str) -> [Widget; 3] {
        [
            Widget::knob(0, 0, "count"),
            Widget::toggle(3, 0, "view"),
            Widget::meter(6, 0, "place").shown_above_min(on),
        ]
    }
    static GOOD: [Widget; 3] = waits("count");
    static A_CHOICE: [Widget; 3] = waits("view");
    static NOTHING: [Widget; 3] = waits("nothing");
    let descriptor = |widgets: &'static [Widget]| ModuleDescriptor {
        params: &PARAMS,
        panel: Panel::new(12, 6, widgets),
        displays: &[DisplaySpec {
            name: "place",
            label: "Place",
            description: "Where the contour is.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        }],
        ..NAMED
    };
    let good = descriptor(&GOOD);
    assert_eq!(good.check_panel(), Ok(()));
    assert!(!good.is_widget_shown(&GOOD[2], &[1.0, 0.0]));
    assert!(good.is_widget_shown(&GOOD[2], &[1.01, 0.0]));
    for (refused, why) in [(&A_CHOICE, "only an amount"), (&NOTHING, "does not have")] {
        let problem = descriptor(refused).check_panel().unwrap_err();
        assert!(problem.contains(why), "{problem}");
    }
}

/// A copies strip stands among the controls, after the module's own face, once
/// (module-faces.md, The copies strip).
#[test]
fn a_copies_strip_stands_beside_one_face() {
    static STRIP: FaceSpec = FaceSpec {
        kind: FaceKind::Copies,
        handles: &[],
        shows: &[],
        reads: &[],
        mode: None,
        draws: FaceDraw::Copies(crate::CopiesDraw {
            cloud: |_| crate::CopiesCloud::default(),
            follows: &["gain"],
            ripples: |_| 0.0,
            ripples_follow: ["gain", "cutoff"],
        }),
    };
    let check = |widgets: &'static [Widget]| {
        ModuleDescriptor {
            params: &[GAIN, CUTOFF],
            panel: Panel::new(15, 14, widgets),
            displays: &[DisplaySpec {
                name: "place",
                label: "Place",
                description: "Where the contour is.",
                kind: DisplayKind::Level,
                range: DisplayRange::UNIT,
                text: None,
            }],
            ..NAMED
        }
        .check_panel()
    };
    static GOOD: [Widget; 4] = [
        Widget::face(0, 0, 15, 6, &BANDED),
        Widget::knob(0, 6, "gain"),
        Widget::face(0, 9, 15, 2, &STRIP),
        Widget::knob(0, 11, "cutoff"),
    ];
    assert_eq!(check(&GOOD), Ok(()));
    static FIRST: [Widget; 2] = [Widget::face(0, 0, 15, 2, &STRIP), Widget::face(0, 2, 15, 6, &BANDED)];
    static TWICE: [Widget; 2] = [Widget::face(0, 0, 15, 2, &STRIP), Widget::face(0, 2, 15, 2, &STRIP)];
    for refused in [&FIRST, &TWICE] {
        assert!(check(refused).unwrap_err().contains("one copies strip after it"));
    }
}
