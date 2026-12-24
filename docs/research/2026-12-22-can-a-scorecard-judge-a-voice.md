# Can a Scorecard Judge a Voice?

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-22.
- **Question:** can a list of measured differences from recordings tell a good acoustic voice from a bad one, and put the fault a listener names near the top?
- **Follows:** [Kit drums](2026-12-21-kit-drums.md) and [Shaken instruments, thought again from the parts](2026-12-18-shaken-rethought.md).
- **Answer:** no. Two tests failed. The readings are useful as a plain list, and the [offline review](../dev/acoustic-review.md) already has them.

Do not update this snapshot later; write a new one.

## Method

A private prototype read each sound in third-octave levels, clear tones per octave, fall times and the attack. It ran outside the repository. Its measures are close to those of the offline review but not the same.

The sounds were older and newer versions of our voices, rendered from Git history, whose listening verdicts were known. The recordings were VCSL 1.2.2-RC (CC0), Karoryfer Big Rusty Drums (CC0) and the Iowa Musical Instrument Samples.

These are checks on a few verdicts by one listener. They validate nothing.

## Test 1: distance from one recording

Each difference was divided by how much two takes of the same stroke differ. The table counts readings more than three times that.

| Voice | Rounds, first to last | Followed the ear? |
|---|---|---|
| Closed hi-hat | 34, 26, 18 of 70 | Yes |
| Open hi-hat | 39, 22, 13 of 69 | Yes |
| Snare rimshot | 29, 20, 20 of 75 | Yes |
| Snare, plain | 33, 35, 36 of 72 | No |
| Kick | 25, 26 of 43 | No |
| Violin, one held note | 7 of 66, one version only. The first reading of its movement came twelfth. | Not clear |

Real instruments were then scored in the same way. Another take of the same snare had 4 of 87 readings that far away. Two other real snares had 21 of 80 and 42 of 81. A real kit kick had 32 of 50. **So the count measures distance from one recording, not realism.**

## Test 2: the range of several real instruments

The rules and the code were fixed before any voice was scored. A reading led the list when it lay outside every real instrument of its kind, and beyond a 95% limit for one more instrument. Each real instrument was left out of its own range. The marimba was compared with a wider group of wooden bars, since the folder has only two marimbas.

| Voice | Turned down, or before a change | Accepted, or after | Real, left out: middle, highest |
|---|---|---|---|
| Tom | 15%, 16% | 13% | 3%, 7% |
| Bass drum | 12%, 13% | 2% | 10%, 15% |
| Snare drum | 15% | 5% | 0%, 24% |
| Marimba, G4 | 18% | 11% | 4%, 9% |
| Shaker | 20%, 27% | 7% | 7%, 12% |

All three aims were missed:

1. **Real instruments have few readings outside.** The middle values did, at 0 to 10%. A rope-tension snare had 24%.
2. **Voices that were turned down have clearly more.** The bass drum did not. One real bass drum had 15%.
3. **The fault a listener named is in the first five.** It was for three of six faults, and four were needed. The same readings also led in versions where that fault was not named.

## Why it failed

- **Few instruments.** Most ranges rest on four, and three when one is left out. By chance alone an ordinary extra instrument then falls outside every other in half of the readings. The stricter limit cures that and leaves little power: a real snare placed among toms had only 25 to 34% of its readings outside.
- **The range can hold the target.** The accepted shaker was fitted to one of the four recordings. Without that recording it had 24%, as many as the versions that were turned down.
- **Some faults have no reading.** The first shaker had a metallic ring and the second sounded like puffs of noise. Neither fault came near the top.
- **A room hides tones.** See the tom below.
- **The violin and the hi-hat were not tried in test 2.** There is one real hi-hat. The other violins in the folder are recorded as scales.
- **Dividing by the variation can hide a fault.** One recorded violin take had strong vibrato, so the takes differed a lot in how much they moved. Our still note then looked close to them. See the violin below.

## What the review already shows

The same drums went through `loom review compare`, in a build from 2026-12-21, one stroke for each instrument. No new measure was needed. For the band from 1,250 to 2,500 Hz:

| | Four real toms | Tom, accepted | Four real bass drums | Bass drum, two turned down | Bass drum, accepted |
|---|---|---|---|---|---|
| Peak above median, 35 to 85 ms | 11 to 21 dB | 48 dB | 7 to 16 dB | 42, 43 dB | 11 dB |
| Spread in band, 85 to 150 ms | 20 to 47% | 5% | 19 to 56% | 6, 7% | 16% |

Spread in band answers what a count of tones was meant to answer.

**The violin.** The older violin was heard as a synthesizer or a horn. The motion reading of the review shows a large difference on E5 that test 1 put twelfth. It gives the span from the 10th to the 90th percentile between 120 and 600 ms:

| | Older violin voice | Four Iowa takes |
|---|---|---|
| Level | 0.1 dB | 2.5 to 7.6 dB |
| Second harmonic | 0.02 dB | 3.2 to 16.4 dB |
| Third to fifth harmonics | 0.02 to 0.05 dB | 0.6 to 27 dB |

The four takes come from one collection and are not four known instruments, so they give no range. That the stillness caused what was heard is likely, not shown.

**The tom.** Part of its gap is the room. A made-up room that fades by 100 dB a second lowered its clearest tone from 45 to about 26 dB in the prototype's reading. The four real toms have 9 to 12. The voice also stands clearer in the first 35 ms: 25 dB, against 7 to 12. In this band it has four separate tones where the recordings are dense. So some of the difference is likely the voice's own, though it was accepted by ear.

## What to keep

1. Look at tone clearness, spread, fall times and the attack, beside several real instruments. For a held note, look at its motion too.
2. Give no score, count or pass mark.
3. Before trusting any new measure, score real instruments with it first.
4. Leave out of a range any recording that the voice was fitted to, or say that it is there.
