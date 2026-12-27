use super::*;
use crate::faces::tests::one;
use kudelma_modules::clock::{CLOCK, QUANTISE};
use kudelma_modules::gate::{REPEATER, SHAPER};

const TEMPO: Tempo = Tempo {
    bpm: 120.0,
    quarters_per_bar: 4.0,
};

/// A module's node with its defaults, and then `params` set.
fn node(d: &'static ModuleDescriptor, params: &[(&str, f32)]) -> Node {
    let (controller, id) = one(d);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(name, value) in params {
        node.params[d.param_index(name).unwrap()] = value;
    }
    node
}

/// A gate of `heard` seconds was last, and gates come `between` apart.
fn asked(heard: f32, between: f32) -> Asked {
    Asked {
        state: LaneState {
            times: [heard, between],
            ..LaneState::default()
        },
        ..Asked::at_rest(TEMPO)
    }
}

/// The still face of `node`.
fn face_of(d: &'static ModuleDescriptor, node: &Node, asked: &Asked) -> FaceValue {
    value(d, d.face().unwrap().1, node, asked)
}

/// Which handles show.
fn shown(value: &FaceValue) -> Vec<bool> {
    value.handles.iter().map(|handle| handle.shown).collect()
}

/// The line names the module and its mode, then the settings; what it
/// measured is said apart.
#[test]
fn the_line_says_the_settings() {
    let burst = node(&REPEATER, &[("mode", 1.0), ("count", 64.0)]);
    let value = face_of(&REPEATER, &burst, &asked(0.084, 0.0));
    assert_eq!(
        value.line,
        "Repeater gates, Seconds time mode. 64 repeats, every 125 ms."
    );
    let face = REPEATER.face().unwrap().1;
    let measured = measured_words(face, &burst, &asked(0.084, 0.5));
    assert_eq!(
        measured,
        "The last gate in lasted 84.0 ms, and gates come 500 ms apart."
    );
}

/// Each mode shows the handles it uses, and Percent's only once there is a
/// time to take a share of.
#[test]
fn each_mode_shows_its_handles() {
    let show = |params: &[(&str, f32)], asked: Asked| shown(&face_of(&SHAPER, &node(&SHAPER, params), &asked));
    assert_eq!(show(&[], asked(0.1, 0.5)), [true, true, false]);
    assert_eq!(show(&[("length_mode", 3.0)], asked(0.1, 0.5)), [true, false, true]);
    assert_eq!(show(&[("length_mode", 3.0)], asked(0.1, 0.0)), [true, false, false]);
    let notes = [("length_mode", 1.0), ("delay_mode", 2.0)];
    assert_eq!(show(&notes, asked(0.1, 0.5)), [false; 3]);
    let repeater = |params: &[(&str, f32)]| shown(&face_of(&REPEATER, &node(&REPEATER, params), &asked(0.1, 0.5)));
    assert_eq!(repeater(&[]), [true]);
    assert_eq!(repeater(&[("time_mode", 1.0)]), [false]);
    assert_eq!(repeater(&[("time_mode", 2.0)]), [false]);
    assert_eq!(repeater(&[("mode", 1.0), ("count", 1.0)]), [false]);
}

/// A handle's track gives, at the handle's own place, its knob's position,
/// so a drag starts where the value is; the axis a drag holds stays.
#[test]
fn a_track_meets_its_handle() {
    let node = node(&SHAPER, &[("delay", 0.1), ("length", 0.19)]);
    let value = face_of(&SHAPER, &node, &asked(0.084, 0.0));
    for (handle, name) in [(0, "delay"), (1, "length")] {
        let index = SHAPER.param_index(name).unwrap();
        let track = &value.tracks[handle];
        let at = value.handles[handle].x * TRACK as f32;
        let (low, part) = (at.floor() as usize, at.fract());
        let position = track[low] + (track[low + 1] - track[low]) * part;
        let set = SHAPER.params[index].normalize(node.params[index]);
        assert!((position - set).abs() < 0.01, "{name}: {position} for {set}");
    }
    let held = Asked {
        held: Some(2.0),
        ..asked(0.084, 0.0)
    };
    let value = face_of(&SHAPER, &node, &held);
    assert!((value.handles[0].x - 0.05).abs() < 1e-6);
}

