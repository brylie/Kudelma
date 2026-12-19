# Measuring an instrument in motion

Research snapshot, 19 December 2026. It follows the
[listening review](2026-12-19-acoustic-instrument-listening-review.md) and the
[reference plan](2026-12-19-acoustic-reference-plan.md), and it describes the
tools in the [acoustic review guide](../dev/acoustic-review.md) as they are
at this date. Every number here is a measurement of LoomDSP's own output.
No outside recording was fetched, heard, or measured for it.

## What the instruments are for

Four goals decide what is worth measuring:

1. **Light.** An instrument is a small program and a few numbers. It
   holds no recorded sound, and it costs little processor time.
2. **Beautiful.** People want to play it and to write for it.
3. **Easy to perform.** It answers the hand at once and in a way the
   player can learn.
4. **Dynamic.** A harder, softer, slower, or moving gesture changes the
   sound as it does on the real instrument, and not only its volume.

A waveform shows the first goal's cost and little else. A spectrogram
shows a single note well. Neither shows the fourth goal, since that is a
change between notes. So the tools now measure a note and also a row of
notes that differ in one thing.

## What is measured

| Question | Measure | Method and year |
|---|---|---|
| How fast does it speak? | Time for the 1 ms level to rise from a tenth to nine tenths of its highest | Rise time, as in Grey, *JASA* 61(5), 1977 |
| How bright is it? | Mean frequency weighted by power, 80 Hz to 12 kHz, in the attack and in the body | Spectral centroid: Grey and Gordon, *JASA* 63(5), 1978 |
| Is it a tone or a hiss? | Geometric mean of the power over its arithmetic mean, in decibels | Spectral flatness: Gray and Markel, *IEEE Trans. ASSP* 22(3), 1974 |
| Is it one event or many? | Hits a second, how uneven their spacing is, and how far their levels spread | Jumps of the short-time level: Schloss, Stanford report STAN-M-27, 1985 |
| Does a held note stay alive? | Rate and size of the strongest change of level from 1 to 20 Hz | One sine fitted at each rate through a Hann window (Harris, *Proc. IEEE* 66(1), 1978) |
| Does each harmonic move? | Spread of each harmonic's level over eleven windows | The review's motion test, already in use |
| Does the hand change the colour? | Level, brightness, and noise share of one note at six velocities | The measures above, on a ladder of notes |

Each is a few lines of arithmetic on the sound, with a test against a
made-up sound whose answer is known. The listening page shows them in a
table for every track, and `tracks.csv` holds them for a spreadsheet.

The lab already measures the single note more closely: pitch, each
harmonic over time, and the time each takes to fall by 60 dB
([instrument lab](../design/instrument-lab.md)). The review does not
repeat those.

## First result: how the 37 voices answer velocity

The tour plays one note of each voice at velocities 20, 40, 60, 80, 100,
and 127, and reads the first 300 ms of each from its onset. The ranges
below are the softest note against the hardest.

| Family | Level | Brightness |
|---|---|---|
| Eight bars and bells | 15 to 26 dB louder | 0.00 to 0.12 octaves higher |
| Six plucked strings | 16 to 17 dB louder | 0.04 to 0.18 octaves higher |
| Timpani, tom, bass, frame, and hand drums | 16 to 20 dB louder | 0.08 to 0.27 octaves higher |
| Snare drum | 19 dB louder | 2.4 octaves higher |
| Five shaken and scraped | 16 to 22 dB louder | within 0.03 octaves |
| Six bowed solo strings | 9 to 10 dB louder | within 0.13 octaves |
| Six string sections | 9 to 16 dB louder | five of six lower, by 0.18 to 0.63 octaves |

Three things stand out.

- **Most voices change volume and not colour.** The marimba, the
  vibraphone, the kalimba, and the singing bowl have the same brightness
  at every velocity, to the hertz, and the marimba and the kalimba keep
  it within 3 Hz in the first 30 ms too. On a struck bar a harder blow is a
  shorter contact, which reaches higher partials (Chaigne and Doutaut,
  "Numerical simulations of xylophones. I", *JASA* 101(1), 1997). The
  snare drum is the one voice where the hand clearly changes the colour.
- **The bowed solo strings have about half the level range of the
  others**, and two of them do not get louder at every step. The double
  bass reads -33.8, -30.2, -36.4, -27.1, -33.7, and -25.1 dBFS over the
  six velocities.
- **Five of the six sections read darker when played harder.** Most of
  that is the softest step alone. The violin section at velocity 20 is
  13 dB quieter than at 40, its noise share is 8 dB higher, and its
  brightness is 825 Hz against 484 Hz. From 40 to 127 it stays between
  484 and 534 Hz. So the softest note is mostly bow noise, and above it
  the colour does not follow the hand.

These are single notes at one pitch for each voice. They say where to
listen, and the listening decides.

## What to measure next

In the order that the goals suggest:

1. **A moving control during a held note.** The lab's scenes already
   move a control with an LFO or a random source, and its `sweep` reads
   one control over its range. The same ladder over a control, on the
   listening page, shows where a control does nothing and where it
   jumps.
2. **The cost.** Each tour case can carry the time its render took
   against the length of the sound, so a change that doubles the cost of
   a voice is seen in the same report as the change in its sound.
3. **A reference in the same table.** Once a recording is in the shared
   folder, the same measures run on it. The table then shows a voice and
   a real instrument side by side for attack time, brightness, noise
   share, and hits. The nine listed recordings cover the violin and the
   marimba. The [reference plan](2026-12-19-acoustic-reference-plan.md)
   names the next ones, and each is fetched only after its terms are
   read and the maintainer agrees.
4. **Hits against a measured shaker.** The count, spacing, and level
   spread of the hits describe a shaken instrument in three numbers.
   Published measurements of real ones give the target.

## The shared folder of recordings

A recording is fetched once, by hand, into one folder outside every
checkout. `LOOM_REFERENCES` names the folder. The repository holds only
the list: the name of each file, its hash, its credit, its terms, and its
address. `loom-lab references` says which files are there. No command
fetches anything, and no recording, and no part of one, enters the
repository.
