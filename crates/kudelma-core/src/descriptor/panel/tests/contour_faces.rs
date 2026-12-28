//! The registry's checks of a contour face: its title band, the settings it
//! says, and where its dots take their height (module-faces.md, The contour
//! form).

use super::*;

/// An empty contour, for the title band tests.
fn no_contour(_: &[f32]) -> crate::descriptor::Contour {
    crate::descriptor::Contour::new(1.0)
}

/// A contour face with a title band three units tall, and no handles.
pub(super) static BANDED: FaceSpec = FaceSpec {
    kind: FaceKind::Contour,
    handles: &[],
    shows: &[],
    reads: &["place"],
    mode: None,
    draws: FaceDraw::Contour(crate::descriptor::ContourDraw {
        contour: no_contour,
        parts: &[],
        says: &[],
        height: None,
        place: "place",
        band: 3,
        level: None,
        target: None,
    }),
};

/// A control may stand in a contour face's title band, and nowhere else on
/// a face: below the band, half out of it, or on a face with no band, the
/// registry refuses it (module-faces.md, The contour form).
#[test]
fn a_control_stands_on_a_face_only_in_its_title_band() {
    static PLACE: [DisplaySpec; 1] = [DisplaySpec {
        name: "place",
        label: "Place",
        description: "Where the contour is.",
        kind: DisplayKind::Level,
        range: DisplayRange::UNIT,
        text: None,
    }];
    let check = |widgets: &'static [Widget]| {
        ModuleDescriptor {
            params: &[GAIN, CUTOFF],
            panel: Panel::new(15, 9, widgets),
            displays: &PLACE,
            ..NAMED
        }
        .check_panel()
    };
    static IN_BAND: [Widget; 3] = [
        Widget::knob(0, 0, "gain"),
        Widget::face(0, 0, 15, 6, &BANDED),
        Widget::knob(12, 0, "cutoff"),
    ];
    assert_eq!(check(&IN_BAND), Ok(()));
    // Refused, by the overlap or by the reading order, naming the control.
    let refused = |widgets: &'static [Widget]| {
        let error = check(widgets).unwrap_err();
        assert!(
            error.contains("overlaps `face`") || error.contains("control `gain` sits above or beside the face"),
            "{error}"
        );
    };
    static BELOW: [Widget; 2] = [Widget::face(0, 0, 15, 6, &BANDED), Widget::knob(0, 3, "gain")];
    refused(&BELOW);
    static ACROSS: [Widget; 2] = [Widget::face(0, 0, 15, 6, &BANDED), Widget::knob(0, 1, "gain")];
    refused(&ACROSS);
    static NO_BAND: [Widget; 3] = [
        Widget::face(0, 0, 15, 6, &FACE),
        Widget::knob(0, 0, "gain"),
        Widget::knob(3, 6, "cutoff"),
    ];
    refused(&NO_BAND);
}

/// A contour face says only settings its module has, and takes a dot's height
/// only from a voice value that it reads beside its place, on a shape that
/// falls to an input (module-faces.md, The contour form, A rise and a fall).
#[test]
fn a_contour_face_says_and_reads_what_its_module_has() {
    /// A display value of `kind`.
    const fn value(name: &'static str, kind: DisplayKind) -> DisplaySpec {
        DisplaySpec {
            name,
            label: name,
            description: "A test value.",
            kind,
            range: DisplayRange::UNIT,
            text: None,
        }
    }
    static VALUES: [DisplaySpec; 4] = [
        value("place", DisplayKind::Voices),
        value("height", DisplayKind::Voices),
        value("rest", DisplayKind::Level),
        value("one", DisplayKind::Level),
    ];
    let check = |says, height, target, reads| {
        let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
            reads,
            draws: FaceDraw::Contour(crate::descriptor::ContourDraw {
                contour: no_contour,
                parts: &[],
                says,
                height,
                place: "place",
                band: 3,
                level: None,
                target,
            }),
            ..BANDED
        }));
        let widgets: &'static [Widget] = Box::leak(Box::new([
            Widget::knob(0, 0, "gain"),
            Widget::face(0, 0, 15, 6, face),
            Widget::knob(12, 0, "cutoff"),
        ]));
        ModuleDescriptor {
            params: &[GAIN, CUTOFF],
            panel: Panel::new(15, 9, widgets),
            displays: &VALUES,
            ..NAMED
        }
        .check_panel()
    };
    let rest = Some("rest");
    let all: &[&str] = &["place", "rest", "height", "one"];
    assert_eq!(check(&["gain"], Some("height"), rest, all), Ok(()));
    let error = check(&["nothing"], None, None, all).unwrap_err();
    assert!(error.contains("says `nothing`"), "{error}");
    for (height, target, reads) in [
        ("one", rest, all),
        ("height", None, all),
        ("height", rest, &["place", "rest"]),
        ("nothing", rest, all),
    ] {
        let error = check(&[], Some(height), target, reads).unwrap_err();
        assert!(error.contains("must be a voice value"), "{height}: {error}");
    }
}
