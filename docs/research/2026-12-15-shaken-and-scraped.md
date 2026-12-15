# Shaken and Scraped Instruments: What Was Built and Measured

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-15.
- **Question:** do maracas, a shaker, a tambourine, sleigh bells, and a güiro made of many small hits meet the limits of the [physical instruments specification](../design/physical-instruments.md#limits)?
- **Follows:** [Drums](2026-12-15-drums.md).
- **Covers:** step A5 of the [instrument catalogue](../product/instrument-catalogue.md#stage-a-things-that-ring-by-themselves).

Do not update this snapshot later; write a new one.

## Method

The instruments are sketches in `crates/loom-lab/src/sketch/shaken.rs`, on the modes in `sketch/ring.rs`. The numbers are from `loom-lab report` and `sweep`. Release build, Apple M1 Pro, other work running.

**Nobody has listened yet.** Good numbers do not prove a good sound. These instruments need a listener most, because almost no measurement of them was found.

## The recipe

1. **Shaken.** The beads share one energy, which dies away. Hits come at random moments, each as strong as the energy left. Each wakes a few short modes: all of them for a shell of seeds or shot, or one of many for jingles and bells. P. R. Cook described this in 1997.
2. **Scraped.** A stick that passes a notch gives two pushes, one up the slope and one off the top. So the ticks follow the speed of the stick.
3. **The hand.** One control is where the hand is. For a shaken instrument, a sharp turn throws the beads. For the güiro, the way the hand goes is the way the stick goes. A key does it too: down is one stroke, and up is the lighter one back.

## Results

| Instrument | Loudness of a full note | Highest peak | Speaks after | Other sample rates | Random controls, peak | 64 copies |
|---|---:|---:|---:|---:|---:|---:|
| Maracas | -24.4 dB | 0.30 | 5 ms | 0.2 dB | 0.90 | 5.7% |
| Shaker | -22.6 dB | 0.38 | 10 ms | 0.8 dB | 0.92 | 5.7% |
| Tambourine | -18.3 dB | 0.34 | 0 ms | 0.5 dB | 0.58 | 6.0% |
| Sleigh bells | -19.3 dB | 0.19 | 10 ms | 0.0 dB | 0.46 | 5.8% |
| Güiro | -19.0 dB | 0.32 | 10 ms | 0.2 dB | 0.67 | 4.7% |

- They have no pitch, so the pitch limit does not apply. The key only starts a stroke.
- Each copy takes 0.5 KB. No sample reached the limit, and none was not finite.
- **Every control was swept.** More beads, a longer ring, or wider notches change the loudness by 8 dB or less. How long the beads settle changes it by much more on the maracas, as the sound itself becomes longer. The güiro's slowest strokes speak after 65 ms, because the first notch comes that late.
- **The hand alone plays them.** With no key, an LFO on the hand makes the sound, faster is louder, and a still hand is silent. Tests check this.

## Beside published measurements

**There is little to compare with.** Two regions were found for a güiro in a listening test, near 2.1 kHz and 4.2 to 4.5 kHz, and its main modes are there. Two pushes for each notch were measured on small wooden güiros, shaped like a frog, whose own modes are at 1100 to 3058 Hz. This one is a long gourd, and keeps the two higher regions. Where most of the sound of seeds and of steel shot lies is from the sources' descriptions. **Every other mode, ring time, and number of hits is a round number of our own:** the jingles, the bells, the tambourine's skin, and how many beads there are.

A real maraca may give fewer hits than the 3000 a second here. More and smaller hits were chosen because fewer, taller ones reached the limit when the controls moved at random.

## What was learned

1. **Draw the waits between hits in seconds.** A chance for each sample gives other hits at each sample rate. Waits in seconds give the same hits at all of them.
2. **More hits need less strength each.** Random hits add up as the root of their number. Evening out part of that keeps the number of beads from being a loudness control.
3. **These are struck instruments, not held ones.** The lab first read them 1.2 s after the key went down, when they were silent, and it applied the key's strength twice.
4. **An LFO runs from the start of a scene.** So each of these has two scenes, one for the keys and one, with `-hand` in its name, for the LFO and the random source.

## Sources

**Opened and read:** P. R. Cook and S. Lakatos, *Proc. WASPAA*, 2003 (not its code listing); P. R. Cook, 2002; S. Lakatos and others, *ARLO*, 2000; K. van den Doel and others, *Proc. SIGGRAPH*, 2001; K. Iwatsuki and H. Morikawa, *Journal of System Design and Dynamics* 2(2), 2008; US patents 5,659,143 and 6,049,034, in part.

**Named but not opened:** P. R. Cook, *Computer Music Journal* 21(3), 1997, which its site would not serve to us. The method is as Cook and Lakatos tell it. Also W. Gaver, 1993, and T. D. Rossing, 2000.

**Patents.** A search for patents by P. R. Cook filed before 2006 found none on this method, by their titles. The nearest is US 6,049,034, on a controller that drives a physical model, which ended in 2019. US 5,659,143 is about a shaker one holds in the hand, and is used only for what it says of the sound. US 2007/0118241, a media player one shakes, was abandoned.

**One thing needs the maintainer's decision** under rule 3 of [ADR-0087](../adr/0087-build-from-published-methods-free-of-known-patents.md). That a notch gives two pushes comes from a paper of 2008, less than 20 years old. It is a measured fact about the instrument. Our stick is worked out from the distance between notches and the speed, and not from the paper's model. No patent on it was looked for by itself. With one push for each notch, the question goes away.
