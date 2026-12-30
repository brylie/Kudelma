//! Registry checks for a bar face that counts steps (module-faces.md,
//! Counting steps), and for a waveform face's row (The Waveform face).

use crate::descriptor::fixtures::*;
use crate::descriptor::*;

/// The step display a count reads, counted from 1.
static STEP: [DisplaySpec; 1] = [DisplaySpec {
    name: "step",
    label: "Step",
    description: "The step now, from 1.",
    kind: DisplayKind::Level,
    range: DisplayRange {
        min: 1.0,
        max: 64.0,
        unit: "",
        format: crate::DisplayFormat::Number { decimals: 0 },
    },
    text: None,
}];

/// A whole-number count from 1, and a free number.
static COUNTS: [ParamSpec; 2] = [param("steps", 1.0, 64.0, 4.0, "").integer(), GAIN];

/// A bar face that counts by `steps` and reads `reads`.
const fn face(reads: &'static [&'static str], steps: &'static str) -> FaceSpec {
    FaceSpec {
        kind: FaceKind::Bar,
        handles: &[],
        shows: &[],
        reads,
        mode: None,
        draws: FaceDraw::Bar(BarDraw::Steps {
            step: "step",
            steps,
            fires: None,
        }),
    }
}

/// Checks a module with this face across a 12 by 4 panel.
fn check(face: &'static FaceSpec) -> Result<(), String> {
    let widgets: &'static [Widget] = Box::leak(Box::new([Widget::face(0, 0, 12, 4, face)]));
    ModuleDescriptor {
        displays: &STEP,
        params: &COUNTS,
        panel: Panel::new(12, 4, widgets),
        ..NAMED
    }
    .check_panel()
}

/// A count that reads its step and counts by a whole number passes; one
/// that does not read its step, or counts by a free number, is refused.
#[test]
fn a_bar_of_steps_reads_its_step_and_counts_by_a_whole_number() {
    static GOOD: FaceSpec = face(&["step"], "steps");
    static BLIND: FaceSpec = face(&[], "steps");
    static FREE: FaceSpec = face(&["step"], "gain");
    assert_eq!(check(&GOOD), Ok(()));
    let error = check(&BLIND).unwrap_err();
    assert!(error.contains("so it must read it"), "{error}");
    let error = check(&FREE).unwrap_err();
    assert!(error.contains("a whole number from 1"), "{error}");
}

/// A waveform face with those `words`, at the left of its row or not.
const fn wave(words: Option<PanelText>, words_left: bool) -> FaceSpec {
    FaceSpec {
        kind: FaceKind::Waveform,
        handles: &[],
        shows: &[],
        reads: &[],
        mode: None,
        draws: FaceDraw::Waveform(WaveformDraw {
            wave: crate::WaveCycle::Params(|_, _, _| 0.0),
            start: |_| 0.0,
            range: [-1.0, 1.0],
            phase: None,
            out: None,
            notes: None,
            row: |_| true,
            words,
            words_left,
            under: None,
            note: None,
            place: None,
            said: &[],
            copies: None,
            capture: None,
            stack: None,
        }),
    }
}

/// A module's own words at the left of the row need the words, and nothing
/// else at the left.
#[test]
fn a_waveforms_row_needs_its_words() {
    static GOOD: FaceSpec = wave(Some(|_| String::new()), true);
    static RIGHT: FaceSpec = wave(Some(|_| String::new()), false);
    static EMPTY: FaceSpec = wave(None, true);
    assert_eq!(check(&GOOD), Ok(()));
    assert_eq!(check(&RIGHT), Ok(()));
    let error = check(&EMPTY).unwrap_err();
    assert!(error.contains("a waveform face's row"), "{error}");
}

/// A cycle of zeros, for a wave the registry only looks at.
fn flat(_: &[f32], _: &crate::Pattern, steps: usize) -> Vec<f32> {
    vec![0.0; steps + 1]
}

/// Checks a waveform face drawn from slot `slot` in `steps` steps, with a
/// dot on `phase`, on a module with one slot of notes, "table", and one
/// pattern slot, "bars".
fn check_drawn(slot: &'static str, steps: usize, phase: Option<&'static str>) -> Result<(), String> {
    const fn data(name: &'static str, kind: DataKind) -> DataSlotSpec {
        DataSlotSpec {
            name,
            label: name,
            description: "A test slot.",
            kind,
            saved: true,
            default: DataDefault::Empty,
            shown_when: None,
        }
    }
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::Waveform,
        handles: &[],
        shows: &[],
        reads: &["step"],
        mode: None,
        draws: FaceDraw::Waveform(crate::WaveformDraw {
            wave: crate::WaveCycle::Drawn(crate::DrawnCycle {
                slot,
                steps,
                cycle: flat,
            }),
            start: |_| 0.0,
            range: [-1.0, 1.0],
            phase,
            out: None,
            notes: None,
            row: |_| false,
            words: None,
            words_left: false,
            under: None,
            note: None,
            place: None,
            said: &[],
            copies: None,
            capture: None,
            stack: None,
        }),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([Widget::face(0, 0, 12, 4, face)]));
    ModuleDescriptor {
        displays: &STEP,
        data: Box::leak(Box::new([
            data("table", DataKind::Notes),
            data(
                "bars",
                DataKind::Pattern(PatternSpec {
                    lanes: &[LaneKind::Values],
                    steps: 16,
                    attributes: false,
                }),
            ),
        ])),
        panel: Panel::new(12, 4, widgets),
        ..NAMED
    }
    .check_panel()
}

