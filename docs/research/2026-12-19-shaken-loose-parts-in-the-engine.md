# The Loose Parts in the Engine

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-19.
- **Question:** do the loose parts of the second sketch hold up in the engine, within its limits, and how do they compare with the sound that the listening review heard?
- **Follows:** [Shaken instruments, thought again from the parts](2026-12-18-shaken-rethought.md).
- **Compared with:** the baseline of the acoustic instrument listening review of 2026-12-19, commit `0c19c2b09fde46ef9953595470850f573dbf3564`. The candidate is this branch at the commit that adds this note.

Do not update this snapshot later; write a new one.

Nobody has listened to the engine's sound yet. Every statement below is a measurement, or says that it is a guess.

## What was built

The maintainer heard the second sketch on 2026-12-18 and asked for it in the engine. Maracas, tambourine, and sleigh bells are now loose parts, each followed on its own (`crates/loom-dsp/src/shaken/loose.rs`). The shaker and the güiro are as they were, sample for sample.

| | Maracas | Tambourine | Sleigh bells |
|---|---|---|---|
| Parts at 50% Beads | 40 peas | 8 pairs of jingles | 12 bells |
| Gap a part crosses | 45 mm | 6 mm | 22 mm |
| Tones | The shell's, shared, 3.3 to 12.5 kHz, 6 to 14 ms long | 16 for each pair, a plate's ratios from the fifth up, lowest near 950 Hz | 6 for each bell, lowest near 2.4 kHz, each bell 0.82 to 1.22 times that |
| Strap | None | None | Each bell follows the hand 4 to 34 ms late |

The script of the second sketch is [2026-12-19-shaken-at-full-size-sketch.py](2026-12-19-shaken-at-full-size-sketch.py).

## What differs from the sketch, and why

The sketch could not be carried over as it was. Each of these is our own choice, made to meet a test or a limit, and is not from a source.

1. **A stroke lands on the beat.** In the sketch a gate starts the hand, and the parts then cross their gaps. A full stroke sounded 17 to 67 ms after the gate on the bells and the gourd, and a soft one later. In the engine a stroke of the gate is a hand that stopped a moment ago, so the first part lands at once. Measured: the first sound comes 0.1 to 2 ms after a full stroke, and within 2.5 ms after every softer stroke that sounds.
2. **Two samples for each tone, and no more.** The engine keeps the last two samples of each tone, where the shared tone bank keeps a complex pair. A tone starts from nothing, at the same height at any sample rate. With 288 tones for a voice, this brought the cost within the limit.
3. **Peas land at places of their own.** In the sketch every pea pushed the shell the same way, so peas that landed together added up, and the low end of the sound changed with the sample rate. Each landing now has a direction of its own. The gourd has less below 1 kHz for it: 24 dB under the whole, where the sketch had 15 to 19 dB and the recording 31 to 44 dB.
4. **A soft bounce is duller on the gourd** than in the sketch (the height at which a slow bounce loses its high tones is 5 kHz, and was 9 kHz). The test that an accent is brighter needed it.
5. **The stroke back of the maracas is 0.6 of the stroke,** and was 0.45. The test of the stroke back needed it. The listening review asks for the opposite, see below.
6. **A hand has limits.** It is no faster than one and a half hard strokes, and its speed changes no sooner than a stroke that stops in 2 ms. Parts that the hand holds on the far wall are thrown back from it by a stroke. A part that bounces again while it rings gives its tones no more than its hardest bounce would. Without these, the lab's run of random controls reached the limit of a sample: 508 samples in 20 s on the maracas, 29 on the tambourine. With them it reaches none.
7. **More parts and longer tones are made softer, and fewer parts a little louder,** as for the shaker.

## Against the limits

Measured with `loom-lab report`, at 48 kHz, on the maintainer's machine.

| | Limit | Maracas | Tambourine | Sleigh bells |
|---|---|---:|---:|---:|
| One voice, % of real time | 0.3 | 0.12 | 0.14 | 0.19 |
| 64 voices, % of real time | 16 | 5.5 | 6.1 | 14.4 |
| Memory for a voice, KB | 64 | 14 | 14 | 14 |
| Most an octave differs at 44.1 kHz, dB | 2.3 | 0.5 | 1.0 | 0.2 |
| Most an octave differs at 96 kHz, dB | 2.3 | 0.4 | 1.6 | 0.3 |
| Samples at the limit, 20 s of random controls | 0 | 0 | 0 | 0 |
| Peak of a full stroke | 0.5 | 0.12 | 0.47 | 0.15 |

