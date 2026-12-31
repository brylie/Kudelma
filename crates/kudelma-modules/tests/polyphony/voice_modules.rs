//! Voice Merge, Voice Split, and Voice Assigner in a running engine.

use super::*;

/// A modulated `first` on Voice split moves its outputs on the sample. A gate
/// from Compare, high while a sine is above 0, raises `first` from 1 to 2, so
/// `out1` plays voice 2 while the gate is high. Join puts `out1` on the left
/// and the gate on the right, so the test compares them frame by frame.
#[test]
fn a_modulated_first_moves_the_split_outputs_on_the_sample() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let sine = c.add_module(&osc::OSCILLATOR).unwrap();
    let compare = c.add_module(&logic::COMPARE).unwrap();
    let join = c.add_module(&mix::JOIN).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(source, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        split,
        input!(voice::SPLIT, "in"),
    )
    .unwrap();
    c.connect_ports(sine, OSC_OUT, compare, input!(logic::COMPARE, "a"))
        .unwrap();
    // `first` spans 1 to 16, so a fifteenth of the way is one voice.
    c.assign(
        compare,
        output!(logic::COMPARE, "gate"),
        split,
        param!(voice::SPLIT, "first"),
        1.0 / 15.0,
    )
    .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), join, input!(mix::JOIN, "left"))
        .unwrap();
    c.connect_ports(
        compare,
        output!(logic::COMPARE, "gate"),
        join,
        input!(mix::JOIN, "right"),
    )
    .unwrap();
    c.connect_ports(join, output!(mix::JOIN, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..3 {
        parts.engine.process(&mut left, &mut right);
    }
    let mut edges = 0;
    for frame in 0..512 {
        let expected = if right[frame] > 0.5 { 0.02 } else { 0.01 };
        assert_eq!(left[frame], expected, "frame {frame}, gate {}", right[frame]);
        if frame > 0 && right[frame] != right[frame - 1] {
            edges += 1;
        }
    }
    assert!(edges >= 4, "the gate changes inside the block: {edges} edges");
}

/// A stereo bundle into Voice split gives stereo outputs: each output carries
/// both sides of its voice. Two sources with different values make the sides
/// differ, and Audio Out shows `out3`'s two sides.
#[test]
fn a_stereo_bundle_gives_stereo_split_outputs() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let left_source = c.add_module(&test_modules::VOICES).unwrap();
    let right_source = c.add_module(&test_modules::VOICES).unwrap();
    let join = c.add_module(&mix::JOIN).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(left_source, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(right_source, param!(test_modules::VOICES, "voices"), 8.0)
        .unwrap();
    c.set(right_source, param!(test_modules::VOICES, "value"), 0.5).unwrap();
    c.set(split, param!(voice::SPLIT, "first"), 2.0).unwrap();
    c.connect_ports(
        left_source,
        output!(test_modules::VOICES, "out"),
        join,
        input!(mix::JOIN, "left"),
    )
    .unwrap();
    c.connect_ports(
        right_source,
        output!(test_modules::VOICES, "out"),
        join,
        input!(mix::JOIN, "right"),
    )
    .unwrap();
    c.connect_ports(join, output!(mix::JOIN, "out"), split, input!(voice::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out3"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    for key in [output!(voice::SPLIT, "out1"), output!(voice::SPLIT, "out8")] {
        assert_eq!(
            c.last_report().width(c.output(split, key).unwrap()),
            Width { voices: 1, sides: 2 },
            "{key}"
        );
    }
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..3 {
        parts.engine.process(&mut left, &mut right);
    }
    // `out3` is voice 4: 0.03 above each source's value.
    assert_eq!(left, [0.01 + 0.03; 512]);
    assert_eq!(right, [0.5 + 0.03; 512]);
}

/// A bundle consumer reads the declared gate normal beyond a narrower cable.
/// Stereo control sides cannot widen a mono signal's merged output.
#[test]
fn merge_padding_and_stereo_width_come_from_the_signal_input() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let gates = c.add_module(&test_modules::VOICES).unwrap();
    let join = c.add_module(&mix::JOIN).unwrap();
    let merge = c.add_module(&voice::MERGE).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(source, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(gates, param!(test_modules::VOICES, "voices"), 2.0).unwrap();
    c.set(merge, param!(voice::MERGE, "mode"), 4.0).unwrap();
    c.connect_ports(
        gates,
        output!(test_modules::VOICES, "out"),
        join,
        input!(mix::JOIN, "left"),
    )
    .unwrap();
    c.connect_ports(
        gates,
        output!(test_modules::VOICES, "out"),
        join,
        input!(mix::JOIN, "right"),
    )
    .unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        merge,
        input!(voice::MERGE, "in"),
    )
    .unwrap();
    c.connect_ports(join, output!(mix::JOIN, "out"), merge, input!(voice::MERGE, "gate"))
        .unwrap();
    c.connect_ports(merge, output!(voice::MERGE, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(merge, output!(voice::MERGE, "out")).unwrap()),
        Width::MONO
    );
    assert_eq!(render(&mut parts), [0.04; 512]);
}

/// Removed voices forget gate history, so re-added normalled gates rise anew.
#[test]
fn merge_last_recognizes_readded_voices_after_count_edits() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let merge = c.add_module(&voice::MERGE).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(source, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(merge, param!(voice::MERGE, "mode"), 2.0).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        merge,
        input!(voice::MERGE, "in"),
    )
    .unwrap();
    c.connect_ports(merge, output!(voice::MERGE, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(render(&mut parts), [0.01; 512]);
    parts
        .controller
        .set(source, param!(test_modules::VOICES, "voices"), 4.0)
        .unwrap();
    assert_eq!(render(&mut parts), [0.01; 512]);
    parts
        .controller
        .set(source, param!(test_modules::VOICES, "voices"), 8.0)
        .unwrap();
    assert_eq!(render(&mut parts), [0.01 + 4.0 * 0.01; 512]);
}

/// Removing the chosen voice selects an active survivor; a still-valid choice stays held.
#[test]
fn merge_reselects_only_when_a_width_edit_removes_its_choice() {
    for mode in [3.0, 4.0] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let source = c.add_module(&midi::NOTE_IN).unwrap();
        let merge = c.add_module(&voice::MERGE).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        c.set(source, param!(midi::NOTE_IN, "voices"), 3.0).unwrap();
        c.set(source, param!(midi::NOTE_IN, "bend_range"), 24.0).unwrap();
        c.set(merge, param!(voice::MERGE, "mode"), mode).unwrap();
        c.connect_ports(
            source,
            output!(midi::NOTE_IN, "pitch"),
            merge,
            input!(voice::MERGE, "in"),
        )
        .unwrap();
        c.connect_ports(
            source,
            output!(midi::NOTE_IN, "gate"),
            merge,
            input!(voice::MERGE, "gate"),
        )
        .unwrap();
        c.connect_ports(merge, output!(voice::MERGE, "out"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
        c.commit().unwrap();
        render(&mut parts);
        for (channel, note) in [(0, 72), (1, 60), (2, 84)] {
            assert!(parts.midi.send(kudelma_core::MidiEvent::note_on(0, channel, note, 100)));
        }
        render(&mut parts);
        if mode == 4.0 {
            assert!(parts.midi.send(kudelma_core::MidiEvent::note_off(0, 1, 60)));
        } else {
            assert!(parts.midi.send(kudelma_core::MidiEvent::pitch_bend(0, 0, -8192)));
        }
        render(&mut parts);
        parts
            .controller
            .set(source, param!(midi::NOTE_IN, "voices"), 2.0)
            .unwrap();
        let expected = if mode == 4.0 {
            kudelma_core::signal::pitch::from_midi_note(72.0)
        } else {
            0.0
        };
        assert_eq!(render(&mut parts), [expected; 512], "mode {mode}");
    }
}

/// Retrigger on Voice merge: when a count edit removes the chosen voice and
/// another held voice takes over, `gate` is 0 for the first frame of the new
/// width and then high again. Legato stays high (#804).
#[test]
fn removing_the_chosen_voice_hands_off_in_retrigger() {
    for handoff in [0.0, 1.0] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let source = c.add_module(&test_modules::VOICES).unwrap();
        let merge = c.add_module(&voice::MERGE).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        c.set(source, param!(test_modules::VOICES, "voices"), 3.0).unwrap();
        c.set(merge, param!(voice::MERGE, "mode"), 4.0).unwrap();
        c.set(merge, param!(voice::MERGE, "retrigger"), handoff).unwrap();
        c.connect_ports(
            source,
            output!(test_modules::VOICES, "out"),
            merge,
            input!(voice::MERGE, "in"),
        )
        .unwrap();
        c.connect_ports(merge, output!(voice::MERGE, "gate"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
        c.commit().unwrap();
        // Every gate reads its normal of 1, so Highest holds voice 3.
        assert_eq!(render(&mut parts), [1.0; 512]);
        parts
            .controller
            .set(source, param!(test_modules::VOICES, "voices"), 2.0)
            .unwrap();
        let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
        parts.engine.process(&mut left, &mut right);
        let expected = if handoff == 1.0 { 0.0 } else { 1.0 };
        assert_eq!(left[0], expected, "handoff {handoff}");
        assert!(left[1..].iter().all(|v| *v == 1.0), "handoff {handoff}");
    }
}

/// Voice assigner with 8 input voices held, then its note inputs swapped for
/// 4-voice cables: the notes of input voices 5 to 8 end on the swap frame and
/// the others keep sounding. Its gate light is lit while a note is held. The
/// harness keeps one bundle width for a whole render, so this needs the
/// engine.
#[test]
fn voice_assigner_releases_the_input_voices_a_narrower_cable_drops() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let eight = c.add_module(&test_modules::VOICES).unwrap();
    c.set(eight, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(eight, param!(test_modules::VOICES, "value"), 1.0).unwrap();
    let four = c.add_module(&test_modules::VOICES).unwrap();
    c.set(four, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(four, param!(test_modules::VOICES, "value"), 1.0).unwrap();
    let assign = c.add_module(&voice::ASSIGN).unwrap();
    c.set(assign, param!(voice::ASSIGN, "voices"), 8.0).unwrap();
    c.set(assign, param!(voice::ASSIGN, "mode"), 0.0).unwrap();
    let merge = c.add_module(&voice::MERGE).unwrap();
    c.set(merge, param!(voice::MERGE, "mode"), 1.0).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(
        eight,
        output!(test_modules::VOICES, "out"),
        assign,
        input!(voice::ASSIGN, "pitch"),
    )
    .unwrap();
    c.connect_ports(
        eight,
        output!(test_modules::VOICES, "out"),
        assign,
        input!(voice::ASSIGN, "gate"),
    )
    .unwrap();
    c.connect_ports(
        assign,
        output!(voice::ASSIGN, "gate"),
        merge,
        input!(voice::MERGE, "in"),
    )
    .unwrap();
    c.connect_ports(merge, output!(voice::MERGE, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let light = display_index!(voice::ASSIGN, "gate");
    assert_eq!(parts.controller.display(assign, light), Some(0.0));
    // All 8 gates high: their average is 1.
    assert!(render(&mut parts).iter().all(|v| *v == 1.0));
    assert_eq!(parts.controller.display(assign, light), Some(1.0));
    let c = &mut parts.controller;
    c.connect_ports(
        four,
        output!(test_modules::VOICES, "out"),
        assign,
        input!(voice::ASSIGN, "pitch"),
    )
    .unwrap();
    c.connect_ports(
        four,
        output!(test_modules::VOICES, "out"),
        assign,
        input!(voice::ASSIGN, "gate"),
    )
    .unwrap();
    c.commit().unwrap();
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    parts.engine.process(&mut left, &mut right);
    // Input voices 5 to 8 end on the swap frame; 4 of 8 voices stay high.
    assert_eq!(left[0], 0.5);
    assert!(left.iter().all(|v| *v == 0.5));
}
