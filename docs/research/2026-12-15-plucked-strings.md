# Plucked Strings: What Was Built and Measured

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-15. The order of body and string, and the patents, 2026-12-16.
- **Question:** do six calculated plucked strings meet the limits of the [physical instruments specification](../design/physical-instruments.md#limits), and how do they compare with published measurements?
- **Follows:** [Struck bars and bells](2026-12-15-struck-bars-and-bells.md).
- **Covers:** step A3 of the [instrument catalogue](../product/instrument-catalogue.md#stage-a-things-that-ring-by-themselves).

Do not update this snapshot later; write a new one.

## Method

The instruments are sketches in `crates/loom-lab/src/sketch/plucks.rs`, on the string in `sketch/string.rs`. The numbers are from `loom-lab report`, `sweep`, and `render`, and a small program that read the level of each partial from the rendered files. Release build, Apple M1 Pro, other work running.

**Nobody has listened yet.** Good numbers do not prove a good sound.

## The recipe

1. **The string** is a digital waveguide: a delay line one period long, with a one-pole loss filter and four all-pass filters for stiffness (Karplus and Strong, and Jaffe and Smith, 1983).
2. **The losses come from the string itself.** J. Woodhouse (2004) gives the loss of each partial from the tension, the stiffness, and three numbers: loss to the air, inside the material, and from bending. The filter has two poles and is fitted to three partials: the first, the one near 900 Hz, and the one near 2500 Hz.
3. **Two directions.** Each note is two strings, 0.08% apart in pitch. The second is quieter and rings 1.6 times as long. So a note beats slowly, and its end lasts.
4. **The pluck** is a rectangle. It is as wide as the pluck is far from the bridge, and a soft finger rounds its edges.
5. **The finger** first lands and stops the string, for 2 ms. Then it lets go.
6. **The body comes before the string.** The pluck goes through the body's answer, what comes out plucks the string, and the string's own wave is the sound. This is commuted synthesis (J. O. Smith, 1993). The answer is 24 ringing sines. The low ones are measured, where a measurement was found. The rest are a drawn lot, up to 5000 Hz on the kora, 6000 Hz on the nylon-string guitar and the harp, 7000 Hz on the lute, 8000 Hz on the koto, and 9000 Hz on the steel-string guitar, as Woodhouse found that only their statistics matter above about 1400 Hz.
7. **Techniques.** A harmonic is two plucks half a period apart, which leave no odd partials. A snap is the fastest release. A hand on the strings is more loss.

## Results

| Instrument | Range measured | Worst pitch error | Softest to loudest note | Highest peak of a note | Other sample rates | Random controls, peak | 64 copies | Memory of one |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Nylon-string guitar | 82 to 988 Hz | 0.4 cents | 2.0 dB | 0.40 | 0.1 dB | 0.43 | 9.5% | 18 KB |
| Harp | 65 to 3136 Hz | 0.4 | 3.2 dB | 0.39 | 1.1 dB | 0.44 | 9.4% | 18 KB |
| Steel-string guitar | 82 to 988 Hz | 0.5 | 1.4 dB | 0.43 | 0.1 dB | 0.46 | 9.5% | 18 KB |
| Lute | 98 to 784 Hz | 0.4 | 1.0 dB | 0.46 | 0.1 dB | 0.59 | 9.5% | 18 KB |
| Koto | 147 to 880 Hz | 0.4 | 0.5 dB | 0.48 | 0.4 dB | 0.51 | 9.5% | 18 KB |
| Kora | 87 to 880 Hz | 0.4 | 3.6 dB | 0.46 | 0.3 dB | 0.47 | 9.5% | 18 KB |

- The pitch is that of the first partial. A stiff string's partials are sharp, so the sound as a whole repeats a little higher: 1 to 5 cents at 196 Hz. Real strings do the same.
- No sample reached the limit, and none was not finite. The finger lands for 2 ms, and the note sounds after it.
- **Every control was swept.** The pitch holds at every value, with one exception: the koto's G3 under a hand at 90% or more. There the string is all but stopped, and what is left is the body's own mode at 190 Hz.

## What the new order changed

Both versions were built from the same numbers and measured by the same report. At fixed settings a string and a body give the same sound in either order, and the numbers agree: pitch, loudness, peaks, and the sample rates to the last digit shown, for all six.

Two things differ, and a player may notice both:

- **A string that is stopped takes the body's sound with it.** On the nylon-string guitar, 50 ms after the key is let go the sound was at −31 dB, and is now at −46 dB. Before, the body rang on for a few tenths of a second. On the lute and the koto the two are within 1 dB at that time.
- **Body is set by the pluck.** Turning it while a note rings is heard at the next note.

## Beside published measurements

Nylon strings alone, with no body, against what Woodhouse's equation and his measured table give:

| What | Published | Here |
|---|---|---|
| B3, first partial | 7.6 s from the equation, 5.6 s measured on a guitar near 247 Hz | 7.6 s |
| B3, ninth partial | 1.7 s measured | 1.4 s |
| B3, twentieth partial | 0.45 s | 0.34 s |
| E4, first and tenth partial | 5.9 s and 1.2 s | 5.9 s and 0.8 s |
| E2, first partial | 11.4 s | 11.4 s |
| E2, tenth partial | 9.3 s | 9.2 s |
| E4, stretch of the twentieth partial | 14.8 cents | 12.0 cents |

**Differences:**

- **The plain strings follow their losses less closely.** Those rise at once and then more slowly, which no filter that only falls can do. There the fit is one pole between the two points, up to 20% off below 2600 Hz, and more above. The wound strings are within 9%.
- **The stretch stops growing** above the point of the fit. Above about 3 kHz the partials of a low string come back towards whole multiples.
- The body does not take energy back from the string. Woodhouse's 5.6 s beside 7.6 s is that loss.

**Numbers nobody has measured for us.** No decay time was found for a harp, a lute, a koto, or a kora, no tension for a koto, and no body for a lute or a kora. Those strings use the size of string such an instrument has, with nylon's or gut's losses, and the bodies are round numbers of our own. The steel strings' losses are ours too. The harp and the koto have measured low body modes. The harp also has measured lengths and tensions.

## What was learned

1. **A finger must land before it plucks.** When the new note began on top of the old one, the start of high notes was cut in a way that depended on the sample rate, by up to 9 dB in one octave.
2. **A release with smooth edges needs no care with zeros.** A raised cosine has gaps in its spectrum. Two one-pole curves have none.
3. **The loudness of a note depends on which body modes its partials meet.** Working it out from the string, the pluck, and the body, for each semitone when the instrument is made, brought the spread from 8 dB to under 4 dB.
4. **Reading the delay line cost most.** Keeping the six weights while the pitch stands still took 64 copies from 14.4% to 9.3%.
5. **`loom-physical` is not needed here either.** The string and the body are two algorithms, and each instrument is a table of numbers.
6. **Two poles in the loss filter, not one.** This was the weakest instrument at the end of the stage. With one pole the tenth partial of the low E rang for 3.5 s, not 9.3 s, as one pole falls at once and then levels off, and a low string does the opposite. Two poles that can only fall, fitted to three partials, gave 9.2 s. The cost stayed near 9.5% for 64 copies.
7. **Reading between samples makes high notes duller at a low rate.** Near 8 kHz the six-point reading takes up to 128 dB a second off a note at 2093 Hz when the rate is 48 kHz, and 2 dB at 96 kHz. The loss filter now takes off less to make up for part of it. That brought the harp from 1.53 dB apart, which is over the lab's 1.5, to 1.13.

## Sources

**Opened and read:** J. Woodhouse, *Acta Acustica* 90, 2004, pp. 928 and 945, with its errata; J. Woodhouse, "Double decays", 2021; N. Lynch-Aird and J. Woodhouse, 2023; D. Chadefaux and others, *JASA* 131(1), 2012; J.-L. Le Carrou and others, *Acta Acustica* 93, 2007; V. Välimäki and others, 2004; E. Jansson, *Acoustics for Violin and Guitar Makers*, 2002; G. Weinreich, KTH lecture, 1990; R. Mores, *DAGA*, 2021; A. K. Coaldrake, *ICA*, 2019; Y. Ando, *Acoust. Sci. & Tech.*, 1993.

**Read only as a summary:** D. A. Russell, "Hummingbird", Penn State. J. O. Smith, *Physical Audio Signal Processing*, the pages on commuted synthesis, was read by a research agent.

**Named but not opened:** J. O. Smith, "Efficient synthesis of stringed musical instruments", *ICMC*, 1993; K. Karplus and A. Strong, 1983; D. A. Jaffe and J. O. Smith, 1983; S. A. Van Duyne and J. O. Smith, 1994; V. Välimäki and others, 1996; G. Weinreich, *JASA* 62(6), 1977. Our tests check the string against the theory directly: its pitch, its stretch, and its decay.

**Patents.** The string's methods are from 1983 to 1996, and the pluck and the losses follow measurements. One search for patents on the stiffness filters found none, which is not clearance. The search did turn up US 6,011,213, on plucked-string synthesis. It was filed on 1997-09-24, and Google Patents lists it as expired. That was read there on 2026-12-16. Its claims were read only as a summary.

**One patent changed the recipe.** US 8,530,736 (Yamaha, filed on 2011-12-02) is listed by Google Patents as active until 2031-12-02. It was found on 2026-12-16, after the first version of these sketches. Each of its three independent claims, 1, 5, and 6, was read there. Each has these parts:

1. A closed loop with a delay and a filter stands for the string, and an excitation goes into it.
2. From the wave in the loop, the force of the string on its support is worked out.
3. That force drives the body, worked out as the movement of each of its vibration modes.
4. The sound is worked out from those movements.

The first version had a loop followed by a body of modes, so it was close to all four. Under rules 2 and 5 of [ADR-0087](../adr/0087-build-from-published-methods-free-of-known-patents.md), it was replaced. Now the body shapes the pluck, no force is worked out from the loop, nothing in the body is driven by the loop, and the sound is the loop's wave.

**That order is older.** US 5,500,486 (Stanford, J. O. Smith, filed on 1993-07-13) claims a loop with a delay and a filter, and an excitation that holds the impulse response of the instrument's resonant part. Google Patents lists it as expired on 2013-07-13. Claim 1 was read there. Smith's online book describes the method too.

**The bowed string changed too.** A body cannot go before a bowed string, as a bow that slips does not answer in proportion. The lab's bowed sketch had a body of modes after the string. It now has a tone filter there: peaks, a dip, and two cuts in a row. US 5,157,218 (Yamaha, filed on 1990-07-26, listed as expired on 2010-07-26) describes a formant filter that takes the wave from the loop of a bowed string and stands for the instrument's body. The passages were read there.

**Newer patents near this one** were looked for on 2026-12-16, mostly among those that cite the three Stanford patents. None that was opened claims a body's answer in the pluck followed by a string's loop, and nothing else. The nearest is US 8,729,376 (Yamaha, filed on 2012-03-23, listed as active until 2032-07-10). All five of its claims were read. Each needs a stored recording of a natural instrument and a step that removes its weak parts. LoomDSP's strings use no recordings, so **a recorded pluck must not be added without a new check.** Others were seen only as a summary, such as US 11,094,307 (Casio) and US 8,754,316 (Yamaha, on strings that make each other ring). The search was by a few words and by citations. No patent office's own register and no Japanese, Chinese, or Korean text was searched.

This says what was read. It is not legal advice, and no search can prove that nothing else applies.

## The koto and the kora

Both come from living traditions, so their names, tunings, and techniques are taken from sources about those traditions.

- **Koto.** The scene uses *hirajōshi*, on the intervals of a web page on reading koto scores. Pressing the string behind the bridge raises the pitch by one to three semitones (Ando, 1993, and the same page), so a bend plays it. The other name sources use for a press after the pluck was not confirmed, and is not used.
- **Kora.** The scene uses the steps of *Silaba*, 200, 185, 115, 200, 200, 185, and 115 cents, from kora-music.com, which credits R. King. It plays no known piece. Playing is handed down in *jali* families. No source found calls a tuning or the instrument itself restricted, and none says it is not. **A player from that tradition should be asked before the module ships.**