The lab times the least of 20 blocks after one stroke. A harder case was also timed, outside the lab: every voice shaken at 6 Hz and struck four times a second. There one voice costs 0.47% (maracas), 0.36% (tambourine), and 0.33% (sleigh bells), and 64 voices 26 to 32%. The shaker, which is not changed, costs 0.15% in that case. So the limit is met as the lab measures it, and not in the busiest case. A voice was 1 KB and is 14 KB.

The sleigh bells are near the limit for 64 voices. Two runs on a busy machine gave 16.0% and 30%.

## Against the sketch and the recordings

One full stroke, 600 ms from the gate, Hann windows. The recordings are the free ones that the note of 2026-12-18 names.

| | Sketch 2 | Engine | Recording |
|---|---:|---:|---:|
| Tambourine, centre of the spectrum | 11.05 kHz | 10.4 kHz | 9 to 12 kHz |
| Tambourine, falls 20 and 40 dB in | 95 and 250 ms | 100 and 255 ms | |
| Sleigh bells, centre | 7.5 kHz | 8.4 kHz | near 7.5 kHz |
| Maracas, centre | 6.4 kHz | 6.1 kHz | |
| Maracas, below 1 kHz, of the whole | -15 to -19 dB | -26 dB | -31 to -44 dB |

## Against the baseline of the listening review

The review heard the baseline, and not this work. Its notes on these three were: maracas, "a clipped pair for each gate"; tambourine, "distinct palm with glassy jingles"; sleigh bells, "lively bright motion", to keep the scatter and soften only light shakes. It asks that one hand's travel becomes many bounded impacts with time to settle, which is what the loose parts do.

**How it was compared.** The review's dry keyboard recipe: strokes at 100, 700, 1300, 1900, and 2500 ms, with velocities 45, 115, 115, 85, and 110 of 127, and gates of 190, 190, 190, 320, and 420 ms. Default settings, seed 1, 48 kHz, the algorithm alone with no module, room, or safety stage, raw floats at common gain. Both sides were built from their own `loom-dsp` with the same toolchain. The module hands Velocity to the algorithm as it is, from 0 to 1, so a velocity of 45 of 127 is 0.354 here. Levels are RMS of the window named. The spectrum is the sum of Hann windows of 4096 samples.

| Instrument | Gesture and cue | Metric and window | Before | After | Verdict |
|---|---|---|---:|---:|---|
| Shaker, güiro | All | Sample for sample | same | same | Unchanged |
| Maracas | Whole take | Level, dBFS | -46.0 | -49.5 | 3.5 dB softer. Inconclusive |
| Maracas | Whole take | Below 1 kHz, of the whole | -13.6 dB | -24.1 dB | Nearer the recording |
| Maracas | Whole take | Centre of the spectrum | 4981 Hz | 6220 Hz | Nearer the sketch that was approved |
| Maracas | Between strokes 2 and 3, 1100 to 1300 ms | Level against stroke 2 | -102.8 dB | -23.1 dB | The peas go on between the strokes. Improvement on "clipped" |
| Maracas | Stroke 2 | Falls 40 dB in | 85 ms | 175 ms | Same direction |
| Maracas | Stroke back of 2, 890 to 1080 ms | Level against the stroke | -9.5 dB | -7.2 dB | Louder. Against the review, which asks for softer strokes back. Regression by its measure |
| Maracas | Stroke 1 against stroke 2 | Centre of the hard one over the soft one | 1.07 | 0.98 | An accent is no brighter in this recipe. Regression |
| Tambourine | Whole take | Level, dBFS | -39.6 | -34.8 | 4.9 dB louder. Regression in a mix that was balanced for the old level |
| Tambourine | Whole take | Centre of the spectrum | 6008 Hz | 10250 Hz | Nearer the recordings. The review heard the old one as glassy, so this may be heard as worse. Inconclusive until heard |
| Tambourine | Stroke 2 | Falls 40 dB in | 190 ms | 465 ms | The jingles go on behind the beat, as the review asks |
| Tambourine | Stroke 2 | Time to a tenth of its peak | 0.73 ms | 0.06 ms | Unchanged for the ear |
| Tambourine | Stroke back of 2 | Level against the stroke | -9.7 dB | -4.0 dB | Louder. Inconclusive |
| Tambourine | After the last stroke, 3400 to 4400 ms | Level, dBFS | -139.9 | -92.3 | A long quiet tail. It is silent in the end |
| Sleigh bells | Whole take | Level, dBFS | -36.6 | -36.4 | Unchanged |
| Sleigh bells | Whole take | Centre of the spectrum | 4000 Hz | 7651 Hz | Nearer the recording, and what the maintainer asked for ("too low"). The review heard the old bells as bright and artificial. Inconclusive until heard |
| Sleigh bells | Whole take | Above 10 kHz, of the whole | -27.4 dB | -6.4 dB | Much more. The same doubt |
| Sleigh bells | Stroke 2 | Time to a tenth of its peak | 7.2 ms | 0.5 ms | On the beat |
| Sleigh bells | Between strokes 2 and 3 | Level against stroke 2 | -26.6 dB | -11.7 dB | The bells swing on between strokes |
| Sleigh bells | Stroke 1 against stroke 2 | Centre of the hard one over the soft one | 1.15 | 1.09 | Light shakes are a little softer in tone, and less so than they were. The review asks for the opposite. Regression |