/// Both ends of a short gate stand apart, one over the other.
#[test]
fn two_ends_stand_apart() {
    let node = node(&SHAPER, &[("delay", 1.0), ("length", 0.001)]);
    let value = face_of(&SHAPER, &node, &asked(0.1, 0.0));
    assert!(value.handles[0].y > value.handles[1].y);
}

/// A state with `starts` gates gone out, and one sounding or not.
fn state(starts: u32, high: bool) -> LaneState {
    LaneState {
        starts,
        high,
        ..LaneState::default()
    }
}

/// A gate that came and went between two reads shows for a moment, and then
/// goes. One that began before the face was first read does not flash.
#[test]
fn a_short_gate_flashes() {
    let mut step = LaneStep::default();
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    assert!(!step.take(state(4, false), false, at(0)).high);
    assert!(step.take(state(5, false), false, at(30)).high);
    assert!(step.behind);
    assert!(step.take(state(5, false), false, at(60)).high);
    assert!(!step.take(state(5, false), false, at(200)).high);
    assert!(!step.behind);
    // Back at none: the module was reset.
    assert!(!step.take(state(0, false), false, at(230)).high);
}

/// With reduced motion what is white changes at most every 250 ms, and a
/// short gate is not lost.
#[test]
fn reduced_motion_steps() {
    let mut step = LaneStep::default();
    let start = Instant::now();
    let changes = (0..100_u32).filter(|&n| {
        let before = step.shown;
        // Gates 60 ms apart, read every 30 ms.
        let now = LaneState {
            place: n as f32,
            ..state(1 + n / 2, n % 2 == 0)
        };
        step.take(now, true, start + Duration::from_millis(u64::from(n) * 30)) != before
    });
    let changes = changes.count();
    assert!((2..=13).contains(&changes), "{changes} in 3 s");
    let last = start + Duration::from_secs(10);
    step.take(state(50, false), true, last);
    assert!(!step.shown.high);
    assert!(!step.behind);
}

/// The Clock's handles show where a cycle is wide enough to drag in, Width
/// on the middle of the row and Swing near its top. A cycle of a bar or more
/// has no swing.
#[test]
fn the_clocks_handles_need_room() {
    let clock = |note: f32| face_of(&CLOCK, &node(&CLOCK, &[("note", note)]), &Asked::at_rest(TEMPO));
    let eighths = clock(15.0);
    assert_eq!(shown(&eighths), [true, true]);
    assert_eq!([eighths.handles[0].y, eighths.handles[1].y], [0.5, ONE_ROW_TOP]);
    assert_eq!(shown(&clock(6.0)), [true, false], "1 bar");
    assert_eq!(shown(&clock(21.0)), [false, false], "1/32");
}

/// The Clock's line says how many pulses there are in how many bars, and its
/// live part which one plays.
#[test]
fn the_clock_says_its_pulses() {
    let clock = node(&CLOCK, &[("note", 15.0), ("swing", 0.62)]);
    let value = face_of(&CLOCK, &clock, &Asked::at_rest(TEMPO));
    assert_eq!(
        value.line,
        "Clock gates, 1/8 note length. 8 pulses in 1 bar. Width 50%, swing 62%."
    );
    let face = CLOCK.face().unwrap().1;
    let mut asked = Asked::at_rest(TEMPO);
    assert_eq!(measured_words(face, &clock, &asked), "Stopped.");
    // 1/8, and running.
    asked.state.mode = 1 + 2 * 15 + 1;
    asked.state.place = 0.51;
    assert_eq!(measured_words(face, &clock, &asked), "Pulse 5 of 8.");
}

/// Clock Quantise has no handle, and its picture shows now all the time.
#[test]
fn a_waiting_event_has_a_line_to_go_to() {
    let quantise = node(&QUANTISE, &[]);
    let mut asked = Asked::at_rest(TEMPO);
    asked.state = LaneState {
        place: 0.6,
        times: [0.4, 1.0],
        ..LaneState::default()
    };
    let face = QUANTISE.face().unwrap().1;
    let live = live(face, &quantise, &asked);
    assert_eq!(live.playhead, Some(0.65));
    assert_eq!(live.wait, Some([0.6, 0.75]));
    assert_eq!(live.lines.iter().position(|line| line.1), Some(3));
    assert_eq!(live.words, "Waiting, 0.4 bars to go");
    assert_eq!(live.now, None, "no gate sounds in this picture");
    assert!(face_of(&QUANTISE, &quantise, &asked).handles.is_empty());
}
