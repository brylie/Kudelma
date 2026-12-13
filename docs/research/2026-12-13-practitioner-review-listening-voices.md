# Practitioner Review, Challenge 2: A Patch That Listens to Itself

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-13, on `main` at 31a18d820.
- **Lens:** [Generative, voice by voice](2026-12-12-lens-generative-voice-by-voice.md).
- **Patch:** [listening-voices.ron](../../examples/patches/listening-voices.ron).
- **Run with:** the [live run and teaching check](2026-12-13-practitioner-review-live-run-and-teaching.md) of the same card.

This is the second challenge patch of the generative lens card, built with the practitioner-review skill. It asks whether one changing line can feed several voices a step apart, and whether the sound of one voice can play the others, with LoomDSP's own modules. It describes the technique only. Do not update this snapshot after it merges; write a new one.

## Method

- The card has no "Agreed" line, because it was written before the template had one. Brylie asked for this run directly, and agreed the card for the pilot, so the run went ahead.
- Before building, the modules expected for each technique were written down. The stuck log is measured against that list.
- Built one patch from the card's techniques: a heartbeat whose length a sample and hold of noise changes each cycle, a random line put in key and spread over three voices by one shift register, an answer voice fired when the lead fades, a low voice that changes note only while its filter is closed, and a noise voice whose filter bank the lead's level moves. The final build has 36 modules, 42 cables, and 6 modulation assignments.
- Checked it with `loom check`, rendered it with `loom render`, and measured it with `loom analyze`.
- Read each control signal by routing it to the output in a copy of the patch, panned hard left or right, and rendering at 1 kHz: the shift register's stages, the heartbeat's End pulses, the low voice's held pitch against its envelope, the follower's level against the rising gate, and the answer's trigger.
- Soloed each mixer channel in copies, to find which voice made a peak.
- Rendered one hour at 48 kHz, and checked it with `loom analyze lvhour.wav --max-peak 0.8913 --max-dc 0.001 --max-silence 10 --silence-below -60`.

**Limits.**

- No person listened. Every listening question waits for Brylie.
- The recording part of Q5 could not be tried: nothing on `main` at this commit plays a recording in a render.
- Q9 and Q12 belong to challenge 3, which the card marks optional. It was not built.
- The stuck-pitch check of Q11 was not repeated here. The low voice changes note only while silent, so a held set means little in this patch.

## Summary

The card's listening techniques fit well. One shift register spreads a line over three voices with no extra parts, a level follower and Compare let one voice play another, and Compare plus a quantiser on trigger makes a change wait until it cannot be heard. Two things fought the build: a scale written from its root plays other notes than it says, and a shift register fed from an input starts on seeded values far outside the line's range.