/// A drawn wave needs a pattern slot, at least one step, and no dot, since
/// nothing says its height at one phase.
#[test]
fn a_drawn_wave_needs_a_pattern_a_step_and_no_dot() {
    assert_eq!(check_drawn("bars", 8, None), Ok(()));
    for (slot, steps, phase) in [
        ("table", 8, None),
        ("nowhere", 8, None),
        ("bars", 0, None),
        ("bars", 8, Some("step")),
    ] {
        let result = check_drawn(slot, steps, phase);
        assert!(
            result.as_ref().is_err_and(|e| e.contains("a waveform face draws")),
            "{slot}: {result:?}"
        );
    }
}

/// A count of pulses lets a whole number from 0 through: a number from 1
/// has no first pulse. The row has no handles, since it always fills the
/// face.
#[test]
fn a_bar_of_pulses_lets_a_number_from_0_through_and_has_no_handles() {
    static PULSES: [ParamSpec; 3] = [
        param("steps", 1.0, 64.0, 4.0, "").integer(),
        param("offset", 0.0, 63.0, 0.0, "").integer(),
        param("late", 1.0, 64.0, 1.0, "").integer(),
    ];
    /// A face that lets `fires` through, with `handles`.
    const fn pulses(fires: &'static str, handles: &'static [Handle]) -> FaceSpec {
        FaceSpec {
            handles,
            draws: FaceDraw::Bar(BarDraw::Steps {
                step: "step",
                steps: "steps",
                fires: Some(fires),
            }),
            ..face(&["step"], "steps")
        }
    }
    static GOOD: FaceSpec = pulses("offset", &[]);
    static FROM_ONE: FaceSpec = pulses("late", &[]);
    static HELD: FaceSpec = pulses("offset", &[Handle::along("steps")]);
    let check = |face: &'static FaceSpec| {
        let widgets: &'static [Widget] = Box::leak(Box::new([
            Widget::face(0, 0, 12, 4, face),
            Widget::number(0, 4, "steps").wide(4),
            Widget::number(4, 4, "offset").wide(4),
            Widget::number(8, 4, "late").wide(4),
        ]));
        ModuleDescriptor {
            displays: &STEP,
            params: &PULSES,
            panel: Panel::new(12, 7, widgets),
            ..NAMED
        }
        .check_panel()
    };
    assert_eq!(check(&GOOD), Ok(()));
    let error = check(&FROM_ONE).unwrap_err();
    assert!(error.contains("a whole number from 0"), "{error}");
    let error = check(&HELD).unwrap_err();
    assert!(error.contains("a bar face has no handles"), "{error}");
}

/// A stack of waves reads a wavetable slot, is placed by a parameter from 0
/// to 1, and has no handle (module-faces.md, A
/// table's waves).
#[test]
fn a_stack_of_waves_has_a_table_and_no_handle() {
    static PLACES: [ParamSpec; 2] = [
        param("position", 0.0, 1.0, 0.0, ""),
        param("tune", -12.0, 12.0, 0.0, ""),
    ];
    static TABLES: [DataSlotSpec; 1] = [DataSlotSpec {
        name: "table",
        label: "Table",
        description: "The table.",
        kind: DataKind::Buffer(BufferSpec {
            channels: 1,
            max_seconds: 1.0,
            frame_length: Some(crate::WAVETABLE_FRAME),
            wavetable: true,
            files: false,
        }),
        saved: true,
        default: DataDefault::Builtin(crate::Builtin::Basic),
        shown_when: None,
    }];
    /// A face that stacks `table` at `position`, with `handles`.
    const fn stack(table: &'static str, position: &'static str, handles: &'static [Handle]) -> FaceSpec {
        FaceSpec {
            kind: FaceKind::Waveform,
            handles,
            shows: &[],
            reads: &[],
            mode: None,
            draws: FaceDraw::Waveform(WaveformDraw {
                wave: crate::WaveCycle::Params(|_, _, _| 0.0),
                start: |_| 0.0,
                range: [-1.0, 1.0],
                phase: None,
                out: None,
                notes: None,
                row: |_| true,
                words: None,
                words_left: false,
                under: None,
                note: None,
                place: None,
                said: &[],
                copies: None,
                capture: None,
                stack: Some(WaveStack { table, position }),
            }),
        }
    }
    static GOOD: FaceSpec = stack("table", "position", &[]);
    static NO_TABLE: FaceSpec = stack("curve", "position", &[]);
    static NO_PLACE: FaceSpec = stack("table", "tune", &[]);
    static HANDLE: FaceSpec = stack("table", "position", &[Handle::along("position")]);
    let check = |face: &'static FaceSpec| {
        let widgets: &'static [Widget] = Box::leak(Box::new([
            Widget::face(0, 0, 12, 7, face),
            Widget::knob(0, 7, "position"),
            Widget::knob(3, 7, "tune"),
        ]));
        ModuleDescriptor {
            params: &PLACES,
            data: &TABLES,
            panel: Panel::new(12, 10, widgets),
            ..NAMED
        }
        .check_panel()
    };
    assert_eq!(check(&GOOD), Ok(()));
    for (face, why) in [
        (&NO_TABLE, "no such wavetable slot"),
        (&NO_PLACE, "no such parameter from 0 to 1"),
        (&HANDLE, "has no handles"),
    ] {
        let error = check(face).unwrap_err();
        assert!(error.contains(why), "{error}");
    }
}
