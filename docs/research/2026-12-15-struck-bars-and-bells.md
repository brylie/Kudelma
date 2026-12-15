# Struck Bars and Bells: What Was Built and Measured

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-15.
- **Question:** do eight calculated instruments, from marimba to celesta, meet the limits of the [physical instruments specification](../design/physical-instruments.md#limits), and how do they compare with published measurements?
- **Follows:** [What the instrument lab found](2026-12-15-instrument-lab-findings.md).
- **Covers:** steps A1 and A2 of the [instrument catalogue](../product/instrument-catalogue.md#stage-a-things-that-ring-by-themselves).

Do not update this snapshot later; write a new one.

## Method

The instruments are sketches in `crates/loom-lab/src/sketch/solids.rs`, on the ring and the mallet in `sketch/ring.rs`. The numbers are from `loom-lab report`, `sweep`, and `render`, release build, on an Apple M1 Pro with other work running. The tolerances for loudness and sample rate were written into the [lab's specification](../design/instrument-lab.md#the-command) before the instruments were tuned.

**Nobody has listened yet.** Good numbers do not prove a good sound.

## The recipe

One model plays all eight. An instrument is a table of numbers.

1. **Modes.** Each partial is one decaying sine (modal synthesis, J. M. Adrien, 1991). It is a point that turns and shrinks, not the two-pole filter of `loom_dsp::modal`. That filter loses pitch in 32 bits at low notes and high sample rates, and changes level when its pitch moves.
2. **A mallet** pushes for a short time, as a raised cosine. The time gets shorter with speed to the power of -0.2, as H. Hertz found in 1882 for round bodies.
3. **The place** of the blow sets how much each mode takes, by the shape a free bar bends in.
4. **A mallet rests on the bar while it touches it,** and takes half of what still rings. Without this, a roll grows without end.
5. **Even loudness.** The model works out how loud each note will be, with the K-weighting of ITU-R BS.1770 over the first fifth of a second, and evens it out. A tube and a hard mallet still change the loudness.
6. **A pair of modes** that differ a little makes a bell beat. The louder one is the pitch.

### Two mallets compared

A full contact model solves the mallet and the bar together in each sample. The cheap one is a fixed pulse. A simulation of both, for three mallets, three bars, and two speeds, gave these shares of the first mode:

| Mallet | Bar | Speed | Touches for | Full model | Pulse of the same length |
|---|---:|---:|---:|---:|---:|
| Rubber, 30 g | 131 Hz | 2 m/s | 0.99 ms | 0.99 | 0.99 |
| Rubber, 30 g | 523 Hz | 2 m/s | 1.05 ms | 0.81 | 0.82 |
| Rubber, 30 g | 1047 Hz | 2 m/s | 1.21 ms | 0.20 | 0.31 |
| Soft, 30 g | 131 Hz | 0.5 m/s | 4.85 ms | 0.74 | 0.77 |
| Wood, 12 g | 1047 Hz | 2 m/s | 0.17 ms | 0.98 | 0.98 |

The pulse is within 0.05 in nearly every case. It is worst, by 0.11, for a medium mallet on a small bar. So the pulse stays.

The simulation also showed that the bar hardly changes how long a mallet touches it. Yet one mallet cannot wake the whole range: a soft one leaves a high bar silent. Players change mallets. The sketch does it for them, as the touch gets shorter for higher notes.

## Results

| Instrument | Range measured | Worst pitch error | Softest to loudest note | Highest peak of a note | Other sample rates | Random controls, peak | 64 copies | Memory of one |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Marimba | 65 to 2093 Hz | 0.0 cents | 1.0 dB | 0.33 | 0.1 dB | 0.37 | 2.6% | 0.3 KB |
| Xylophone | 349 to 4186 Hz | 0.0 | 5.1 dB | 0.27 | 0.8 dB | 0.35 | 2.6% | 0.3 KB |
| Vibraphone | 175 to 1397 Hz | 0.0 | 0.7 dB | 0.13 | 0.2 dB | 0.17 | 5.1% | 0.3 KB |
| Glockenspiel | 784 to 4186 Hz | 0.0 | 0.8 dB | 0.14 | 0.8 dB | 0.24 | 2.3% | 0.3 KB |
| Tubular bells | 262 to 698 Hz | 0.4 | 0.5 dB | 0.24 | 0.3 dB | 0.32 | 3.6% | 0.5 KB |
| Singing bowl | 82 to 440 Hz | 3.7 | 0.4 dB | 0.20 | 0.3 dB | 0.70 | 3.6% | 0.5 KB |
| Kalimba | 196 to 1047 Hz | 0.0 | 0.9 dB | 0.21 | 0.1 dB | 0.34 | 2.3% | 0.3 KB |
| Celesta | 262 to 4186 Hz | 0.0 | 0.9 dB | 0.17 | 0.5 dB | 0.25 | 2.3% | 0.3 KB |

- Every note speaks within 5 ms, soft and loud. No sample reached the limit, and none was not finite.
- **The earlier weakness is gone.** The old struck solid peaked at 0.36 at 110 Hz and 0.06 at 880 Hz.
- **Every control was swept.** The pitch holds at every value, with one exception: a singing bowl whose pair beats at 0.8 to 4 Hz reads up to 18 cents off at 82 Hz. Two tones that far apart pull the measurement between them. The louder one stays on the pitch.
- The xylophone's top note is 5 dB softer than the rest, since it rings for less than a tenth of a second. A louder one would pass half of full scale.

## Beside published measurements

| What | Published | Here |
|---|---|---|
| Marimba, partials of low bars | 1 : 3.92 : 9.24 : 16.27 : 24.22, one bar (J. Woodhouse, *Euphonics*, 3.3) | The same table |
| Marimba, small bars | Ratios fall toward 2.5 and 4.5 (Rossing, Yoo, and Morrison, 2004) | They slide the same way. The place where the slide starts is read from a figure. |
| Marimba, ring of modes 2 and 3 | A quarter and a tenth of mode 1 (Bork, 1995, as others quote it) | The same |
| Xylophone, second partial | 3, a twelfth up | 3.00 |
| Vibraphone, C4 | Falls by 1.2 nepers a second, 5.8 s for 60 dB (Wang and others, 2012) | 5.77 s |
| Glockenspiel | 2.71 for a real C6 plate (Gough, 2007); 2.76 in theory | 2.76 |
| Tubular bell | No mode at the pitch that is heard; modes 4, 5, and 6 near 2 : 3 : 4 (Hibbert, 2022, the mean of 233 tubes) | The same ratios |
| Singing bowl | 1 : 2.82 : 5.19 : 7.92 : 10.94 (Gołaś and Filipek, 2016) | The same |
| Kalimba | Second partial near 5.63, the mean of five tines (Chapman, 2006) | The same |

**Differences, and numbers nobody has measured for us:**

- No published touch time of a marimba mallet was found, nor the speed and depth of a vibraphone's motor. Ours are round numbers, as is the level of each partial.
- No decay time was found for tubular bells, singing bowls, the glockenspiel, or the celesta. Ours are round numbers. A recording with clear terms would settle them.
- The tubular bells use measured church tubes. Orchestral chimes may differ.
- Real bars also twist. Those modes are left out.
- The shapes for the place are those of a bar of even thickness. An arched bar bends nearly alike in its first mode, less so in the higher ones.

## What was learned

1. **Loudness needs the ear's weighting and time.** Evening out the peaks made short high notes too soft.
2. **The place belongs to the push, not to the sound.** When it scaled what is heard, moving it changed notes that already rang.
3. **Pairs must be unequal.** Two alike cancel to silence at each beat. Ours stand at 1 to 0.6.
4. **Any control that changes a level must do so in each sample.** A tube that opened once in 32 samples clicked. A test now checks every control.
5. **`loom-physical` is not needed for this family.** The ring and the mallet are two small algorithms, and an instrument is a table. Both fit `loom-dsp`, and the tables fit the module.

## Sources

**Opened and read:** T. D. Rossing, *Acoust. Sci. & Tech.* 22(3), 2001; T. D. Rossing, J. Yoo, and A. Morrison, *Acoust. Sci. & Tech.* 25(6), 2004; S. McAdams, A. Chaigne, and V. Roussarie, *JASA* 115, 2004; Wang and others, *ICSV* 19, 2012; F. Soares and others, *Tecniacústica*, 2022; W. A. Hibbert, "Modes of vibration of a tubular bell", 2024; C. Gough, "Musical Acoustics", *Springer Handbook of Acoustics*, 2007; D. Terwagne and J. W. M. Bush, *Nonlinearity* 24, 2011; A. Gołaś and R. Filipek, *Archives of Acoustics* 41(1), 2016; D. Chapman, *Canadian Acoustics* 34(3), 2006.

**Read only as a summary:** W. A. Hibbert, "Tubular bells", 2022; J. Woodhouse, *Euphonics*, sections 2.2, 3.2.2, and 3.3.

**Named but not opened:** J. M. Adrien, 1991; H. Hertz, 1882; A. Chaigne and V. Doutaut, *JASA* 101(1), 1997; I. Bork, *Applied Acoustics* 46, 1995; N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments*, 1998; P. M. Morse, *Vibration and Sound*, 1948. The methods they stand for were checked in the papers above, or by our own simulation and tests.

**Patents.** Modal synthesis and a pulse for a mallet are from before 1992. The measured tables newer than that are facts, not methods.

**Respect.** No source found calls a singing bowl restricted. The name is "Singing bowl", without "Tibetan", as its history is disputed. The kalimba is the modern instrument. The mbira dzavadzimu belongs to ceremonies, and stays out until someone from that tradition has been asked.
