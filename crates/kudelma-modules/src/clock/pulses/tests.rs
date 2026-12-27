use super::super::{CLOCK, Clock, SWING_MIN};
use super::*;
use kudelma_core::testing::run_with_transport;
use kudelma_core::{Module, Tempo, TimeSignature, TransportSettings};

/// Frames a second, and at 60 BPM frames a quarter note.
const RATE_HZ: f32 = 960.0;

/// The Clock's parameters: a note length, a width, and a swing.
fn params(note: usize, width: f32, swing: f32) -> Vec<f32> {
    let mut params: Vec<f32> = CLOCK.params.iter().map(|p| p.default).collect();
    (params[RATE], params[WIDTH], params[SWING]) = (note as f32, width, swing);
    params
}

/// The picture at `params` in bars of `quarters_per_bar`.
fn at(params: &[f32], quarters_per_bar: f64, state: LaneState) -> LaneScene {
    scene(&LaneAsk {
        params,
        tempo: Tempo {
            bpm: 60.0,
            quarters_per_bar,
        },
        state,
    })
}

/// A Clock with `params`.
fn clock(params: &[f32]) -> Clock {
    let mut module = Clock::new(RATE_HZ);
    for (index, &value) in params.iter().enumerate() {
        module.set_param(index, value);
    }
    module
}

/// Plays `module` from bar 1 for `frames` frames in calls of `block`, and
/// gives its gate.
fn play(module: &mut Clock, signature: TimeSignature, frames: usize, block: usize) -> Vec<f32> {
    let settings = TransportSettings {
        tempo: 60.0,
        time_signature: signature,
        ..TransportSettings::default()
    };
    let transport = TransportInfo::new(RATE_HZ, settings, 0.0);
    let mut gate = Vec::new();
    while gate.len() < frames {
        let n = block.min(frames - gate.len());
        let mut outputs: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; n]);
        let mut slices: Vec<&mut [f32]> = outputs.iter_mut().map(Vec::as_mut_slice).collect();
        let now = transport.later(gate.len());
        run_with_transport(module, RATE_HZ, now, &[], &[], &mut slices, &[]);
        gate.extend_from_slice(&outputs[2]);
    }
    gate
}

/// The picture is as long as the pulses take to repeat.
#[test]
fn the_window_is_where_the_pulses_repeat() {
    for (note, bar, expected) in [
        ("1/8", 4.0, 1),
        ("4 bars", 4.0, 4),
        ("4 bars triplet", 4.0, 8),
        ("1/4 dotted", 4.0, 3),
        ("1/4 triplet", 4.0, 1),
        ("1/4", 3.5, 2),
        ("1/2 triplet", 0.25, 16),
    ] {
        let index = NOTE_LENGTHS.iter().position(|name| *name == note).unwrap();
        assert_eq!(bars(rate_beats(index, bar), bar), expected, "{note} in {bar} quarters");
    }
}

/// Every note length repeats inside the bars looked at, in every metre.
#[test]
fn every_length_repeats() {
    for numerator in 1..=32 {
        for denominator in [1, 2, 4, 8, 16] {
            let bar = TimeSignature::new(numerator, denominator).quarters_per_bar();
            for note in 0..NOTE_LENGTHS.len() {
                let beats = rate_beats(note, bar);
                let cycles = f64::from(bars(beats, bar)) * bar / beats;
                assert!(
                    (cycles - cycles.round()).abs() < 1e-6,
                    "{numerator}/{denominator}, {note}: {cycles}"
                );
            }
        }
    }
}