| # | Question | Answer | Evidence |
|---|---|---|---|
| Q5 | A voice's loudness and its rise and fall as control and gates, with no random source; an unpatched input meanwhile | Yes, but | The Envelope Follower on the lead moves the Filter Bank (an assignment, depth 0.3). Compare in Falls on its level fires the answer voice: 87 times in 600 s. A gate while the level rises needs Slew and Compare: 58 gates in 120 s. With nothing in the follower's input, its level stays 0 and the noise voice stays silent, which is sensible. A recording cannot be tried (stuck item 4). |
| Q6 | One shift register feeds three voices a step apart | Yes, but | Shift Register in Values mode with Source Input: Out 2 took Out 1's value one clock later at all 51 changes in 120 s. Every note is in the scale. But the stages start from the seed, so the first notes are far out of range (stuck item 2). |
| Q8 | Noise as its own voice, moving filter bands, placed in the stereo field | Yes | Pink Noise through a Filter Bank tuned to the scale (6 bands), raised by the lead's level, swelled by the rising gate. An LFO assignment on the Stereo Mixer's Pan moves it: left to right balance from -12.2 to +12.3 dB over 2 s windows in 120 s. |
| Q13 | A self-changing clock through a sample and hold; the loop with no extra modules | Yes | A looping Function Generator, Noise, and Sample and Hold, the held value assigned to Rise and Fall (depth 0.06): 3 modules. 294 beats in 600 s, each 1.107 to 3.600 s, mean 2.034 s. `loom check` inserts the one-sample delay. |
| Q14 | Some choices per note, some per run; a new run from one seed | Yes, but | Per note: the melody's Random draws on each beat. Per run: Run Random takes one value when Transport's Playing gate rises, and holds it (-0.935 at seed 31, unchanged for 30 s). A new run still means editing one of 5 seeds in 5 modules (#509). |
| Q16 | A change that waits until it cannot be heard | Yes | Compare in Below (0.05) on the low voice's envelope triggers a Pitch Quantiser in On trigger mode: 93 note changes in 600 s, every one with the envelope at 0.0497 or less, so the voice was silent and its filter closed. 2 modules and a shared Constant. |
| Q17 | Plays on open | Yes, but | It plays with no trigger, but the first sound comes at 2.0 s, when the first heartbeat ends. |
| Q11 | An hour unattended (checked again on this patch) | Yes | Hour render of the final patch with its saved seeds: peak -2.53 dBFS, no clipping, low-pass DC under 0.0001, largest step 0.037, and no quiet stretch past the silent first 2.0 s (`--max-silence 10` passes). The first build failed it: see stuck item 5. |

## Stuck log

1. **A scale's notes count from C, not from its root** (Q3, Q6; Other: a patch-file trap while the keys grid is not built). The patch's scale was first written as the pattern of minor pentatonic from its root, 0, 3, 5, 7, 10, with Root 4 (E). It played C minor pentatonic with an E root. A test patch confirmed it: Root 4 with 0, 3, 5, 7, 10 quantises to 0, 3, 5, 7, 10 semitones above C; Root 4 with 2, 4, 7, 9, 11 gives E minor pentatonic. The [scale spec](../design/scale-and-tuning.md) says so ("a set of pitch classes"), but neither the help page nor the example said it. The pilot patch made the same mistake: its "D dorian" was Root 2 over C dorian's notes, which plays D phrygian. **Fixed here:** the Scale and Tuning help page says how to write a scale, with two examples; this patch is E minor pentatonic; Drifting Bed now plays the D dorian its comment names, and its reference render is rewritten.
2. **A shift register fed from an input starts on seeded values** (Q6; default fights the idiom). In Source Input and Values mode, each stage starts with a seeded value from 0 to 1. As pitch, Out 1 held 0.8685, 8.7 octaves above middle C, until the first clock. The low voice's first note, at 2.02 s, was 0.7917 before its octave down, far above hearing and folded back by aliasing. The spec's reason for seeding the stages is that a Gates loop that started all low would stay silent; that reason is about Loop. In Input mode the stages are a delay line of the input. **Not changed here,** because it changes behaviour. A spec change for Brylie is under "Where the findings go".
3. **No gate for "is rising"** (Q5; awkward combination). It takes Slew and Compare: the level on A, a slowed copy on B, in Above. With Hysteresis at 0.005 the gate stuck high: 1 gate in 120 s, high 98% of the time, since the slowed copy equals the level while it falls slowly. At 0 it gave 58 gates. **Fixed here:** Compare's help page says how to build it and why Hysteresis stays at 0. The slope detector (MT-ENV-05) in #1009 would make it one module; this review is one more case for it.
4. **A recording cannot drive a render** (Q5; missing module). At this commit no module plays a recording, and Audio In is silent in `loom render`. #540 (`loom render --input`) and the Buffer reader (MT-SAMPLE-02) cover it.
5. **A repeated low note builds up in a long hall** (Q11; Other: level). The low voice repeats one note for long stretches, by design. Dry it peaked at 0.195; through the Hall at 12 s it reached 1.000 on the left, and the first hour render failed the ceiling (peak 1.000 at 45.8 s, low-pass DC -0.0077). The [reverb spec](../design/reverb.md) expects this: a long decay stores a sustained input's energy. The patch now has the low voice at gain 0.18 and mixer level 0.55, and the reverb at 9 s.
6. **Pan depth is a share of the whole range** (Q8; minor). Depth 0.7 moved Pan by up to 1.4, so the noise sat hard to one side for long stretches, out of the other channel by about 114 dB. Depth 0.35 gives the balance above. [Modulation without cables](../learn/modulation-without-cables.md) explains depth.
7. **The first 2 seconds are silent** (Q17; minor). Every voice waits for the first heartbeat to end.
8. **A seed per module** (Q14; missing feature). As in the pilot, #509.

## Where the findings go

- **Fixed in this pull request:** items 1 and 3, and the levels of item 5.
- **Spec change for Brylie (item 2):** in the Shift Register spec (`logic-and-gate-tools.md`, the start and reset rule), when Source is Input, every stage takes the input's value on the frame of the start or reset, in both modes; the random stream still starts from the seed. *Why:* in Input mode the stages are a delay line of the input, and a delay line starts with what it is given. The Loop reason for seeding is kept. Once agreed, the module change and its tests land in their own pull request.
- **Already filed:** item 3 is #1009 (MT-ENV-05), item 4 is #540 and MT-SAMPLE-02, item 8 is #509.
- **Notes:** items 6 and 7.

Listening for Brylie: open Listening Voices and say whether the low voice now sits under the others without booming, and whether the noise moves enough. Open Drifting Bed too: it now plays D dorian, which is brighter than the phrygian it played before.
