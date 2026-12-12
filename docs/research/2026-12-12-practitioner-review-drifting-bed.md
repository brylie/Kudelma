# Practitioner Review, Challenge 1: A Slowly Drifting Generative Bed

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on `main` after #1136 merged.
- **Lens:** [Generative, voice by voice](2026-12-12-lens-generative-voice-by-voice.md).
- **Patch:** [drifting-bed.ron](../../examples/patches/drifting-bed.ron).

This is the first challenge patch of the practitioner review pilot, built by hand. It tests whether the lens card's questions can be answered from a real build, and what our modules make easy or hard for this practice. It describes the technique only. Do not update this snapshot later; write a new one.

## Method

- Built one patch from the card's techniques: a self-modulating heartbeat, one chord lane feeding a pad, an arpeggio, and a bass, a drone on the scale root, chance rests, counter sections, and one reverb. 38 modules, 47 cables.
- Checked it with `loom check`, and rendered and measured it with `loom render` and `loom analyze`.
- Read the control signals (chord choice, rest and fade gates, bass pitch) by routing each to the output in a copy of the patch and rendering at 1 kHz.
- Rendered one hour at 48 kHz for Q11, and scanned it in 100 ms windows for silence.

**Limits.**

- No live run (step 4) and no teaching check (step 5): those come later. Canvas questions (L3) are not answered.
- Nobody listened to the render. Q10's listening part waits for Brylie.
- The stuck-pitch check reads the chord's first voice only. It shows when the chord changes, not what it sounds like.

## Summary

The practice fits LoomDSP well where it matters most: one chord cable feeds every voice, the scale is shared with no cables, feedback loops just work, and the hour run neither falls silent nor gets stuck. Three things cost extra modules or cannot be done: no patch-level seed, no send on a mixer, and no rate input on the modules a practitioner reaches for first to build a self-changing clock.

| # | Question | Answer | Evidence |
|---|---|---|---|
| Q1 | Steps to random notes in key from a prepared start | Yes, but | 5 modules (transport, Random, Quantiser, oscillator, amplifier) plus Scale and Tuning to pick a scale. There is no prepared start with a mixer and reverb. |
| Q2 | One chord source, several roles | Yes | One Chord cable feeds the pad, the Arpeggiator, and Voice Merge in Lowest mode for the bass. No second sequencer. |
| Q3 | Quantiser and chords share one scale | Yes | Chord roots written as scale steps (`Degree(n)`) and the Quantiser both follow the patch scale by default. No cables. |
| Q4 | Counter fades voices in and out, resets itself | Yes, but | Counter, Memory (Toggle), Slew, Amplifier: 4 modules per section voice. The counter wraps by itself. There is no fade module. |
| Q7 | A drone from the first second | Yes | Scale and Tuning's Root output, two octaves down. It follows the scale. |
| Q10 | Shared reverb, a send per voice | Yes, but | One Reverb on the stereo sum, with Mix. No mixer has sends, so each voice cannot set its own amount (MT-MIX-04, an Idea). The listening part waits for Brylie. |
| Q11 | Fade out, and an hour unattended | Yes | Hour render: peak -2.07 dBFS, no clipping, DC under 0.001, largest step 0.069, no stretch of 10 s below -60 dBFS. The chord changed 123 times; the longest hold was 116 s, under 32 bars (128 s at 60 BPM). One control fades the whole piece only through an added amplifier. |
| Q13 | A self-modulating clock | Yes, but | A Phase Generator at octave -10 (0.26 Hz), its pitch set by a Random its own Phase Trigger draws. `loom check` inserts the one-sample delay. The LFO has no rate input, and the Envelope and Function Generator have no time inputs, so this is the only way, and setting a clock rate as a pitch is surprising. |
| Q14 | A new variation per run from one seed | No | 6 seeds in 6 modules (3 Random, 2 Chance, the Arpeggiator). A new run means editing each one. Issue #509 (a patch-level seed) covers it. |
| Q15 | Chance rests a whole voice; chance chord changes | Yes, but | Rests: Clock Divider, Chance, Memory (Set/Reset), Slew: Chance has no latch. Chord changes by chance: Chance into Random into Chord Select. |
| Q17 | Plays on open | Yes | The transport runs by default, so the patch plays when opened and when rendered. |

Q5, Q6, Q8, Q9, Q12, Q16 belong to challenges 2 and 3.

## Stuck log

1. **No patch-level seed** (Q14; missing feature). Changing the piece means editing every seed. #509 has it; this review is one more case for it.
2. **No sends** (Q10; missing module). "Reverb on everything, with a level per voice" needs a second mixer as a send bus. The catalogue has MT-MIX-04 (Channel mixer, with sends) as an Idea.
3. **A clock that changes its own rate** (Q13; awkward combination). The Phase Generator's pitch input works, but a learner looks for a rate input on the LFO or time inputs on the Function Generator. Neither has one.
4. **Chance has no latch** (Q15; awkward combination). A "play or rest for a phrase" choice takes Chance plus Memory. A latch mode on Chance would make it one module.
5. **A fade needs three modules** (Q4; awkward combination). Memory, Slew, and Amplifier for each section voice.
6. **An old module version loads silently** (minor). The first draft used `loom.fx.reverb@1`. `loom check` printed a warning, and in a render that module makes no sound.
7. **Tile positions in a hand-written patch overlap** (minor). Positions are in pixels, while a tile's size is in grid units plus its frame, so a layout written by hand overlapped until the app's overlap test caught it.
8. **First seconds are always the same** (minor; defaults). Random starts in the middle of its range, so the first chord is always the same step. With a per-run seed this matters less.

## Where the findings go

To settle with Brylie before the pull request: whether items 3 to 5 become small module changes in this pull request ("fix, don't file"), catalogue entries, or nothing; and whether to add a silence check to `loom analyze`, as the skill plan proposes. Item 1 is #509. Item 2 is MT-MIX-04.

The patch itself goes to `examples/patches` with a reference render, as a teaching example: its comments name each voice's row and end with tasks for the learner, following the lens card's teaching questions.
