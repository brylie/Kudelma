//! The size check over every built-in face: each is at least its kind's
//! minimum at 100% zoom, and each kind is counted, so a face that goes
//! missing shows (module-faces.md, The registry checks it).

use super::*;

/// Where [`every_built_in_face_is_at_least_its_minimum_size`] counts a kind
/// that stands on its ports' rows and has no panel size to check: a lamp
/// column, whose cells fit their rows, a fork, between its ports' labels, part
/// cells, beside their parts' rows, and a level curve, whose room the canvas
/// checks (module-faces.md, The lamp column, The fork form, The part cells, The
/// level curve in a port row).
fn port_row_kind(kind: kudelma_core::FaceKind) -> Option<usize> {
    match kind {
        kudelma_core::FaceKind::Lamps => Some(11),
        kudelma_core::FaceKind::Fork => Some(22),
        kudelma_core::FaceKind::Parts => Some(23),
        kudelma_core::FaceKind::LevelCurve => Some(27),
        _ => None,
    }
}

/// Every built-in face's area at 100% zoom is at least its kind's minimum
/// size, a number line's under its row of notes, and a taps face on its
/// own panel at least the size that shows its readouts, and a chain face
/// at least its own minimum, and a time trace at least its own, taller
/// with a lane (module-faces.md,
/// The registry checks it: the size check lives here, beside the style
/// definition; The taps face, open point 14).
#[test]
fn every_built_in_face_is_at_least_its_minimum_size() {
    let grid = kudelma_style::DARK.canvas.tile.grid;
    // A lamp cell fits the port row it stands on.
    const { assert!(kudelma_style::DARK.faces.lamp.cell <= kudelma_canvas::ROW) };
    // A key is wider than a cell, so the name "C#" fits inside it.
    const { assert!(kudelma_style::DARK.faces.keys.width >= kudelma_style::DARK.faces.lamp.cell) };
    // A part cell fits its part's two rows, as a pair of rows stands.
    const { assert!(kudelma_style::DARK.faces.parts.height <= 2.0 * kudelma_canvas::ROW) };
    let mut faces = [0; 34];
    for d in kudelma_modules::registry().iter() {
        let Some((index, face)) = d.face() else { continue };
        let widget = &d.panel.widgets[index];
        let (w, h) = d.widget_size(widget);
        if let Some(kind) = port_row_kind(face.kind) {
            faces[kind] += 1;
            continue;
        }
        let values: Vec<f32> = d.params.iter().map(|p| p.default).collect();
        let view = view(d, face, w, h, &values);
        let notes = f32::from(view.readout_rows) * kudelma_style::DARK.faces.readout_row;
        let ([width, height], kind) = match face.kind {
            kudelma_core::FaceKind::ResponseCurve if matches!(face.draws, kudelma_core::FaceDraw::Stems(_)) => {
                (kudelma_style::DARK.faces.min.stems, 0)
            }
            kudelma_core::FaceKind::ResponseCurve => (kudelma_style::DARK.faces.min.response_curve, 0),
            kudelma_core::FaceKind::Slice => (kudelma_style::DARK.faces.min.slice, 24),
            kudelma_core::FaceKind::Lane => (kudelma_style::DARK.faces.min.lane, 29),
            kudelma_core::FaceKind::NumberLine => (kudelma_style::DARK.faces.min.number_line, 1),
            kudelma_core::FaceKind::PhaseRing => {
                let two = matches!(
                    face.draws,
                    kudelma_core::FaceDraw::PhaseRing {
                        form: kudelma_core::RingForm::Two { .. }
                    }
                );
                let across = if two {
                    kudelma_style::DARK.faces.min.phase_ring_two
                } else {
                    kudelma_style::DARK.faces.min.phase_ring_one
                };
                ([across, across], 2)
            }
            kudelma_core::FaceKind::Taps if view.readout_rows > 0 => (kudelma_style::DARK.faces.min.taps_readouts, 3),
            kudelma_core::FaceKind::Taps => (kudelma_style::DARK.faces.min.taps, 3),
            kudelma_core::FaceKind::Chain => (kudelma_style::DARK.faces.min.chain, 4),
            kudelma_core::FaceKind::ChordKeys => (kudelma_style::DARK.faces.min.chord_keys, 21),
            kudelma_core::FaceKind::Body => (kudelma_style::DARK.faces.min.body, 5),
            kudelma_core::FaceKind::Contour => (kudelma_style::DARK.faces.min.contour, 6),
            kudelma_core::FaceKind::Bar => (kudelma_style::DARK.faces.min.bar, 7),
            kudelma_core::FaceKind::Waveform => (kudelma_style::DARK.faces.min.waveform, 8),
            kudelma_core::FaceKind::TimeTrace if face.time_trace().is_some_and(|t| t.has_lane()) => {
                (kudelma_style::DARK.faces.min.time_trace_lane, 9)
            }
            kudelma_core::FaceKind::TimeTrace => (kudelma_style::DARK.faces.min.time_trace, 9),
            kudelma_core::FaceKind::Transfer => (kudelma_style::DARK.faces.min.contour, 10),
            kudelma_core::FaceKind::ValueBars => (kudelma_style::DARK.faces.min.voices, 32),
            kudelma_core::FaceKind::Function => (kudelma_style::DARK.faces.min.waveform, 31),
            kudelma_core::FaceKind::Notes => (kudelma_style::DARK.faces.min.notes, 12),
            kudelma_core::FaceKind::StateSpace => ([kudelma_style::DARK.faces.min.state_space; 2], 13),
            kudelma_core::FaceKind::Voices => (kudelma_style::DARK.faces.min.voices, 14),
            kudelma_core::FaceKind::Fan => (kudelma_style::DARK.faces.min.fan, 15),
            kudelma_core::FaceKind::Splits => (kudelma_style::DARK.faces.min.splits, 16),
            kudelma_core::FaceKind::Rows => (kudelma_style::DARK.faces.min.rows, 17),
            kudelma_core::FaceKind::Split => (kudelma_style::DARK.faces.min.taps, 18),
            kudelma_core::FaceKind::Slopes => (kudelma_style::DARK.faces.min.taps, 19),
            kudelma_core::FaceKind::Sweep => (kudelma_style::DARK.faces.min.waveform, 20),
            kudelma_core::FaceKind::Blend => (kudelma_style::DARK.faces.min.waveform, 28),
            kudelma_core::FaceKind::Circle => (kudelma_style::DARK.faces.min.circle, 25),
            kudelma_core::FaceKind::Field => (kudelma_style::DARK.faces.min.field, 26),
            kudelma_core::FaceKind::Slides => (kudelma_style::DARK.faces.min.slides, 33),
            kudelma_core::FaceKind::Decay => (kudelma_style::DARK.faces.min.decay, 30),
            other => panic!("{}: no minimum for {other:?}", d.id),
        };
        let notes = if kind == 1 { notes } else { 0.0 };
        assert!(
            f32::from(w) * grid >= width && f32::from(h) * grid - notes >= height,
            "{}: {w} by {h} units",
            d.id
        );
        faces[kind] += 1;
    }
    check_face_counts(&faces);
    // The Simple Delay's face is 5 rows, so its readouts fit under its plot.
    // The Diffuser, the one signed face, has half the plot in each half, so
    // its face is a row taller, and a column wider for both its readouts. Each panel has its Quality list under the face (delay.md,
    // rule 11).
    for (id, size) in [(time::DELAY.id, (13, 11)), (time::ALLPASS.id, (12, 12))] {
        let d = kudelma_modules::registry().get(id).expect(id);
        assert_eq!((d.panel.width, d.panel.height), size, "{id}'s panel");
    }
}

