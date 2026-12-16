# The String Family: Violin, Viola, Cello, and Double Bass

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-16.
- **Question:** can one model play a whole family of sizes, with only its numbers changed?
- **Follows:** [Viola techniques](2026-12-16-viola-techniques.md).
- **Covers:** step B3 of the [instrument catalogue](../product/instrument-catalogue.md#the-order).

Do not update this snapshot later; write a new one.

## Method

The code is in `crates/loom-lab/src/sketch/fiddles.rs`, and the bodies are in `sketch/wood.rs`. The numbers are from `loom-lab report` and the tests. Release build, Apple M1 Pro, other work running. `string-family.scene` plays the open strings of each, and `string-quartet.scene` is a short piece for four players.

**Nobody has listened yet.** Good numbers do not prove a good sound.

## What sets one instrument apart

Four things: its range, its body, the length of its bow, and how long its strings ring. Techniques, controls, friction, and arm are the same for all.

**The weight of the string makes no difference.** The bow's weight is a share of the most the string bears. That limit goes with how heavy the string is, and so does the push a string needs to move. The two cancel. Setting all four viola strings to the same wave impedance changed no number in the report. So the table of impedances in the first viola is gone.

## Results

| What | Violin | Viola | Cello | Double bass | Limit |
|---|---:|---:|---:|---:|---|
| Range | G3 to C7 | C3 to A5 | C2 to A5 | E1 to G4 | |
| Pitch, seven notes | 2.8 cents | 0.9 | 0.8 | 0.3 | 5 cents |
| Time to speak from middle C up | 5 to 25 ms | 5 to 25 ms | 5 to 25 ms | 5 to 25 ms | 100 ms |
| Time to speak, lowest note | 25 ms | 50 ms | 135 ms | 215 ms | none |
| Softest to loudest note | 1.0 dB | 0.9 dB | 0.9 dB | 0.8 dB | 6 dB, as proposed |
| 44.1 and 96 kHz, worst octave | **3.1 dB** | **1.6 dB** | 1.1 dB | 0.4 dB | 1.5 dB, as proposed |
| Random controls, 20 s, peak | 0.76 | 0.78 | 0.66 | 0.93 | 1 |
| One voice | 0.21% | 0.21% | 0.21% | 0.21% | 0.3% |
| 64 voices | 11.4% | 11.4% | 11.3% | 11.4% | 16% |
| Memory of one | 17 KB | 17 KB | 17 KB | 17 KB | 64 KB |

A test also plays every second semitone of each range at 44.1, 48, and 96 kHz. All are within 5 cents.

**Two numbers miss a tolerance.** The violin's highest note has 3.1 dB more in the octave around 8 kHz at 96 kHz than at 48 kHz, and the viola at 659 Hz has 1.6 dB more. The 1.5 dB is the lab's own proposal, and it stays. About 1 dB comes from the body's highest cut, which falls too fast near half the sample rate.

## What was learned

1. **The grip must be the one of this sample.** The friction used the grip of the sample before. That made it lag by a sample more, which is a longer time at a lower rate. Now the bow works out the new grip first. The lag became the same time at each rate, and the cello and the bass then agreed within 1.1 dB.
2. **The correction of the pitch follows a law.** With that cure, the lateness of the slip grows with the square of the weight, and has one part that is a share of the period. A least-squares fit over five octaves and six weights leaves 1 cent (root mean square). The first viola had a cruder one.
3. **A high note bears less weight.** The friction's lag is a larger part of a short period. At 2,093 Hz and the usual weight the note was 10 cents flat. What the string bears now falls with the pitch, by half at 2,800 Hz.
4. **Hair that rests is quiet.** Rough hair also shook the string while it stuck. At 96 kHz that let go low strings too early, and the bass changed its sound by 4 dB in one octave. The roughness now acts only while the hair slides.
5. **A filter must not step as the pitch moves.** The string's loss was fitted at a whole-numbered partial. At 932 Hz the number changed, and the pitch jumped by 5 cents. Only a stiff string needs a whole number.
6. **The lab's player cost a third of one voice.** It moved every control at every sample. It now leaves controls at rest alone, with the same output.

These change the numbers of the viola in the two snapshots before this one.

**Numbers of our own:** the levels and widths of each body's peaks, the dip, and the cuts; the bridge's peak of the double bass; the lengths of the bows; and how long the strings ring.

## Not done

- No comparison with a recording.
- Vertical and sideways motion, and the wolf note of a cello, where the body pulls at the string. The body here only listens.
- The double bass with five strings, and its solo tuning.
- A player's hand: which string a note is played on.

## Sources

**Read:**

- A. W. Brown, *Acoustical Studies on the Flat-backed and Round-backed Double Bass*, dissertation, Vienna, 2004. Its table 6.1 has modes of violin, cello, and bass. It takes some from other authors, whom it names (Moral and Jansson, 1982; Bynum and Rossing, 1997). The 240 Hz brace is from its section 6.3.2.
- A. Zhang and J. Woodhouse, "Motion of the cello bridge", *JASA* 140(4), 2016, for the bridge of one cello, at about 1,200 Hz.

**Read by a research agent:** J. Woodhouse, *Euphonics*, section 5.3, for the violin's bridge hill, at about 2,300 Hz.

**Not found:** tensions of double bass strings, which turned out not to be needed, and the resonance of a double bass's bridge.

**Patents.** The method is the one of the viola, with other numbers. No new search was made.
