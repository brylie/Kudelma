# Erhu, Viola da Gamba, and Fiddle

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-16.
- **Question:** does the model of the string family reach bowed strings outside it?
- **Follows:** [The string family](2026-12-16-string-family.md).
- **Covers:** step B5 of the [instrument catalogue](../product/instrument-catalogue.md#the-order).

Do not update this snapshot later; write a new one.

## Method

The code is in `crates/loom-lab/src/sketch/fiddles.rs`, with the bodies in `sketch/wood.rs`. The numbers are from `loom-lab report`. The scenes `erhu.scene`, `viola-da-gamba.scene`, and `fiddle.scene` hold short tunes of our own.

**Nobody has listened yet,** and no player of these instruments has been asked.

## The erhu (二胡)

- **Tuning:** the inner string (內弦) is D4 and the outer (外弦) is A4, a fifth apart.
- **Strokes:** Chinese teaching pages name the long bow, separate bows (分弓), joined bows (连弓), the stopped bow (顿弓), which sounds for about half of its note, the thrown bow (抛弓), and the trembling bow (颤弓), beside harmonics (泛音) and plucks (拨弦). The seven techniques of the [viola](2026-12-16-viola-techniques.md) cover most of these in kind. Their numbers are the viola's, so they are not yet the erhu's own strokes.
- **What is missing:** the many ways the left hand rolls and slides (揉弦, 滑音). With no fingerboard, the finger also presses the string deeper, which bends the pitch. The bow's hair lies between the two strings.
- **Is it sacred or restricted?** No source read says so. The skin of real ones is protected by rules on trade, which do not touch a calculated one.

## The viola da gamba

Its tuning is D2, G2, C3, E3, A3, and D4. The strings are gut, at a lower tension than a cello's, and tied frets stop them. So a real one has no slides. In the model a slide is still possible. The bow is held from below.

## The fiddle

A folk fiddle is a violin played in another way. So it has no sketch of its own, only a scene: quick joined notes over a held string. Fiddles with other bodies, such as the Hardanger fiddle with its ringing strings, need step D3.

## Results

| What | Erhu | Viola da gamba | Limit |
|---|---:|---:|---|
| Range | D4 to D7 | D2 to A4 | |
| Pitch, seven notes | 1.0 cents | 0.7 | 5 cents |
| Pitch at 44.1 and 96 kHz | 3.8 cents | 0.8 | 5 cents |
| Time to speak from middle C up | 5 to 20 ms | 15 to 25 ms | 100 ms |
| Softest to loudest note | 1.8 dB | 1.1 dB | 6 dB, as proposed |
| 44.1 and 96 kHz, worst octave | **2.8 dB** | 0.5 dB | 1.5 dB, as proposed |
| Random controls, 20 s, peak | 0.91 | 0.73 | 1 |
| One voice, 64 voices | 0.22%, 12.3% | 0.22%, 12.3% | 0.3%, 16% |
| Memory of one | 17 KB | 17 KB | 64 KB |

The erhu's highest note misses the lab's tolerance at other sample rates, as the violin's does, and for the same reason.

## What was learned

**A new instrument is a table of numbers.** Nothing in the bow, the string, or the arm changed. What sets these two apart is their body, and for both bodies the sources are thin.

**Numbers of our own:** for the erhu, all but three of the body's peaks. For the viol, all but three as well. The levels and widths of all peaks, the lengths of the bows, and how long the strings ring.

## Not done

- **An erhu player and a viol player should hear these** before a module carries the names.
- The papers on both bodies were not read in full.

## Sources

**Named, and known from summaries only:**

- C. Waltham, "A simple model of the Erhu soundbox", *Proceedings of Meetings on Acoustics* 35, 035002, 2018, for the erhu's three peaks.
- V. Chatziioannou, "Reconstruction of an early viola da gamba informed by physical modeling", *JASA* 145(6), 2019, for three modes of a viol after Ganassi (1542). Its strings are tuned from 78 to 311 Hz. That is near a bass, but it is an early instrument and not a later bass viol.

**Read by a research agent or as search summaries:**

- On the erhu: the Chinese Wikipedia's article 二胡, whose tuning and technique sections have no references, and Chinese teaching pages, among them 中音在线 (musiceol.com, 2010) and the national teaching platform (higher.smartedu.cn).
- On the viol: the Viola da Gamba Society of America's page on sizes and tunings, and the English Wikipedia's article *Viol*.

**Patents.** The method is the one of the viola. No new search was made.