/// A missing face must fail the test even if every remaining one fits.
fn check_face_counts(faces: &[usize; 34]) {
    assert_eq!(
        faces[0], 15,
        "Multimode Filter, Gentle Filter, Ladder, Biquad, Slope, Comb, Filter Bank, All-Pass Stage, EQ, Crossover, Spectrum, Formant, Resonant Body, Phaser, and Low-Pass Gate"
    );
    assert_eq!(
        faces[1], 12,
        "the number lines of module-faces.md's table, with Phase Wrap and Fold, Pitch Math, Pitch Quantiser, MIDI Controller, and Note Split; Clamp has its range"
    );
    assert_eq!(
        faces[3], 4,
        "the Delay, the Simple Delay, the Diffuser, and the Modulated Delay"
    );
    assert_eq!(faces[4], 1, "Melody Chain");
    assert_eq!(
        faces[5], 45,
        "Bars, Bells, Bowed String, Cymbal, Plucked String, Shaker, String Section plus eight mallets, twelve solo strings and eighteen wind players"
    );
    assert_eq!(
        faces[6], 21,
        "Envelope, Function Generator and nineteen percussion voices"
    );
    assert_eq!(faces[7], 4, "the Transport, the Counter, Clock Divide, and Phase Span");
    assert_eq!(
        faces[8], 7,
        "the LFO, Phase Mirror, the Oscillator, the Additive, Wavetable, Subharmonic, and Bit Reducer"
    );
    assert_eq!(
        faces[9], 9,
        "Compare, Slew, Sample and Hold, Random, Multiply, Clock to Phase, the Envelope Follower, the Slope Detector, and Memory"
    );
    assert_eq!(faces[10], 3, "the Dynamics, the Drive, and the Wave Shaper");
    assert_eq!(faces[18], 1, "the Ring Modulator");
    assert_eq!(faces[19], 1, "Noise");
    assert_eq!(faces[20], 1, "the Swept Sine");
    assert_eq!(faces[30], 1, "the Reverb");
    assert_eq!(faces[28], 1, "Crossfade");
    assert_eq!(
        faces[11], 10,
        "Step Select, the Selector, the Distributor, Shift Register, State Machine, Number to Bits, Bits to Number, Notes to Gates, Logic, and Voice Split"
    );
    assert_eq!(faces[24], 1, "Stutter");
    assert_eq!(faces[25], 1, "Quarter-Cycle Pair");
    assert_eq!(faces[26], 2, "Pan and Width");
    assert_eq!(faces[29], 4, "Repeater, Gate Shaper, the Clock, and Clock Quantise");
    assert_eq!(
        faces[12], 7,
        "Strum, Note Hold, Note Repeat, Note Variation, the Arpeggiator, Note Cycle, and Phrase Sequencer"
    );
    assert_eq!(
        faces[13], 8,
        "Attractor, Chaos Steps, Pendulum, Drifting Cells, the fractal, Bounce, Wandering Particle, and Fractal Noise"
    );
    assert_eq!(faces[14], 3, "Voice Merge, Voice Assigner, and MIDI Note");
    assert_eq!(faces[31], 1, "Function");
    assert_eq!(faces[32], 1, "Value Queue");
    assert_eq!(faces[33], 1, "Glide");
    assert_eq!(faces[15], 1, "Voice Spread");
    assert_eq!(faces[16], 1, "the Chaotic Source");
    assert_eq!(faces[17], 1, "Growing Pattern");
    assert_eq!(faces[21], 1, "Chord");
    assert_eq!(faces[22], 1, "Chance");
    assert_eq!(faces[23], 1, "Chord Parts");
    assert_eq!(faces[27], 1, "the Amplifier");
}
