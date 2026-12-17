# Growls, Plucks, and Accents

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-17.
- **Question:** what must change in the bowed strings and the shakers after the first listening?
- **Follows:** [Viola techniques](2026-12-16-viola-techniques.md) and [the string family](2026-12-16-string-family.md).

Do not update this snapshot later; write a new one.

## What was heard

Brylie listened to the modules for the first time:

- A heavy bow growled so much that it was almost pure noise.
- The plucked note was a fine pluck, but not a *pizzicato*. There was no *staccato*, and no high, soft harmonic.
- An LFO with a sine shape made the bow nearly stop before each turn.
- The maracas were duller than real ones, and their beads seemed small.
- An LFO on an LFO is a pendulum, and nobody plays maracas so. They are played in a pulse with accents, and an accent differs in tone, not only in loudness. A tambourine is shaken, then struck on the palm.

## Method

The code is in `crates/loom-dsp/src/bowed.rs` and `shaken.rs`. Release build, Apple M1 Pro, 48 kHz. Numbers for the shakers are means over 40 seeds, as the hits are random.

## The growl

The measure is how far one wave repeats the last: 1 is a steady note, and 0 is noise. The bow is at 10% of the string, unless it says otherwise.

| Weight 150% | Violin | Viola | Cello | Double bass | Viola da gamba | Erhu |
|---|---|---|---|---|---|---|
| Now | 0.59 | 0.71 | 0.55 | 0.57 | 0.88 | 0.71 |

Before, the middle value from Weight 100% to 150% was 0.1 to 0.2. Now, at 6% of the string it is 0.51 to 0.80, and at 18% 0.54 to 0.95. Below 70% nothing changed.

- **What helped:** the weight comes ever nearer to a highest one, just under what the string can bear. The bow still starts as fast as its whole weight asks, so a heavy note speaks sooner than before.
- **What did not:** a slip forced when the string has stuck for too long. It was too clean near the bridge, and still noise far from it.

## Short notes and harmonics

How far the level has fallen after a pluck starts, in decibels:

| Note | 20 ms | 0.1 s | 0.3 s |
|---|---|---|---|
| Violin, 440 Hz | 25 | 35 | 53 |
| Viola, 220 Hz | 22 | 31 | 48 |
| Cello, 98 Hz | 19 | 24 | 36 |
| Double bass | 17 | 20 | 29 |

- **Pizzicato:** the string rings for 40% of its bowed time, and the finger is 2.5 times as far from the bridge as the bow. Both are our own numbers. We found no measured decay in seconds.
- **Staccato:** on the viola, 25 dB down at 50 ms, 39 dB at 0.1 s, and 49 dB at 0.2 s after the stroke. The bow's weight fades while it rests. Without that, the string pinged as the bow let go.
- **High harmonic:** about 8 dB softer than a bowed note, within about 2 cents up to 1,760 Hz sounding, and 4 to 12 cents flat at 3,520 Hz. A slower bow made it 10 to 24 cents flat, so it is soft by its level alone.

## Accents

Brightness is the mean frequency. "Start" is how far the first 10 ms stand above the sound from 20 to 50 ms.

| Instrument | Velocity | Brightness before | Brightness now | Start before | Start now |
|---|---|---|---|---|---|
| Maracas | 20% | 4,033 Hz | 4,858 Hz | 3.9 dB | 4.6 dB |
| Maracas | 100% | 4,033 Hz | 5,539 Hz | 3.9 dB | 7.2 dB |
| Shaker | 20% | 8,382 Hz | 7,449 Hz | −4.6 dB | −1.6 dB |
| Shaker | 100% | 8,382 Hz | 8,049 Hz | −4.6 dB | 5.1 dB |
| Sleigh bells | 20% | 4,151 Hz | 3,769 Hz | −11.6 dB | −11.9 dB |
| Sleigh bells | 100% | 4,151 Hz | 4,067 Hz | −11.6 dB | −7.9 dB |

The mean level of the first 0.1 s, in dBFS:

| Instrument | 20%, before | 20%, now | 100%, before | 100%, now |
|---|---|---|---|---|
| Maracas | −45 | −51 | −31 | −35 |
| Shaker | −46 | −52 | −32 | −32 |
| Tambourine | −40 | −46 | −26 | −27 |
| Sleigh bells | −40 | −42 | −26 | −26 |

So light strokes are softer than before, and the maracas are softer at any Velocity. Their hits are fewer and taller, so their peaks leave no room for more.

With no gate and an LFO on Motion, the maracas went from 4,030 Hz to between 4,900 and 5,830 Hz, and are 3 to 7 dB softer.

Before, a stroke had the same tone at every Velocity. Three things changed:

- **Slow beads wake less of the high modes,** as if they touched for longer. This is our own assumption.
- **The beads of a strong throw land together,** so there are more hits at its start.
- **The skin and the rim of the tambourine grow with the cube of Velocity,** and the jingles in proportion. The share of the sound below about 1 kHz was 23% at every Velocity. Now it is 3% at 20%, 15% at 70%, and 30% at 100%.

The maracas also have fewer and bigger hits, and more at 5 to 10 kHz. These are our own numbers. We found no measured spectrum of a maraca.

## Cost

The best of 40 runs, as a share of real time: Bowed String 0.24%, String Section with eight players 2.05%, Shaker and Scraper 0.09%.

## Sources

- K. Guettler, [Onset-transient times](https://knutsacoustics.com/files/Onset-transient-times-Rev.2.pdf): how plucks start, and why a softer pluck is nearer the middle of the string.
- M. Demoucron, [The violinist's bestiary](https://viennatalk.mdw.ac.at/papers/Pap_01_50_Demoucron.pdf), Second Vienna Talk, 2010: the force of the bow in a *martelé* stroke, and the rest between strokes.
- M. E. McIntyre and J. Woodhouse, [A parametric study of the bowed string](https://www.ioa.org.uk/system/files/publications/ME%20MCINTYRE%20J%20WOODHOUSE%20A%20PARAMETRIC%20STUDY%20OF%20THE%20BOWED%20STRING%20THE%20VIOLINISTS%20MENAGERIE.pdf): what a string does under a bow that is too heavy.
- [String harmonic](https://en.wikipedia.org/wiki/String_harmonic), Wikipedia: a touch at a quarter of the string sounds two octaves up.
- [PhISEM particle models](https://caml.music.mcgill.ca/~gary/618/week12/node12.html), course notes kept by G. P. Scavone, McGill University: the chance of a hit stays nearly the same until the beans rest. The notes say nothing of how the speed of a bean changes its tone. No source for that was found, so how much it does is our own number.

## Not known

Nobody has listened to the changes yet. The numbers say that the sounds differ as asked, and not that they are right.
