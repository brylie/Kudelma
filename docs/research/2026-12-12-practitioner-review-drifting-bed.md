# Practitioner Review, Challenge 1: A Slowly Drifting Generative Bed

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on `main` after #1136 merged.
- **Lens:** [Generative, voice by voice](2026-12-12-lens-generative-voice-by-voice.md).
- **Patch:** [drifting-bed.ron](../../patch-library/patches/drifting-bed.ron).

This is the first challenge patch of the practitioner review pilot, built by hand. It tests whether the lens card's questions can be answered from a real build, and what our modules make easy or hard for this practice. It describes the technique only. Do not update this snapshot after it merges; write a new one.

The first build found eight stuck points. The same pull request fixed two of them, the third is being built in another batch, rebuilt the patch with the fixes, and measured it again; the table and the stuck log give both.

## Method

- Built one patch from the card's techniques: a self-modulating heartbeat, one chord lane feeding a pad, an arpeggio, and a bass, a drone on the scale root, chance rests, counter sections, and one reverb. The first build had 38 modules and 47 cables; after the fixes it has 36 modules and 43 cables.
- Checked it with `loom check`, and rendered and measured it with `loom render` and `loom analyze`.
- Read the control signals (chord choice, rest and fade gates, bass pitch) by routing each to the output in a copy of the patch and rendering at 1 kHz.
- Rendered one hour at 48 kHz for Q11, and scanned it in 100 ms windows for silence.

**Limits.**

- No live run (step 4) and no teaching check (step 5): those come later. Canvas questions (L3) are not answered.
- Brylie listened to the patch in the app and asked for the pad to breathe with each chord, and for a tighter layout. Both are in the patch. Q10's listening part is that check.
- The stuck-pitch check reads the chord's first voice only. It shows when the chord changes, not what it sounds like.

## Summary

The practice fits LoomDSP well where it matters most: one chord cable feeds every voice, the scale is shared with no cables, feedback loops just work, and the hour run neither falls silent nor gets stuck. Two things cannot be done yet: a patch-level seed and a send on a mixer. A self-changing clock works through a modulation assignment, which a learner may not think to look for.

| # | Question | Answer | Evidence |
|---|---|---|---|
| Q1 | Steps to random notes in key from a prepared start | Yes, but | 5 modules (transport, Random, Quantiser, oscillator, amplifier) plus Scale and Tuning to pick a scale. There is no prepared start with a mixer and reverb. |
| Q2 | One chord source, several roles | Yes | One Chord cable feeds the pad, the Arpeggiator, and Voice Merge in Lowest mode for the bass. No second sequencer. |
| Q3 | Quantiser and chords share one scale | Yes | Chord roots written as scale steps (`Degree(n)`) and the Quantiser both follow the patch scale by default. No cables. |
| Q4 | Counter fades voices in and out, resets itself | Yes, but | Counter, Memory (Toggle), Slew, Amplifier: 4 modules per section voice. The counter wraps by itself. Mute (MT-ROUTE-03), being built in the Routing batch with fade times up to 30 s, will replace the Slew and the Amplifier. |
| Q7 | A drone from the first second | Yes | Scale and Tuning's Root output, two octaves down. It follows the scale. |
| Q10 | Shared reverb, a send per voice | Yes, but | One Reverb on the stereo sum, with Mix. No mixer has sends, so each voice cannot set its own amount (MT-MIX-04, an Idea). The listening part waits for Brylie. |
| Q11 | Fade out, and an hour unattended | Yes | Hour render of the final patch, with its saved seeds (the chord Chance at 7, the heartbeat and chord Randoms at 11 and 3): peak -3.25 dBFS, no clipping, DC under 0.001, largest step 0.080, no stretch of 10 s below -60 dBFS. The chord changed 133 times; the longest hold was 108.6 s, under 32 bars (128 s at 60 BPM). The longest hold is a tail value that moves with the seed: with a 0.7 chance at about 190 change points an hour, the expected longest run of skipped changes is about 4.4 points (about 85 s), and about one seed in ten holds past 128 s. Before the chance was raised from 0.6, this seed gave 166 s. One control fades the whole piece only through an added amplifier. |
| Q13 | A self-modulating clock | Yes, but | A looping Function Generator whose End output draws a new Random value, assigned to its Rise and Fall: 2 modules, cycles of 2.5 to 7.3 s. `loom check` inserts the one-sample delay. The first build used a Phase Generator's pitch input, because a learner looks for a rate jack, and the assignment is easy to miss. The LFO's Rate and the Function Generator's Loop now say so in their help. |
| Q14 | A new variation per run from one seed | No | 6 seeds in 6 modules (3 Random, 2 Chance, the Arpeggiator). A new run means editing each one. Issue #509 (a patch-level seed) covers it. |
| Q15 | Chance rests a whole voice; chance chord changes | Yes | Rests: Clock Divider, Chance in Latch, Slew, Amplifier. Chord changes by chance: Chance into Random into Chord Select. The first build needed a Memory as well, because Chance had no latch. |
| Q17 | Plays on open | Yes | The transport runs by default, so the patch plays when opened and when rendered. |

Q5, Q6, Q8, Q9, Q12, Q16 belong to challenges 2 and 3.

## Stuck log

1. **No patch-level seed** (Q14; missing feature). Changing the piece means editing every seed. #509 has it; this review is one more case for it.
2. **No sends** (Q10; missing module). "Reverb on everything, with a level per voice" needs a second mixer as a send bus. The catalogue has MT-MIX-04 (Channel mixer, with sends) as an Idea.
3. **A clock that changes its own rate is hard to find** (Q13; discoverability). The first build set a Phase Generator's rate through its pitch input, because the LFO and Function Generator have no rate jack. They do not need one: a modulation assignment on Rate, or on Rise and Fall, does it. Fixed in this pull request: their help now says so, and the patch uses the assignment.
4. **Chance had no latch** (Q15; awkward combination). A "play or rest for a phrase" choice took Chance plus Memory. Fixed: Chance has a Latch mode. In the same pull request Chance became one choice per module, with one input, a Reset, and outputs A and B, as Brylie asked ([ADR-0081](../adr/0081-a-module-does-its-job-once.md)); the patch only ever used its first lane, and each of its two Chance modules already had its own seed.
5. **A fade needs three modules** (Q4; awkward combination). Memory, Slew, and Amplifier for each section voice. Mute (MT-ROUTE-03) is being built in the Routing batch, which now takes this review's needs: separate fade-in and fade-out times up to 30 s, a named sine-shaped curve, and a smooth turn-around mid-fade. The patch moves to Mute once that merges.
6. **An old module version loads silently** (minor). The first draft used `loom.fx.reverb@1`. `loom check` printed a warning, and in a render that module makes no sound.
7. **Tile positions in a hand-written patch overlap** (minor). Positions are in pixels, while a tile's size is in grid units plus its frame, so a layout written by hand overlapped until the app's overlap test caught it.
8. **First seconds are always the same** (minor; defaults). Random starts in the middle of its range, so the first chord is always the same step. With a per-run seed this matters less.

## Where the findings go

Items 3 and 4 are fixed in this pull request, as Brylie chose. Item 5 goes to the Routing batch's Mute. Item 1 is #509. Item 2 is MT-MIX-04. Items 6 to 8 are minor and stay here as notes.

The patch itself is in `examples/patches` with a reference render, as a teaching example: its comments name each voice's row and end with tasks for the learner, following the lens card's teaching questions.