**A hand alone.** A sine on Motion with no gate, level of seconds 1 to 3 in dBFS, the same recipe otherwise.

| Instrument and depth | Side | 2 Hz | 4 Hz | 6 Hz | 8 Hz | 12 Hz |
|---|---|---:|---:|---:|---:|---:|
| Maracas, full depth | Before | -47.2 | -34.1 | -25.4 | -23.2 | -22.6 |
| Maracas, full depth | After | -47.3 | -33.3 | -30.8 | -29.9 | -27.8 |
| Tambourine, full depth | Before | -38.9 | -23.2 | -20.4 | -20.0 | -19.9 |
| Tambourine, full depth | After | -46.9 | -39.6 | -34.1 | -29.1 | -22.7 |
| Sleigh bells, full depth | Before | -32.1 | -20.3 | -19.3 | -19.4 | -19.4 |
| Sleigh bells, full depth | After | -36.7 | -27.8 | -23.2 | -21.7 | -20.8 |

A faster hand is louder on every one, up to 12 Hz, and the old model stopped growing near 6 Hz. So the limit on the hand's speed does not flatten playing by Motion. But a hand alone is much softer than it was against a stroke of the gate: the tambourine by 16 dB at 4 Hz, while its stroke is 5 dB louder. A jingle has only 6 mm to gather speed in. At half depth and 1 Hz the parts never leave their wall, and there is no sound, where there was one at -58 to -66 dB. Regression for patches that play the tambourine by Motion alone, until it is heard.

**In the patches.** The reference renders of the library patches, the first channel, the whole render.

| Patch | Metric | Before | After |
|---|---|---:|---:|
| Six drums and sleigh bells | Peak | 0.58 | 0.56 |
| Six drums and sleigh bells | Level, dBFS | -20.6 | -20.6 |
| Six drums and sleigh bells | Above 10 kHz, of the whole | -30.3 dB | -20.2 dB |
| Hand on an LFO | Peak | 0.54 | 0.27 |
| Hand on an LFO | Level, dBFS | -28.3 | -31.4 |
| Pocket orchestra, mixer set anew | Peak | 0.70 | 0.70 |
| Pocket orchestra, mixer set anew | Above 10 kHz, of the whole | -46.0 dB | -39.2 dB |
| Shaken groove, mixer as it was | Peak | 0.60 | 0.84 |
| Shaken groove, mixer as it was | Above 10 kHz, of the whole | -15.4 dB | -6.0 dB |
| Shaken groove, mixer set anew | Peak | 0.60 | 0.64 |
| Shaken groove, mixer set anew | Level, dBFS | -28.1 | -28.6 |
| Shaken groove, mixer set anew | Centre of the spectrum | 3362 Hz | 3685 Hz |
| Shaken groove, mixer set anew | Above 10 kHz, of the whole | -15.4 dB | -9.3 dB |

With its mixer as it was, the groove peaked at 0.84, because the tambourine is 4.9 dB louder and the maracas 3.5 dB softer. So the mixers of Shaken groove and Pocket orchestra are set to give each instrument the level it had: in the groove the maracas go from 1.8 to 2.7 and the tambourine from 1.3 to 0.75, as the levels of two mixers in a row, since one mixer gives 2.0 at most (the Shakers mixer has 2.0, 0.556 and 0.333, and its input of the All mixer has 1.35), and in Pocket orchestra the tambourine goes from 1.2 to 0.7. No other value of a patch is changed. The groove still has 6 dB more above 10 kHz than it had. The review's listener wanted it warmer, so by that measure this is a regression until it is heard.