/// The boxes are the gates the module plays, at every note length, straight
/// and swung, in an even bar and an odd one.
#[test]
fn the_boxes_are_the_gates() {
    for signature in [TimeSignature::new(4, 4), TimeSignature::new(7, 8)] {
        let bar = signature.quarters_per_bar();
        for (note, name) in NOTE_LENGTHS.iter().enumerate() {
            for swing in [SWING_MIN, 0.62] {
                let params = params(note, 0.4, swing);
                let scene = at(&params, bar, LaneState::default());
                let frames = (scene.window * RATE_HZ).round() as usize;
                let gate = play(&mut clock(&params), signature, frames, 512);
                let edges = |rise: bool| -> Vec<usize> {
                    (0..frames)
                        .filter(|&i| {
                            let before = i > 0 && gate[i - 1] > 0.5;
                            (gate[i] > 0.5) == rise && before != rise
                        })
                        .collect()
                };
                let (rises, falls) = (edges(true), edges(false));
                let what = format!("{name} at {swing} in {bar}");
                assert_eq!(rises.len(), scene.boxes.len(), "{what}");
                for ((rise, fall), drawn) in rises.iter().zip(&falls).zip(&scene.boxes) {
                    // A frame is the most the two can be apart, and one more
                    // for the rounding.
                    let near = |frame: usize, place: f32| (frame as f32 - place * RATE_HZ).abs() <= 2.0;
                    assert!(near(*rise, drawn.from) && near(*fall, drawn.to), "{what}: {drawn:?}");
                }
            }
        }
    }
}

/// Bar lines stand where there is more than one bar.
#[test]
fn bar_lines_stand_between_bars() {
    let lines = |note| -> Vec<f32> {
        let scene = at(&params(note, 0.5, 0.5), 4.0, LaneState::default());
        scene.lines.iter().map(|line| line.at).collect()
    };
    assert!(lines(15).is_empty(), "1/8 has one bar");
    assert_eq!(lines(0), [0.0, 4.0, 8.0, 12.0, 16.0]);
}

/// A drag gives back the value its handle stands for, and Swing has none
/// where the cycles are not swung.
#[test]
fn a_handle_gives_its_value_back() {
    let params = params(15, 0.3, 0.62);
    let scene = at(&params, 4.0, LaneState::default());
    let ask = LaneAsk {
        params: &params,
        tempo: Tempo {
            bpm: 60.0,
            quarters_per_bar: 4.0,
        },
        state: LaneState::default(),
    };
    for (handle, value) in [(0, 0.3), (1, 0.62)] {
        let at = scene.handles[handle].unwrap();
        assert!((value_at(&ask, handle, at) - value).abs() < 1e-5);
    }
    let bar = at_bar();
    assert_eq!(bar.handles[1], None);
    assert_eq!(bar.words, "1 bar, Width 50%");
}

/// The picture of a cycle of one bar.
fn at_bar() -> LaneScene {
    at(&params(6, 0.5, 0.62), 4.0, LaneState::default())
}

/// The words say both values, after the note length where it has room.
#[test]
fn the_words_say_both_values() {
    let words = |note| at(&params(note, 0.5, 0.62), 4.0, LaneState::default()).words;
    assert_eq!(words(15), "1/8, Width 50%, Swing 62%");
    assert_eq!(words(13), "1/4 D, Width 50%, Swing 62%");
    assert_eq!(words(20), "Width 50%, Swing 62%", "no room for 1/16 T");
    let even = |note| at(&params(note, 0.5, 0.5), 4.0, LaneState::default()).words;
    assert_eq!(even(20), "1/16 triplet, Width 50%");
    assert_eq!(even(8), "1 bar triplet, Width 50%");
}

/// The state is where the transport is, the same at any block size, and
/// nothing after a reset.
#[test]
fn the_face_follows_the_transport() {
    let params = params(15, 0.5, 0.5);
    // Half way through the fifth of eight gates.
    let frames = (2.125 * RATE_HZ) as usize + 1;
    let states = [1, 77, 4_096].map(|block| {
        let mut module = clock(&params);
        play(&mut module, TimeSignature::new(4, 4), frames, block);
        let mut words = [0; LaneState::WORDS];
        module.readout(&mut words);
        let version = module.readout_version();
        module.reset();
        assert_ne!(module.readout_version(), version);
        (LaneState::read(&words), version)
    });
    assert_eq!(states[0], states[1]);
    assert_eq!(states[0], states[2]);
    let (state, _) = states[0];
    assert!(state.high);
    assert_eq!((state.starts, state.mode), (5, mode_of(15, true)));
    assert!((state.place - 2.125 / 4.0).abs() < 1e-6);
    let scene = at(&params, 4.0, state);
    assert_eq!(scene.now.unwrap().0, 4);
    assert_eq!(scene.measured, "Pulse 5 of 8.");
}

