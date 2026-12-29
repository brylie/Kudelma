# How a held wind note changes

29 December 2026. [Stage C](../product/instrument-catalogue.md#stage-c-breath) of [physical instruments](../design/physical-instruments.md). Brylie heard two differences between the first ocarina and a recording. The level hardly moved and there was little breath hiss. That led to a second look at the other winds. Does the level rise or fall over a breath? How much does it quiver as it does so? Which parts of the sound change most?

## Two ocarinas on the same C

Follow the first harmonic in 30 ms windows as in the [ocarina comparison](2026-12-28-air-jets.md#what-changed-after-listening). The middle 90% of its levels covered 0.13 dB in the first sketch, 2.43 dB in the recordings and 2.33 dB after changing the jet. These are medians over seven notes. Energy between harmonics was 54 dB below the first harmonic in the first sketch, 33 dB below in the takes and 31 dB below after the change. Room noise can contribute to that measurement too.

On C6 alone, the standard vessel in the recordings spans 8.83 dB and the small one 0.67 dB. Changing how far the air wanders helps a player get both. At first even the top of Breath movement gave only 4.34 dB on the standard C. Increasing the sensitivity brought that to 8.85 dB. A separate check on A4 with no rest before the note still gave only 5.33 dB. For this check use full velocity, Wind noise at zero and a three-second note. Measure the whole sound in 50 ms blocks starting 0.4 s into the note.

Above half travel, let a passing jet miss more of the edge. Keep the upper bound on the amount caught. At the lowest point on a normal breath the drive can fall to 0.204. This still clears the loss of 0.17. The extra dip changes neither the tuning calculation nor the air noise setting.

Try Standard, C6, velocity 1 and Wind noise 18%. At 50% movement the level still spans 2.33 dB. At 100% it spans 9.23 dB. Use seed 1 and start the three-second note at 0.1 s. Seeds 17, 47 and 343 give 6.8, 5.9 and 7.7 dB. The immediate A4 now gives 6.05 dB in the separate check. On Small, C6, try turning movement down. Keep the hiss the same while comparing the two vessels.

## The same test for all the winds

Use the isolated notes from the studies of [clarinets](2026-12-28-clarinets.md), [air jets](2026-12-28-air-jets.md), [other reeds](2026-12-28-cones-and-reeds.md) and [brass](2026-12-28-lips-and-bells.md). Those studies give the recording credits and terms. Pair each take with a lab note of the same length and sounding pitch. Keep the stated dynamics and playing technique. The 127 pairs include one retuned duduk note. The sample sizes differ greatly. They give points of comparison for the sketches, with little evidence about how much two players of the same instrument might differ.

1. Render the models at 48 kHz. Keep the 86 Iowa clips at 44.1 kHz and the other 41 at 48 kHz. Omit the first 410 ms and the last 190 ms of each note from each aligned clip. This leaves the attack and release to the separate tests in the studies.
2. Take the root mean square of the **whole sound** with Hann weights in 160 ms windows about every 5 ms, stepping 220 or 240 samples at the two rates. Express each level in dB. **Span** is the difference between the 95th and fifth percentiles. A constant change of playback gain cancels out.
3. Fit a quadratic to each level trace by least squares. The change between its ends is the **trend**, with its sign. Subtract the curve before measuring the span again. Call the result **quiver**. This removes much of a steady swell or fade. It can also hide slow changes in a short clip.
4. For a check independent of that fit, take the median absolute change between levels 20 windows apart, about 100 ms. Repeat at 60 windows, about 300 ms.
5. Every fourth window, take the power spectrum in a 160 ms Hann window. Average those spectra over the same part of the note. The **centre** is the mean frequency weighted by power from 20 Hz to 16 kHz. Express its error as a percentage of the recorded centre.
6. Split the power at 125, 250, 500, 1000, 2000, 4000 and 8000 Hz. Take the smaller share of the pair in each band and add the eight shares to get **overlap**. Two notes with quite different harmonics inside the same band can still score 100%.

### One stream of air

Each entry is a median. The two span columns and the two quiver columns are in dB. For each error column, compare the two sounds of each pair first and take the absolute value. The last row gives equal weight to each pair.

| Instrument | Notes | Take span | Lab span | Take quiver | Lab quiver | Quiver error, dB | Centre error, % | Overlap, % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Clarinet | 3 | 0.49 | 0.26 | 0.37 | 0.28 | 0.09 | 7.15 | 97 |
| Bass clarinet | 4 | 1.08 | 1.66 | 0.25 | 0.18 | 0.05 | 13.85 | 83 |
| Concert flute | 5 | 2.11 | 2.03 | 0.78 | 0.76 | 0.39 | 2.52 | 98 |
| Piccolo | 4 | 1.70 | 1.61 | 1.44 | 1.00 | 0.56 | 9.46 | 96 |
| Soprano recorder | 5 | 1.79 | 1.47 | 1.68 | 1.44 | 1.33 | 0.37 | 99 |
| Ocarina | 7 | 1.77 | 1.71 | 1.61 | 1.57 | 0.36 | 0.31 | 100 |
| Pan flute | 11 | 3.26 | 3.56 | 1.82 | 2.80 | 1.62 | 5.36 | 98 |
| Oboe | 7 | 0.37 | 0.40 | 0.15 | 0.09 | 0.09 | 3.41 | 95 |
| Bassoon | 6 | 1.84 | 1.66 | 0.31 | 0.34 | 0.16 | 3.43 | 92 |
| Soprano saxophone | 8 | 1.47 | 1.52 | 0.84 | 0.58 | 0.36 | 11.47 | 89 |
| Alto saxophone | 9 | 2.19 | 1.99 | 0.71 | 0.66 | 0.20 | 7.39 | 84 |
| Tenor saxophone | 8 | 1.72 | 1.75 | 0.53 | 0.63 | 0.21 | 12.62 | 84 |
| Baritone saxophone | 5 | 2.70 | 2.78 | 0.63 | 0.46 | 0.28 | 3.85 | 74 |
| Duduk in A | 1 | 1.97 | 1.81 | 0.51 | 1.60 | 1.09 | 0.70 | 98 |
| Horn | 11 | 1.35 | 1.26 | 0.43 | 0.37 | 0.17 | 2.56 | 95 |
| Trumpet | 11 | 0.98 | 0.96 | 0.39 | 0.49 | 0.09 | 5.01 | 96 |
| Trombone | 11 | 3.71 | 3.34 | 0.73 | 0.77 | 0.47 | 4.94 | 91 |
| Tuba | 11 | 3.55 | 2.98 | 0.75 | 0.67 | 0.84 | 2.70 | 91 |
| All | 127 | 1.96 | 1.81 | 0.66 | 0.65 | 0.31 | 4.55 | 93 |

The two largest gaps in span are top C on the recorder (13.04 dB in the take and 2.52 dB in the sketch) and soft A4 on the flute (13.89 and 3.57 dB). On recorder E6 the quiver alone is 7.24 against 1.30 dB. On the pan flute many notes move too much. A close median can hide both problems.

### Four streams of air

Start each note on a fresh player. Repeat the 127 pairs with seeds 1, 17, 47 and 343. Keep the same recordings. These are 508 tests of how the model responds to a different stream of air. The recordings also guided the changes, so this is a check on those choices. New recordings would test how well the choices carry over.

| Median absolute difference per pair | Before, `bfb67fd` | After |
|---|---:|---:|
| Quiver, dB | 0.87 | 0.30 |
| Trend, dB | 1.38 | 0.95 |
| Span, dB | 0.61 | 0.60 |
| Centre, % | 5.01 | 4.54 |
| Change in 100 ms, dB | 0.22 | 0.07 |
| Change in 300 ms, dB | 0.35 | 0.17 |

With seed 1 alone the median absolute span error actually rose from 0.56 to 0.64 dB. The clearer gain is in how quickly the level moves. Over 100 ms the median movement was 0.41 dB before and 0.15 dB after. The takes give 0.18 dB.

## What changes the level

The older player picked a pressure to glide towards 6.5 times a second. Keep that pace on the clarinet, recorder, ocarina, pan flute and duduk. Give each other player a pace and a distance of its own. Start the first glide 150 ms into the sound. The horn, trumpet, trombone and oboe make two adjustments a second. The bass clarinet, bassoon and three higher saxophones make 2.25. The concert flute, baritone and tuba make 3.25. The piccolo makes five. These are choices for these takes. A random target keeps a regular adjustment from giving the same pulse over and over.

With Breathe, a second change depends on the share of the breath spent. The player eases off over roughly the first third. At the end of that time the trumpet has lost 8% of its initial support, the horn 12%, the trombone 40% and the tuba 47%. The bass clarinet and saxophones also ease off. Hold the last value through release so the next breath cannot lift the tail. Endless and Follow leave this part of the level to the player. The bassoon has its own settling time. It eases off more on the low notes. The low bass clarinet also lets a little more air through at the reed.

### Brightness on the baritone

The [earlier comparison](2026-12-28-cones-and-reeds.md#a-closer-look-at-the-baritone) followed the first half second after the attack. Slower pressure changes alone left all five held notes brighter than the recordings. Let the lip follow pressure with a time constant of 100 ms. As support falls below 94%, let the direct sound lose strength sooner than the body resonance. The mean absolute difference in centre over the held sound fell from 77 to 26 Hz.

| Sounding note | Recording, Hz | Lab, Hz |
|---|---:|---:|
| C2 | 432 | 462 |
| D2 | 567 | 589 |
| F2 | 877 | 858 |
| G2 | 792 | 838 |
| A2 | 608 | 620 |

Go back to the early part, 0.25 to 0.75 s into the sound. The mean error is 22 Hz and the first 14 harmonic levels differ by 3.68 dB on average. In the longer view of F2, the third and eighth harmonics still move together more than in the recording. Their correlation fell from 0.65 to 0.42, against 0.16. The recorded sixth and seventh move more independently too. Listen for this on the low F in the [baritone scene](../../crates/kudelma-lab/scenes/baritone-sax.scene).

### Pressure on the pan flute

The three largest differences in centre are on the pan flute. Keep the measured pitches, velocity 0.68 and Lip opening 50%. Raise Pressure from 54%. Measure the third harmonic relative to the first in 160 ms Hann windows every 10 ms. Sum power within 2% of each harmonic, with a minimum half width of 30 Hz. Take the median level difference. These extra settings are separate from the 127 comparisons.

| Note | Pressure | Third at 54%, dB | Third at higher pressure, dB | Take, dB | Centre at 54%, Hz | Centre at higher pressure, Hz | Take, Hz |
|---|---:|---:|---:|---:|---:|---:|---:|
| B4, 491.1 Hz | 88% | −14.31 | −3.79 | −3.41 | 550 | 850 | 1472 |
| E5, 654.9 Hz | 90% | −13.53 | −4.52 | −4.27 | 727 | 1073 | 1141 |
| B5, 962.4 Hz | 94% | −16.25 | −4.52 | −3.88 | 1042 | 1525 | 1538 |

On B4 the fifth is still 23 dB below the first, against 10 dB in the take. On B5 the centre comes close, but the span falls to 1.35 dB against 3.26 dB. Try adding a little breath vibrato while the pressure stays high.

### The same key with a different breath

In [A change of pressure](../../crates/kudelma-lab/scenes/wind-phrasing.scene), play each note twice with the same key, attack and velocity. On the first note of each pair keep the pressure control still. On the second, move it with part of a slow sine wave. Match the root mean square of the held sounds to within 0.2 dB.

We tried a range of speeds, depths and starting points on the wave. Choose by the direction of the level change, its size and the centre of the spectrum. These settings illustrate what a player can do with the controls. The 127 pairs above still use their original settings. The clock starts when the scene starts, so the air at the later entrances differs slightly from the air on a single note played at 0.1 s.

| Note | Repeat at, s | Fixed span, dB | Moving span, dB | Take span, dB | Moving quiver, dB | Take quiver, dB |
|---|---:|---:|---:|---:|---:|---:|
| Soft flute A4 | 3.04 | 3.57 | 14.58 | 13.89 | 1.79 | 3.89 |
| Recorder C7 | 10.87 | 2.53 | 13.17 | 13.04 | 6.28 | 6.45 |
| Recorder E6 | 18.10 | 1.39 | 9.60 | 9.34 | 6.69 | 7.24 |
| Tuba C2 | 24.59 | 1.97 | 6.73 | 7.06 | 0.18 | 1.84 |

On the recorder, C7 fades and E6 grows. As E6 grows, the second harmonic loses ground in the recording. Divide the held part into four equal intervals. In 160 ms Hann windows 15 ms apart, compare the peaks within 4% of the first and second harmonics. In the first interval the recorded second is 9 dB below the first. In the last it is 21 dB down. These are medians. In the sketch with moving pressure the gap stays near 11 dB. The flute and tuba still change too smoothly.

Render the scene again at 44.1 and 96 kHz. The span of each second note stayed within 0.17 dB of the 48 kHz result. The peak stayed below 0.31. At 48 kHz the sum of the eight parts and the renders in buffers of 1 and 128 samples agree exactly.

### When a brass player finds the next note

The [four brass players](2026-12-28-lips-and-bells.md) can slur to a neighbouring resonance. A wheel that wavers near the point of the jump kept taking them back and forth. With one threshold, each half cycle changed the note.

Try a horn on C4, trumpet on F4, trombone on B flat 3 and tuba on C3. Set Air supply to Endless. At 48 kHz, move Lip slur twice a second about +72% and then about −72%. Let it wander 1.5 percentage points either way. Check the pitch near each of the 16 extremes in four seconds. Use a 144 ms Hann window and find the pitch with the largest sum of square roots of spectral amplitudes at its first six harmonics. Count a switch when the pitch crosses half the distance to the next resonance.

Separate the two thresholds, as in O. H. Schmitt, [A thermionic trigger](https://doi.org/10.1088/0950-7671/15/1/305), 1938. Jump beyond 72% on either side. Stay on that note until the lip comes back to 68% or closer to the centre. The gap is a playing choice. A fresh attack checks the lip again. Keep the short glide and the phase of the wave through a slur.

All four instruments now stay on the new note after the first crossing in each direction. With a wider swing from 65% to 75% they still change on every half cycle. Repeat on the negative side with the same result. Check both boundaries, a new attack and a reversal at 44.1, 48 and 96 kHz in the lip tests.

## Checks after changing the players

Use the [same range checks](2026-12-28-air-jets.md#checks) on every changed instrument. Include both piccolo bores, all three trumpet bell settings and both vessels of the ocarina. Pool rates for the span at full velocity. Give the largest span of any one bore or bell setting and the combined span of the two vessels. Read onset from middle C up.

| Instrument | Cases | Cents | Onset, ms | Peak | Span, dB | Band, dB |
|---|---:|---:|---:|---:|---:|---:|
| Bass clarinet | 204 | 2.643 | 80 | 0.418 | 3.83 | 1.216 |
| Concert flute | 228 | 1.777 | 60 | 0.351 | 5.42 | 0.553 |
| Piccolo | 420 | 1.430 | 35 | 0.262 | 4.89 | 1.103 |
| Oboe | 210 | 1.790 | 55 | 0.336 | 5.39 | 0.173 |
| Bassoon | 246 | 1.300 | 45 | 0.333 | 4.80 | 0.130 |
| Soprano saxophone | 198 | 1.534 | 45 | 0.206 | 3.75 | 0.171 |
| Alto saxophone | 198 | 1.607 | 45 | 0.310 | 2.33 | 0.127 |
| Tenor saxophone | 198 | 1.210 | 50 | 0.252 | 4.18 | 0.156 |
| Baritone saxophone | 204 | 3.036 | 55 | 0.389 | 4.51 | 0.654 |
| Horn | 264 | 1.424 | 50 | 0.352 | 4.32 | 0.223 |
| Trumpet | 630 | 1.539 | 35 | 0.377 | 3.79 | 0.461 |
| Trombone | 198 | 1.219 | 65 | 0.350 | 1.29 | 0.778 |
| Tuba | 222 | 2.939 | 55 | 0.322 | 3.29 | 0.374 |
| Ocarina | 186 | 2.014 | 50 | 0.348 | 2.58 | 0.187 |

Across the 3606 cases each peak was under 0.5. Sweep the 128 controls and check that each middle setting sounds. Run a 0.5 Hz LFO at half depth on each of the 97 controls without a choice list for a minute at 48 kHz. Use Endless except for the phase control, which needs Follow. Switch off the LFO and measure the last 375 ms of the next second. Pitch came back within 2.20 cents. No sample reached the limit or lost its finite value.

Run `kudelma-lab report --against` on the same M1 Pro at 48 kHz, first against `bfb67fd`, then against `main` at `6a130c0`. The 37 unchanged instruments kept their tuning, onset, levels, bands, memory and random test results. The four winds with unchanged sounds kept those results too, apart from 16 extra bytes each. The 20 s random runs gave no invalid or limited samples on any wind.

A wind player used 184 to 824 bytes. In the first release report a single player took 0.19 to 0.26% of real time and 64 took 11.65 to 15.77%. The most costly group in both reports was the bass clarinet. It took 15.01% in the second. Other work on the machine affects these times.

## Back to the group

Longer low notes lost level as the players eased off. In the [orchestra](../../crates/kudelma-lab/scenes/orchestra.scene), raise the bass clarinet and tenor saxophone by 1 dB, baritone by 2 dB and trombone and tuba by 3 dB. Between 24.03 and 24.30 s all 25 parts sound. The root mean square levels range from −36.88 dB for piccolo to −32.11 dB for ocarina, relative to a full scale sample of one.

Repeat the [five plays and buffer checks](2026-12-28-lips-and-bells.md#playing-together) with the final parts. The sum of the separate parts and both buffer sizes still agree sample for sample. The longest 200 ms interval in the last scene took 28% of the time available.

| Scene | Peak | Median time, % | 95th percentile of short intervals, % |
|---|---:|---:|---:|
| Wind quintet | 0.402 | 3.11 | 3.26 |
| Brass quintet | 0.473 | 3.51 | 3.63 |
| Orchestra | 0.388 | 8.85 | 9.33 |
| Orchestra in turns | 0.419 | 10.45 | 10.87 |