## Found in review

The review of the pull request found a fault in the stroke of the sleigh bells, and the measurements confirmed it. The time at which a bell on its strap lands was worked out without its weight. So a stroke too soft to lift the bells moved them by a quarter of a second of free fall, and they then landed hard and all at once. With the parts alone, a stroke of 0.001 peaked at 40.0, where a full one peaked at 7.3. Through the instrument, a gate of velocity 0.01 peaked at 0.67, where a full one peaked at 0.17.

The landing time now takes the weight in. A bell that a stroke cannot lift stays on its wall, and a part that only hops is not the first bounce that is put on the beat. The same strokes now peak at 0 and 7.5 with the parts alone, and no softer stroke is louder than a harder one, for any of the three. In the five strokes of the listening review, of velocities 45 to 115, the maracas, the tambourine, the shaker, and the güiro are the same sample for sample as before this fix. The sleigh bells differ by 0.15 dB in level, and their rows above are measured again. So the fault was only in strokes softer than those. The clips of this engine that the maintainer was sent before the fix have those five strokes, and the baseline that the listening review heard never had the fault.

Three smaller things changed with it. The part of a stroke that a strap gives late now goes the way the stroke began, where it pushed a bell that was held on the far wall back into that wall. A tone that a new size puts too high for the sample rate fades in 2 ms, where it was cut in one sample. And the level of the maracas in Shaken groove was written as 2.7 on one mixer, which gives 2.0 at most, so they played 2.6 dB softer than this note said. The groove peaks at 0.64 with the level it was meant to have.

## What is still weak

1. **An accent is hardly brighter than a light stroke** on any of the three, in the review's recipe. The tests of the algorithm pass, with their own strokes. The review asks that light shakes of the sleigh bells are softer in tone. The number that sets this is the height at which a slow bounce loses its high tones. It was not changed here, because the sketch that was approved had it, and nobody has heard a change.
2. **The stroke back of the maracas is louder than it was,** where the review asks for softer strokes back. A test holds it there.
3. **The tambourine and the bells are brighter than the baseline,** which the review already heard as glassy. The recordings say that full-size instruments are this bright close to the microphone. A mix may still want them darker: Hardness and Size do that.
4. **The busiest case costs more than the limit allows,** see above.
5. **After a hand that jumps, the peas dribble for up to 350 ms.** A pea that is thrown up at 0.66 m/s falls back after 135 ms, and bounces again. The test of extreme inputs waits 250 ms for silence, and the maracas at their default settings are at -43 dB after 288 ms, where the tolerance is -60 dB. Over 199 seeds the last sample above the tolerance comes 363 ms after the jolt, within the half second that the list's reason gives. The tambourine and the sleigh bells were already on that test's list of runs that are excused for this reason. The maintainer agreed on 2026-12-19 that the maracas join them. A test of the algorithm checks that every instrument is silent in the end after the hardest throw (`a_hard_throw_ends_in_silence`).
6. **The shaker is the old model:** fine grains in a metal tube. The review heard "a hiss bounded too closely by the gate", and asks that the motion of the grains carries between weak throws.

## Where the review and this work disagree

- The review would turn the groove's settings towards larger and softer instruments. That is a choice for each patch, and the instruments' usual settings stay at the sizes that were measured.
- The review's order puts the bowed turn and the bars that forget a ringing bar before percussion. That order is right. This work came first only because it was already under way.

## Sources

- P. J. Holmes, "The dynamics of repeated impacts with a sinusoidally vibrating table", *Journal of Sound and Vibration* 84(2), 1982. Known from summaries, not opened.
- A. Sack, M. Heckel, J. E. Kollmer, F. Zimber, and T. Pöschel, "Energy dissipation in driven granular matter in the absence of gravity", *Physical Review Letters* 111, 2013. Read.
- K. van den Doel and D. K. Pai, "The sounds of physical shapes", *Presence* 7(4), 1998.
- A. W. Leissa, *Vibration of Plates*, NASA SP-160, 1969. The ratios of a free round plate.
- J. O. Smith, *Introduction to Digital Filters*, 2007, for the resonator of two poles. Not opened in this work.
- Recordings, measured only and not kept: University of Iowa Electronic Music Studios, Musical Instrument Samples (three tambourines); Wikimedia Commons, "Sleigh bells.wav" and "Maracas.ogg".
- The rule that a stroke lands on the beat, the lag of a strap, the limits of the hand, and the bound on repeated bounces are our own.
