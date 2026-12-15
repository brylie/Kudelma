# What the Instrument Lab Found

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-15.
- **Question:** where do the nine instruments in the [instrument lab](../design/instrument-lab.md) stand, and what should the next developer look at first?
- **Follows:** [Physical modelling of acoustic instruments](2026-12-15-physical-modelling.md).
- **Used by:** the [physical instruments specification](../design/physical-instruments.md) and the [instrument catalogue](../product/instrument-catalogue.md).

Do not update this snapshot later; write a new one.

## Method

`loom-lab report` and `loom-lab sweep`, at 48 kHz, release build, on an Apple M1 Pro with other work running. Eight instruments are sketches. The ninth, the modal resonator, is `loom_dsp::modal`. "Speaks" is the time until the sound reaches the lab's onset level. Run the same commands to repeat any number here.

**Limits.** One note length and one sample rate. Nothing was compared with a recording. Brylie heard earlier versions and liked them very much; nobody else has listened. Timings are single runs on a busy machine.

## Results

| Instrument | Worst pitch error | Speaks after | 64 copies | Memory of one | At the limit under random controls |
|---|---:|---|---:|---:|---:|
| Bowed string | 1.9 cents | 155 to 640 ms | 12.5% | 17 KB | 0 samples |
| Plucked string | 0.1 cents | 0 to 15 ms | 11.8% | 17 KB | 232 |
| Reed and cylinder | 7.6 cents | 60 to 130 ms | 12.6% | 8 KB | 0 |
| Flute | 4.8 cents | 40 to 115 ms | 9.3% | 16 KB | 0 |
| Brass | -11.5 cents | 155 to 260 ms | 8.5% | 8 KB | 8 |
| Struck solid | 0.1 cents | at once | 3.3% | 1 KB | 38 |
| Drum | no pitch measured | at once | 5.8% | 1 KB | 132 |
| Shaker | no pitch | 5 ms | 3.4% | 1 KB | 275 |
| Modal resonator | 0.1 cents | at once | 6.1% | 2 KB | 43 |

Notes are 110, 220, 440, and 880 Hz; the flute starts at 220 Hz. No run gave a value that is not finite.

## Findings

1. **The bowed string needs a stroke, not a level.** It is in tune and slow to speak: 285 ms at 220 Hz and 640 ms at 440 Hz. Force, speed, and place all change this, and not evenly. At 220 Hz, with the rest at its default, it speaks after 215 ms at a force of 0.3 N, 455 ms at 0.53 N, 175 ms at 0.95 N, 60 ms at 1.7 N, and 20 ms at 3 N, where the tone turns harsh. It also speaks after 45 ms at a slow bow (0.125 m/s), and after 55 ms far from the bridge (23%), both with a softer tone. So a short press at the start, or a bow that starts slowly, may give a quick attack that a steady bow does not. This is the first thing a gesture layer should do, and the best test of it.
2. **The bowed string jumps to its octave** at a bow speed of 0.5 m/s with the force left at its default. Force should follow speed.
3. **Brass plays only where the lip suits the note.** With the lip below about 70% of the note it gives no steady pitch, and above 80% it goes sharp. So the gesture should set the lip from the pitch. More breath makes it speak sooner: 260 ms at 80%, 75 ms at 160%.
4. **The reed behaves like a reed.** It is silent up to 30% of the pressure that shuts it and speaks at 40%, as theory says. More breath makes it speak sooner and louder, and hardly moves the pitch.
5. **The flute plays its note only in a narrow range of the jet control.** At 50% it is in tune. At 43% it is 50 cents sharp, and at 36% and 64% it jumps two octaves. Real flutes overblow too, but the player needs a wider safe middle.
6. **Levels are uneven.** Struck notes get softer as they go up: the struck solid peaks at 0.36 at 110 Hz and 0.06 at 880 Hz. Six of the nine reach the limit when controls move at random.
7. **Pitch errors in the tubes grow with pitch.** They come from delays the model does not yet count, so a correction for each note should remove most of them.
8. **Cost is not the problem.** Every sketch meets the specification's limits for cost and memory with no tuning of the code. Much of the cost is working out settings for each sample, which can be done less often.

## Sources behind the sketches

The lab names each method. These were opened and read for the sketches: the sections on reeds, flutes, bells, and drums, and part of the one on brass, in N. H. Fletcher, "The nonlinear physics of musical instruments", *Reports on Progress in Physics* 62 (1999). The other sources are named from search results and general knowledge, and were not opened. That includes Fletcher's section on bowed strings. **Read them before an instrument leaves the lab,** as [ADR-0087](../adr/0087-build-from-published-methods-free-of-known-patents.md) asks for the method, the source, and the year.

## Where to start

1. Finish the marimba in the lab: tuned bars, mallets, and even loudness over the range. Its module follows once its specification is agreed.
2. Beside it, try a stroke for the bowed string in the lab, with finding 1 as its test.
3. Then try breath on the reed with the same layer. If one layer serves both, the architecture recommended in the specification holds. If not, that is the evidence for another one.