/// A picture with more pulses than any tile can show is one band.
#[test]
fn a_very_long_bar_is_one_band() {
    let scene = at(&params(23, 0.5, 0.5), 128.0, LaneState::default());
    assert_eq!(scene.boxes.len(), 1);
    assert_eq!(scene.settings[0], "1536 pulses in 1 bar.");
}

/// Where a cable moves the note length, the whole picture is at the one that
/// plays: its boxes, its handles, its words, and where now is.
#[test]
fn a_moved_note_length_is_the_one_drawn() {
    let set = params(12, 0.5, 0.5);
    let plays = LaneState {
        mode: mode_of(15, true),
        place: 0.6,
        ..LaneState::default()
    };
    let scene = at(&set, 4.0, plays);
    assert_eq!(scene.boxes.len(), 8, "1/8 and not 1/4");
    assert_eq!(scene.handles, [Some(0.25), Some(0.5)]);
    assert_eq!(scene.words, "1/8, Width 50%, Swing 50%");
    assert_eq!(scene.measured, "Pulse 5 of 8.");
}

/// A new note length shows while the transport stands still too.
#[test]
fn a_new_note_length_shows_while_stopped() {
    let stopped = TransportSettings {
        running: false,
        ..TransportSettings::default()
    };
    let mut module = clock(&params(15, 0.5, 0.5));
    let run = |module: &mut Clock| {
        let mut outputs: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; 960]);
        let mut slices: Vec<&mut [f32]> = outputs.iter_mut().map(Vec::as_mut_slice).collect();
        let transport = TransportInfo::new(RATE_HZ, stopped, 0.0);
        run_with_transport(module, RATE_HZ, transport, &[], &[], &mut slices, &[]);
    };
    run(&mut module);
    run(&mut module);
    let version = module.readout_version();
    module.set_param(RATE, 6.0);
    run(&mut module);
    run(&mut module);
    assert_ne!(module.readout_version(), version);
    let mut words = [0; LaneState::WORDS];
    module.readout(&mut words);
    assert_eq!(LaneState::read(&words).mode, mode_of(6, false));
}

/// A cable on Note: the module publishes the length it plays, so the picture
/// has one box for each gate that sounds, not one for each at the knob's.
#[test]
fn a_cable_on_note_moves_the_picture() {
    use kudelma_core::testing::run_assigned_with_context;
    use kudelma_core::{ProcessContext, TransportInfo};
    let set = params(12, 0.5, 0.5);
    let mut module = clock(&set);
    let settings = TransportSettings {
        tempo: 60.0,
        ..TransportSettings::default()
    };
    // One bar of 4/4, with the cable at 1/8 and the knob at 1/4.
    let bar = 4 * RATE_HZ as usize;
    let note = vec![15.0; bar];
    let mut outputs: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; bar]);
    let mut slices: Vec<&mut [f32]> = outputs.iter_mut().map(Vec::as_mut_slice).collect();
    let ctx = ProcessContext::new(RATE_HZ, bar, &[]).with_transport(TransportInfo::new(RATE_HZ, settings, 0.0));
    run_assigned_with_context(&mut module, &ctx, &[], &[], &mut slices, &[(RATE, &note)]);
    let mut words = [0; LaneState::WORDS];
    module.readout(&mut words);
    let rises = outputs[2].iter().fold((0, 0.0), |(count, last), &gate| {
        (count + usize::from(gate > 0.5 && last <= 0.5), gate)
    });
    assert_eq!(rises.0, 8);
    assert_eq!(at(&set, 4.0, LaneState::read(&words)).boxes.len(), rises.0);
}
