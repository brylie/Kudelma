//! Tests for a chain face's words (module-faces.md, The chain form).

use super::*;

/// Notes are named by their nearest semitone, with cents only past 5, and
/// with the true minus sign in the cents and in a low octave.
#[test]
fn notes_are_named_by_their_nearest_semitone() {
    assert_eq!(note_name(0), "C4");
    assert_eq!(note_name(700), "G4");
    assert_eq!(note_name(704), "G4");
    assert_eq!(note_name(712), "G4 +12¢");
    assert_eq!(note_name(-100), "B3");
    assert_eq!(note_name(1240), "C5 +40¢");
    assert_eq!(note_name(1260), "C#5 \u{2212}40¢");
    assert_eq!(note_name(-6000), "C\u{2212}1");
}

/// An empty register says so, and a module before its first step waits.
#[test]
fn an_empty_register_says_so() {
    let empty = ChainState {
        empty: true,
        ..ChainState::default()
    };
    let words = words(&empty, 1);
    assert_eq!(words.readout, "No scale notes in this range");
    assert!(words.picture.empty.is_some());
    let first = super::words(&ChainState::default(), 1);
    assert_eq!(first.readout, "Waiting for the first step");
    assert!(first.picture.empty.is_none());
    let mut waiting = ChainState {
        notes: 3,
        ..ChainState::default()
    };
    waiting.cents[..3].copy_from_slice(&[0, 200, 400]);
    let words = super::words(&waiting, 1);
    assert_eq!(words.readout, "Waiting for the first step");
    assert!(words.picture.arcs.is_empty());
}

/// Playing, the readout names the note now and its largest next-note
/// chances; the bright arcs are those chances, and a chance below 2% is
/// not drawn.
#[test]
fn playing_names_the_next_notes_by_chance() {
    let mut state = ChainState {
        notes: 4,
        now: Some(1),
        ..ChainState::default()
    };
    state.cents[..4].copy_from_slice(&[0, 200, 400, 700]);
    state.chances[..4].copy_from_slice(&[300, 150, 540, 10]);
    let words = words(&state, 4);
    assert_eq!(words.readout, "D4, next: E4 54%, C4 30%, D4 15% · voice 1 of 4");
    assert!(words.picture.dots[1].now);
    let bright: Vec<_> = words.picture.arcs.iter().filter(|a| a.bright).map(|a| a.to).collect();
    assert_eq!(bright, [0, 1, 2]);
    assert_eq!(words.picture.now_name.as_deref(), Some("D4"));
}

/// Learned moves are dim arcs by their share of the moves out of their
/// note, and the note heard has its ring only while learning.
#[test]
fn learned_moves_are_dim_arcs() {
    let mut state = ChainState {
        notes: 3,
        heard: Some(2),
        learning: true,
        ..ChainState::default()
    };
    state.cents[..3].copy_from_slice(&[0, 200, 400]);
    state.counts[0][1] = 3;
    state.counts[0][2] = 1;
    let words = words(&state, 1);
    let dim: Vec<_> = words
        .picture
        .arcs
        .iter()
        .filter(|a| !a.bright)
        .map(|a| (a.from, a.to, a.share))
        .collect();
    assert_eq!(dim, [(0, 1, 0.75), (0, 2, 0.25)]);
    assert!(words.picture.dots[2].heard);
    assert_eq!(words.picture.chip.as_deref(), Some("Learning"));
    state.learning = false;
    assert!(!super::words(&state, 1).picture.dots[2].heard);
}

/// A Melody Chain with its range set, and the value of its face.
fn ranged(lowest: f32, span: f32) -> FaceValue {
    use kudelma_modules::gate::MARKOV;
    let mut c = kudelma_core::create_engine(
        kudelma_modules::registry(),
        kudelma_core::EngineConfig::with_sample_rate(48_000.0),
    )
    .controller;
    let id = c.add_module(&MARKOV).unwrap();
    c.set(id, kudelma_core::param!(MARKOV, "lowest"), lowest).unwrap();
    c.set(id, kudelma_core::param!(MARKOV, "span"), span).unwrap();
    let mut state = ChainState {
        notes: 2,
        now: Some(1),
        ..ChainState::default()
    };
    state.cents[..2].copy_from_slice(&[0, 700]);
    node_value(MARKOV.face().unwrap().1, c.graph().node(id).unwrap(), &state, 1)
}

/// The keyboard's range as the face draws it.
fn strip(value: &FaceValue) -> ChainStrip {
    match &value.picture {
        FacePicture::Chain(picture) => picture.strip.clone().unwrap(),
        _ => panic!("no chain"),
    }
}

/// The keyboard shows the range from Lowest to the end of Span, and the key
/// of the note now. Each end has a handle with a stop on every key it can
/// take, and the words say the range.
#[test]
fn a_chains_keyboard_shows_its_range() {
    let value = ranged(-12.0, 24.0);
    // C1 is key 0, so C3 is key 24 and C5 key 48. G4 is key 43.
    assert_eq!(
        strip(&value),
        ChainStrip {
            range: [24, 48],
            now: Some(43),
        }
    );
    assert_eq!(value.handles, [strip_place(24), strip_place(48)]);
    assert_eq!(value.stops[0].len(), STRIP_KEYS);
    assert_eq!(
        value.stops[1].len(),
        STRIP_KEYS - 25,
        "from a semitone over Lowest to C7"
    );
    assert!(value.line.contains("Range C3 to C5."), "{}", value.line);
}

/// A range that ends past C7 keeps its handle at the keyboard's edge, with no
/// stops, so a drag starts from the value it has.
#[test]
fn a_range_past_the_keyboard_stands_at_its_edge() {
    let value = ranged(36.0, 48.0);
    assert_eq!(strip(&value).range, [72, 120]);
    assert!(value.handles[1].x > 1.0);
    assert!(value.stops[1].is_empty());
    assert_eq!(value.stops[0].len(), STRIP_KEYS);
}
