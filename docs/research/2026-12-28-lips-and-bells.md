# Lips, air and the bell

28 December 2026. [Stage C, step C4](../product/instrument-catalogue.md#stage-c-breath) of [physical instruments](../design/physical-instruments.md). A horn, a trumpet, a trombone and a tuba have different ways to change the length of the air column. Each has a player and a bell of its own.

The [held notes study](2026-12-29-held-wind-notes.md) covers the different ways the four players ease off and the new balance of the orchestra.

## Where the pulse comes from

The earlier brass sketch moved a mass against a spring and returned a pressure wave along a delay line. At 880 Hz it missed the pitch by 12 cents. Some settings reached the lab limit. The problem gets harder as the periods get shorter. We tried following a resonance and calculating how much air passes the lips at each point in its cycle.

1. Pressure opens the lips. The air in the mouthpiece pushes back. In Fletcher's simple case the pressure in the cup is proportional to the flow. Choose units so that the flow u runs from zero to one. The gap x and the flow then obey u = x √(1 − u). This is equation 7.2 with pressure and width included in the unit of opening.
2. Solve the quadratic. What we want is the shortfall from full flow. In these units, 1 − u = 4 / (√(x² + 4) + x)². This form keeps its accuracy when x is large. A test substitutes it back into the first equation.
3. Move the gap as a sine, x = a (1 − sin θ). The greater the opening a, the less time the lips spend nearly closed. A narrower pulse gives the upper harmonics more energy. A growing air mode sets the amplitude of the pulse. There is also air noise below the threshold of the mode.
4. Choose a from the square of a frequency divided by the note frequency. Near closure the opening varies with the square of the time from the peak. This choice lets the player keep roughly the same pulse duration across notes. Increasing the pressure or striking a firmer key narrows the pulse. The bell favours a broad region that depends on the instrument.

The simplifications have costs. We assume the lip and air column have already found a common frequency. Easing the lips bends the note. Passing a threshold with the lips selects the next resonance. The model glides continuously over the short break. It leaves out the details of finding a resonance, the travel of a steepening wave along each length of pipe and the times the player misses a note. The pulse shape, rates of change, response to playing and fits to the bells are our choices.

## How we compared

Use single notes from the University of Iowa Electronic Music Studios. The names below give sounding pitches. Use velocity 0.25 for pp, 0.68 for mf and 1 for ff. Separate each note at the quiet gap before the next, ease the edges over 12 ms and match levels for the listening comparison. Make a separate check of the cut ends. Taking a fixed amount of extra time after a note included part of the next one on horn. The measurements below use the corrected cuts.

Measure the power centroid over 0.25 to 0.75 s, with a Hann window. A low brass note can have a very weak fundamental. Around the expected pitch, find the frequency that gives the largest sum of energy in its first 16 harmonics. Read levels from the local peaks in dB relative to the strongest. The leading harmonic can change between adjacent notes.

For the variation in level, follow the first harmonic over the [same part of the note as for clarinet](2026-12-28-clarinets.md#a-second-pass-on-breath-and-the-attack) in 80 ms windows at 5 ms intervals. Compare the 95th and fifth percentiles. Use 200 ms windows for the energy between the harmonics and leave 25 Hz either side of each line. These numbers include changes in pitch, room noise and air. A very quiet first harmonic makes this ratio particularly sensitive. Use 10 ms windows for the rise and fall, between 30 and 6 dB below the strongest part of that note.

## Horn

A band near 480 Hz with a second pass for part of the sound gives a broad peak. At low C, around 65 Hz, the sixth and seventh harmonics stand out. At middle C the second often comes forward. Near the top, the first dominates. A light note lets more of the lowest mode through. This brought the first harmonic of soft C4 from 1 to 6 dB above the second. In the take it is 8 dB above.

The hand is a second way to move the pitch. Closing the hand further over the bell lowers a given resonance. It can lower the lower resonances by several semitones, and high ones by much less. On the way down the player can catch the next resonance up with the lips. Treat these as separate movements. In this sketch, closing the hand completely at middle C gives about 248 Hz. Slurring up with the bell open gives about 305 Hz. Cupping the hand weakens the sound. At the end of the travel a narrow gap lets the higher harmonics through. In the first attempt the stopped middle C was 2.5 dB louder than the open note. With the smaller opening it is about 2.5 dB quieter. There is no stopped note in the Iowa set to settle how bright this should be.

### Beside Jessica Wiskus's horn

Use `Horn.mf` on B flat 1, C2, G2, C4 and C5. From `Horn.pp` use C4 and A4. From `Horn.ff` use C3, C4, A4 and F5.

| Key | First four harmonics, take | Sketch | Centroid in Hz, take / sketch |
|---|---|---|---|
| C2 medium | −20 −14 −10 −4 | −19 −13 −8 −5 | 507 / 496 |
| C4 soft | 0 −8 −17 −27 | 0 −6 −20 −36 | 310 / 319 |
| C4 medium | −1 0 −9 −16 | 0 0 −8 −16 | 447 / 440 |
| C4 loud | −4 0 −5 −10 | −5 0 −5 −10 | 637 / 593 |
| A4 loud | 0 −6 −14 −17 | 0 −7 −14 −19 | 620 / 559 |

The pictures of medium C4 show the same pair of low harmonics. In the recording the upper harmonics grow more slowly, and the eighth changes level as the first two stay nearly still. The sketch keeps these lines too closely together.

In the first version, C2 rose in 30 ms, against 130 ms on the take. Slowing the rise on the lowest notes went too far at 260 ms. The revised bore gives 120 ms. Across the eleven notes the median release took 150 ms in the first attempt, 90 ms in the last, and 80 ms on the takes. The median variation in level is 1.19 dB against 1.06 dB. The energy between harmonics relative to the first is −33 dB against −29 dB. On B flat 1 the sketch still moves less than the take, 2.14 dB against 3.07.

## Trumpet

The bell peak lies much higher, near 1.3 kHz. A valve adds a fixed loop of pipe. To lower the pitch by a semitone, add a fraction 2^(1/12) − 1 of the open length. Use two semitones on the first valve, one on the second and three on the third. Lowering a note by another semitone when a valve is already down takes a little more pipe. On the B flat trumpet, first and third together leave the note 30 cents sharp. With all three down it is 54 cents sharp. A third valve slide adds twice the distance the finger moves. For an open length of about 1480 mm, 17.1 and 31.9 mm of travel correct those two combinations. The partly closed piston weakens the tone and lets more air noise through. The depth of this loss and the pitch between the stops need listening.

### Beside Aren Van Houzen's B flat trumpet

Without vibrato. Use E3, C4, E4, A4 and A5 at mf, C4 and C5 at pp, and A3, C4, C5 and C6 at ff.

| Key | First four harmonics, take | Sketch | Centroid in Hz, take / sketch |
|---|---|---|---|
| E3 medium | −20 −15 −7 −8 | −20 −14 −10 −7 | 1390 / 1319 |
| C4 soft | −20 −11 −9 −3 | −11 −6 −2 0 | 1230 / 1116 |
| C4 medium | −22 −9 −6 −2 | −16 −10 −5 −2 | 1311 / 1338 |
| C4 loud | −21 −9 −5 −1 | −17 −10 −6 −2 | 1374 / 1382 |
| A4 medium | −12 −4 0 −5 | −12 −4 0 −5 | 1392 / 1380 |
| C6 loud | 0 −6 −12 −23 | 0 −5 −14 −21 | 1487 / 1400 |

On the pictures of loud C4 the fifth harmonic stands out in both. The recording has more air early on. In the sketch the higher lines stay more even. On soft C4 the first is too strong by 9 dB. Across the eleven notes the median rise is 10 ms in both, the fall 30 against 20 ms, variation 0.97 against 1.01 dB and energy between harmonics −17 against −16 dB. A5 is much cleaner in the sketch, −31 against −23 dB.

### Mutes

Bertsch found that a straight mute brings out a band near 2 kHz and weakens one near 4 kHz. A cup mute has dips near 2.5 and 5 kHz. We give each a pair of filters and ease the change over 20 ms. On loud middle C the sketch loses about 13 dB with a straight mute and 11 dB with a cup mute. On soft middle C the losses are about 9 and 5 dB. The published losses were about 13 and 12 dB at fff and 7 and 5 dB at pp. The players, dynamics and measures of level differ. This checks the direction and rough size of the change.

With two filters for the open bell and two for the mute, 64 muted voices used 17 to 18% of real time. A single stronger bell resonance gives similar low harmonics and leaves room for the mutes. A held valve could also keep all controls gliding forever, as the last small change rounded away. Letting a glide settle after sixteen time constants keeps the controls still at their exact settings. With first and third held down and the slide out, 64 voices then took about 15.2% with either mute.

## Trombone

The U at the end of the slide moves both sides together. On a B flat tenor trombone with about 2960 mm of pipe, moving it 181 mm lowers the note by two semitones. At about 613 mm it lowers it by six. The trigger takes the air through a longer path and lowers first position a fourth. With that path in use, the same 181 mm lowers the note by about 152 cents. The slide moves continuously between positions. A few millimetres either way can give the note a vibrato. Closing a plunger over the bell takes away some of the upper harmonics and lowers the pitch slightly. Compare that change with the hand on the horn.

### Beside the Iowa tenor trombone

Use E2, C3, G3, C4 and A4 at mf, C3 and C4 at pp, and G2, C3, C4 and C5 at ff.

| Key | First four harmonics, take | Sketch | Centroid in Hz, take / sketch |
|---|---|---|---|
| E2 medium | −15 −5 −7 −4 | −13 −7 −4 −2 | 591 / 662 |
| C3 soft | −7 −8 0 −5 | −6 −2 0 0 | 461 / 497 |
| C3 medium | −10 −8 0 −3 | −11 −5 −2 0 | 737 / 778 |
| C3 loud | −11 −9 −2 −4 | −13 −6 −3 −1 | 1173 / 1184 |
| C4 loud | −8 −3 0 −3 | −7 −1 0 −1 | 1457 / 1372 |
| C5 loud | 0 0 −5 −9 | 0 −1 −5 −10 | 1040 / 998 |

On loud C4 the first broad bell peak put the centre of the spectrum at 1197 Hz. Letting a little more of the leading edge through at high pressures brought it up to 1372 Hz. On soft C4 the recording still has much more of the third harmonic. The first version rose in a median 20 ms, fell in 60 ms and had a level span of 0.99 dB. The recordings gave 100 ms, 250 ms and 2.43 dB. Slowing the rise across the board gave the right median but made some high notes take 160 ms to speak. Letting the short air columns fill more quickly brought all the notes from C4 up below 90 ms.

The picture of loud middle C showed another problem. At release, the high harmonics fell away but the lowest rose by 4 dB. The whole sound still got quieter. Let the player keep most of the opening while letting the pressure fall. The lowest harmonic now falls too. For this check follow that harmonic in 40 ms windows and compare its peak in the first 260 ms after key up with its average level over the preceding 80 ms. Across the eleven notes the final medians are 60 ms, 220 ms and 2.39 dB. The energy between harmonics is −19 dB against −18. The variation on loud C4 is only 2.71 dB against 4.90. The player in the recording tapers the note well before lifting off.

## Tuba

The player can slur down from the second resonance of an open C tuba to its **pedal C**. The second and higher harmonics establish the period even if hardly any sound comes out at the frequency of the note. On the way back up from the pedal, the nearest resonance is a whole octave away. Two broad filters near 454 Hz help the low pedal notes. Let a little more of the sound above the second filter through on loud notes. Below about 43 Hz, also take away some of the first harmonic. On pedal C the result puts the first harmonic 39 dB below the strongest, against 32 dB down in the first version.

The keyboard gives the sounding note. Try the low combinations from C2. The fourth valve takes it to G1. The first would lower the open instrument by a whole step. On top of the fourth it leaves F1 about 48 cents sharp. A fifth tuned to give a whole step on the longer tube gives F1 in tune. The sketch picks this long fifth from the possible tunings and gives the player the three valves needed to compare these fingerings. It leaves out a full fingering chart.

### Beside David Spies's tuba

Use C1, E1, C2, E2, G2, C3 and C4 at mf, G1, C2 and C3 at ff and G3 at pp. Some of the quietest low notes in the collection are near the noise floor. Use them with caution. Iowa names Spies's instrument as a CC tuba. The measurements do not identify which combination of valves he used on a given note.

| Key | First four harmonics, take | Sketch | Centroid in Hz, take / sketch |
|---|---|---|---|
| C1 medium | −39 −18 −11 −9 | −39 −21 −14 −10 | 430 / 399 |
| G1 loud | −30 −16 −11 −9 | −30 −18 −12 −7 | 725 / 644 |
| C2 loud | −25 −15 −10 −8 | −25 −13 −7 −3 | 694 / 660 |
| C3 medium | −8 −4 0 −4 | −9 −1 0 −3 | 403 / 402 |
| C3 loud | −15 −7 0 0 | −13 −3 0 0 | 636 / 623 |
| C4 medium | −2 0 −10 −20 | 0 −1 −9 −20 | 463 / 407 |

The two pictures of C1 show a broad group of closely spaced harmonics. The sketch falls away more slowly and shows more energy below 100 Hz. The lowest notes give a poor measure of level if we follow just the weak first harmonic. On medium C1 its span in the take is 10.14 dB. The whole sound varies by only 2.45 dB.

For tuba, take the mean square of the whole signal through a 160 ms Hann window every 5 ms. Use the same two percentiles as before. Use 320 ms spectra and exclude 12 Hz to each side of each harmonic. Compare the energy between the harmonics with the total from 20 Hz to 16 kHz. With these measures the first tuba varied by 1.96 dB and had −43 dB between harmonics. After increasing the motion and the air, the medians are 3.35 dB and −27 dB against 3.43 dB and −26 dB. Low C2 still moves much less, 2.28 dB against 6.62 dB at mf. Across the eleven notes the median rise is 50 ms against 40 ms and the fall is 190 ms against 220 ms.

An extra filter for the high end cost too much. Use the high output of the bell filter. Following a slur all the way to pedal C on 64 voices still took 16.3 to 16.4% of real time. Keeping the last pitch and the loss of air once the lip settles brought that down to 15.6%. If the slide between resonances reverses, the lip keeps moving.

## Checks

Follow the [same checks as for the other reeds](2026-12-28-cones-and-reeds.md#checks). The table gives the worst readings across all semitones, two strengths and three rates. Onset here is from C4 up. The time to speak is from the key press to within 6 dB of the strongest 5 ms of sound. The earlier rise and fall comparisons measure a different interval.

| Scene | Sounding range | Cents | Onset, ms | Peak | Span, dB | Band, dB |
|---|---|---:|---:|---:|---:|---:|
| [Horn](../../crates/kudelma-lab/scenes/horn.scene) | B flat 1 to F5 | 1.81 | 55 | 0.385 | 4.45 | 0.20 |
| [Trumpet](../../crates/kudelma-lab/scenes/trumpet.scene) | E3 to D6 | 1.77 | 35 | 0.406 | 3.16 | 0.48 |
| [Trombone](../../crates/kudelma-lab/scenes/trombone.scene) | E2 to C5 | 1.66 | 90 | 0.444 | 2.02 | 0.80 |
| [Tuba](../../crates/kudelma-lab/scenes/tuba.scene) | C1 to C4 | 3.09 | 70 | 0.449 | 4.16 | 0.53 |

Repeat the trumpet check with the straight mute and the cup mute. Both stay within 1.78 cents and 0.21 dB between rates. Sweep every control through eleven positions and move each continuous one separately for a minute at half a cycle per second. The pitches return within 1.4 cents at the normal settings. At the ends of the movements, a half valve chokes the note and a lip slur changes the register. A different technique needs a fresh attack. Each scene includes keyboard playing and movements from an LFO and a seeded random source.

At 48 kHz on the M1 Pro the release build took 0.20 to 0.26% of real time for one brass player. For 64 it took 14.04% on horn, 11.63% on trumpet, 15.53% on trombone and 15.14% on tuba. One player took 224 to 328 bytes. No player uses a table of recorded samples. The 20 s random runs gave no non-finite samples and none at the limit.

Compare the release report with `kudelma-lab report --against` on the same machine at `61f5e9e`. Four new entries replace the early brass sketch. All 51 other instruments kept their tuning, onset, levels, bands, random results and memory. No increase in cost crossed the threshold of the report. The 37 entries outside this stage also kept those sound and memory measurements against the report from main.

## Playing together

The [wind quintet](../../crates/kudelma-lab/scenes/wind-quintet.scene) passes a short figure from one player to another. In the [brass quintet](../../crates/kudelma-lab/scenes/brass-quintet.scene) the second trumpet plays with a cup mute. Give it 7 dB more gain than the first trumpet to keep the answer near the same level. The horn and trombone take up the figure.

The [orchestra](../../crates/kudelma-lab/scenes/orchestra.scene) has 18 winds, four bowed strings, harp, vibraphone and timpani. All 25 parts sound together at 24 seconds. The softest part still has a mean square level above −38 dB from 24.03 to 24.30 s. The [second scene](../../crates/kudelma-lab/scenes/orchestra-turns.scene) holds the opening keys for 24 seconds. Six LFOs lead groups of wind players through their breaths. Random movements change the reeds, lips and jets. The four bows keep moving as the wind players come in and out.

The first score had many small gaps. They made the player reserve a second voice for a dying note just as the next one started. Joining notes within a phrase and giving the players longer rests between phrases brought the number of copies in the first orchestra down from 51 to 29. Four of those 29 are for notes still ringing. The second orchestra uses 25.

| Scene | Peak | Median time, % | 95th percentile of short intervals, % |
|---|---:|---:|---:|
| Wind quintet | 0.390 | 3.48 | 5.18 |
| Brass quintet | 0.464 | 4.06 | 5.91 |
| Orchestra | 0.436 | 9.61 | 12.82 |
| Orchestra in turns | 0.361 | 11.60 | 17.46 |

Time five complete plays of each scene on the M1 Pro. Count only the calls to the lab player, in buffers of 128 samples at 48 kHz. Express wall time as a percentage of the time the sound takes to play. For the last column group the buffers into 200 ms intervals. Other work can interrupt the player. The longest intervals took 20% in the first orchestra and 41% in the second. During a full test run the median cost of that scene rose to 27%. The [engine budget](../product/non-functional-requirements.md) applies to a compiled patch. These are measurements of the lab player. The module versions still need that separate check.

Play each scene in buffers of 128 samples, then one sample at a time. Both runs gave exactly the same samples as the sum of the parts in file order. No sample reached the limit. The first run pointed to two changes. Beside the recorder and the ocarina, the [pan flute](2026-12-28-air-jets.md#a-closer-look-at-the-pan-flute) held its level too evenly. The [baritone saxophone](2026-12-28-cones-and-reeds.md#a-closer-look-at-the-baritone) lacked a bright band on low F. The table gives the repeat run with the new sounds. All 25 parts still sound together in the chord. The softest, piccolo, is at −36.9 dB in that interval.

Run `kudelma-lab report --against` on the same machine after both changes. The other 53 instruments kept their tuning, levels, onset, rate differences, random results and memory from `814add1`. The 37 unchanged instruments from `main` did too. Two timing increases did not repeat. Over five more runs for 64 tambourines the median went from 8.73% to 7.20%. Two more runs for 64 copies of the erhu took 13.94 and 13.95%, against 13.94 and 13.97% on `main`.

## Sources

- N. H. Fletcher, [The nonlinear physics of musical instruments](https://doi.org/10.1088/0034-4885/62/5/202), 1999. Section 3 on the growth of a mode and section 7 on the flow through the lips.
- J. Wolfe, University of New South Wales, [Brass instrument acoustics](https://www.phys.unsw.edu.au/jw/brassacoustics.html). Pedal notes, lengths of valve loops, tuning slides and the two sides of the trombone slide.
- M. Bertsch, [Trumpet Mutes](https://matthias-bertsch.at/Downloads/MB-PDF/1995e_MB-CAC-mutes.pdf), 32nd Czech Conference on Acoustics, 1995, pages 2 and 3. Level and spectrum with a cup and a straight mute.
- B. N. Weidner, Butler University, [Brass Techniques and Pedagogy](https://pressbooks.palni.org/brasstechniquesandpedagogy/), second edition. How a player uses the F attachment and plunger on a trombone and the long fifth valve on a tuba.
- For comparison with the horn, A. Watts, [Spectral analysis of the French horn and the hand-in-bell effect](https://courses.physics.illinois.edu/phys406/sp2017/NSF_REU_Reports/2009_reu/Adam_Watts/adamwatts_thesis.pdf), 2009, figure 14, and S. Yoshikawa and colleagues, [Nonlinear effects contributing to hand-stopping tones in a horn](https://doi.org/10.1121/1.4798669), 2013. The lower resonances change more with the hand. The stopped notes can have strong high harmonics. The sketch uses simple filters and a bend.
- University of Iowa Electronic Music Studios, [Musical Instrument Samples and terms of use](https://theremin.music.uiowa.edu/mis.html). The studio allows unrestricted use. [Horn](https://theremin.music.uiowa.edu/MISFrenchhorn.html), Jessica Wiskus, 1997. [B flat trumpet](https://theremin.music.uiowa.edu/MISBbtrumpet.html), Aren Van Houzen, 2003. [Tenor trombone](https://theremin.music.uiowa.edu/MIStenortrombone.html), player unnamed, 1997. [CC tuba](https://theremin.music.uiowa.edu/MIStuba.html), David Spies, 2003. Mono AIFF, 44.1 kHz. Only the individual tones enter the comparisons. No recording enters the program.
