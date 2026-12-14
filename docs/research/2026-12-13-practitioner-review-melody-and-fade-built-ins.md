# Practitioner Review: Melody and Fade Built-ins

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-13, on the branch `claude/m3-generative-abstractions`, after #1160 merged.
- **Lens:** [Generative, voice by voice](2026-12-12-lens-generative-voice-by-voice.md).
- **Patches:** [scale-melody.ron](../../patch-library/patches/scale-melody.ron), [changing-melody.ron](../../patch-library/patches/changing-melody.ron), [fade.ron](../../patch-library/patches/fade.ron).

This review asks whether three new built-in sub-patches (Scale melody, Changing melody, and Fade) make the lens card's first steps quicker than the pilot found them. It answers only the card questions these built-ins touch. Do not update this snapshot after it merges; write a new one.

## Method

- Read each built-in's panel in the app, drawn with `loom-app <patch> --screenshot-window`, and its inside, drawn with `--screenshot`.
- Checked each example with `loom check`, rendered 20 s with `loom render`, and measured it with `loom analyze --max-peak 0.8913 --max-dc 0.001 --max-silence 10 --silence-below -60`.
- Rendered one hour of `changing-melody.ron` at 48 kHz for Q11, and measured it the same way.
- Read note choices from the behaviour tests in `crates/loom-modules/tests/melody_builtins.rs` and `fade_builtin.rs`, which route pitch and gates to the output.

**Limits.** The review uses the card's questions only. No reviewer speaks for a practitioner. Listening waits for Brylie: the melodies are plain sines through a short envelope.

## Summary

The first voice is now one tile and three cables, in key, in a range set in semitones. A seed on each panel gives a new line per run, and the line is saved in the patch. Fade starts the piece by itself and ends it from one button. The hour run neither falls silent nor clips. A fade turned round half way does not jump, and a reset repeats each melody's line, both checked by tests. Two limits remain: a fade is at most 10 s, and the range shows semitones, not note names.

| # | Question | Answer | Evidence |
|---|---|---|---|
| Q1 | Steps to a voice playing random notes in key in a narrow range | **Yes.** 4 steps | Insert Scale melody; cable `pitch` into the oscillator and `trigger` into an envelope; turn Span to the range. The patch scale keeps it in key with no cable. The test `scale_melody_follows_lowest_and_span_and_walks` checks Lowest 12, Span 6 gives notes from 0.1 to 0.15 only. |
| Q4 | A counter fades one voice out and the next in | **Not answered here** | A Counter's gate could cue each voice's Fade, but this review built no patch with several voices. |
| Q11 | The whole piece fades out from one control; an hour with no silence or stuck state | **Yes**, with the stuck check as a test, not a measure | Fade's button fades everything after it. One hour of `changing-melody.ron`: peak 0.5 (−6.02 dBFS), DC 0.000000, nothing over the ceiling, longest quiet 0.046 s (the gaps between notes). The command-line tool still cannot measure a stuck set of pitches (the pilot's finding); `changing_melody_repeats_then_drifts` shows the loop changes at Change 50%. |
| Q14 | Some choices change per note and others per run, from one seed, saved in the patch | **Yes, but** the seed is per built-in, not per patch | Each melody's Seed is on its panel and saved in the patch. Notes change on every clock; a new seed gives a new line (`scale_melody_plays_semitones_in_its_range` checks seeds 1 and 2 differ). A patch-level seed is still missing (the pilot's finding). |
| Q15 | A voice rests for long stretches | **Not answered here** | A chance gate into Fade's `cue` would rest a voice with a fade, not a cut, but this review built no such patch. |
| Q17 | A shared patch plays when it opens | **Yes** | Fade starts faded in, so `fade.ron` fades in when opened, with no trigger (`the_fade_fades_in_when_the_patch_opens`). A 20 s render of `fade.ron` peaks at 0.5 (−6.02 dBFS) at 4.05 s, the end of the fade in, and is quiet only for its first 0.402 s. The melody clocks follow the transport, which runs on load. |

## Stuck log

Sorted into the card's five kinds.

| Kind | What | Fixed here? |
|---|---|---|
| A default that fights the idiom | A Fade that starts silent looks broken in a shared patch. | **Yes.** Fade now starts faded in, so the patch fades in on load. |
| A default that fights the idiom | The first melody range was a value from −0.5 to 0.5, which a player cannot read as notes. | **Yes.** Lowest and Span are now in semitones (Pitch Constants inside). |
| A default that fights the idiom | Lowest reads "0.000 st", not "C4". A player thinks of the lowest note by name. | No. A note-name display for a pitch knob is a general widget question, not one built-in's. |
| A missing module | Ambient fades often last 30 s or more; Fade stops at 10 s, the Envelope's longest time. Slew also stops at 10 s. | No. Longer times change the Envelope's range, which is its own change. |

No unpatched input surprised, and no polyphony question came up: each built-in is one voice.

## What to look at next

- A note-name display on a pitch knob, for Lowest and every Pitch Constant.
- Fade times over 10 s.
- A challenge patch with several voices, each through its own Fade, for Q4 and Q15.
