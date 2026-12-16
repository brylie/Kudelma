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

- **Tuning:** the inner string (内弦) is D4 and the outer (外弦) is A4, a fifth apart.
- **Strokes:** a Chinese primer names and explains the long bow (长弓), separate bows (分弓, one note to a bow), joined bows (连弓, two notes or more to a bow), and the fast bow (快弓). It names without more the stopped (顿弓), trembling (颤弓), thrown (抛弓), and jumping (跳弓) bows. The viola's [techniques](2026-12-16-viola-techniques.md) cover the first three and the trembling bow in kind. Their numbers are the viola's, so they are not yet the erhu's own strokes.
- **What is missing:** the left hand's rolls (揉弦) and slides (滑音). With no fingerboard, the finger can press the string deeper, which bends the pitch. The bow's hair lies between the two strings.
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

**Numbers of our own:** both bodies, all of them. The lengths of the bows, and how long the strings ring. From the literature comes only the shape of the erhu's body: pairs of peaks that stand out as a voice's formants do.

## Not done

- **An erhu player and a viol player should hear these** before a module carries the names.
- The papers on both bodies. One good measurement of each would replace our numbers.

## Sources

**Read by a research agent:**

- C. Waltham, "A simple model of the Erhu soundbox", *Proceedings of Meetings on Acoustics* 35, 035002, 2018, the abstract only. It says that pairs of coupled resonances of skin and air stand out, like formants. It gives no pitches.
- 《二胡基础教程》, a primer of the erhu on 云起书院 (yunqi.qq.com), chapter 7, for the tuning, the strokes, and the left hand. The page names no author.
- The Sichuan Conservatory of Music's course 《中国二胡》 (higher.smartedu.cn), whose lecture titles name most of the same strokes, and harmonics (泛音) and plucks (拨弦).
- The Viola da Gamba Society of America's page on sizes and tunings, and the English Wikipedia's article *Viol*, for the viol's tuning, its gut strings, its frets, and how its bow is held.

**Not used:** numbers for both bodies that came up in search summaries only. The papers behind them could not be read, and the sources did not agree.

**Patents.** The method is the one of the viola. No new search was made.
