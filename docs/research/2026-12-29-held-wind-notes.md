# How a held wind note changes

29 December 2026. [Stage C](../product/instrument-catalogue.md#stage-c-breath) of [physical instruments](../design/physical-instruments.md). Brylie heard two differences between the first ocarina and a recording. The level hardly moved and there was little breath hiss. That led to a second look at the other winds. Does the level rise or fall over a breath? How much does it quiver as it does so? Which parts of the sound change most?

## Two ocarinas on the same C

Follow the first harmonic in 30 ms windows as in the [ocarina comparison](2026-12-28-air-jets.md#what-changed-after-listening). The middle 90% of its levels covered 0.13 dB in the first sketch, 2.43 dB in the recordings and 2.33 dB after changing the jet. These are medians over seven notes. Energy between harmonics was 54 dB below the first harmonic in the first sketch, 33 dB below in the takes and 31 dB below after the change. Room noise can contribute to that measurement too.

On C6 alone, the standard vessel in the recordings spans 8.83 dB and the small one 0.67 dB. Changing how far the air wanders helps a player get both. At first even the top of Breath movement gave only 4.34 dB on the standard C. Increasing the sensitivity brought that to 8.85 dB. A separate check on A4 with no rest before the note still gave only 5.33 dB. For this check use full velocity, Wind noise at zero and a three-second note. Measure the whole sound in 50 ms blocks starting 0.4 s into the note.

Above half travel, let a passing jet miss more of the edge. Keep the upper bound on the amount caught. At the lowest point on a normal breath the drive can fall to 0.204. This still clears the loss of 0.17. The extra dip changes neither the tuning calculation nor the air noise setting.

Try Standard, C6, velocity 1 and Wind noise 18%. At 50% movement the level still spans 2.33 dB. At 100% it spans 9.23 dB. Use seed 1 and start the three-second note at 0.1 s. Seeds 17, 47 and 343 give 6.8, 5.9 and 7.7 dB. The immediate A4 now gives 6.05 dB in the separate check. On Small, C6, try turning movement down. Keep the hiss the same while comparing the two vessels.

### When pitch drift looks like a change in volume

The first test above measures one frequency near the fundamental. It gets that frequency from half a second near the start and keeps it for the rest of the note. On the small vessel's high B, some of the recorded sound moves away from that frequency. The reading falls even while the sound holds its level.

Check the result two ways. Use the same 30 ms Hann windows, 5 ms apart, from 0.25 to 2.85 s into the note. Find the strongest peak within 13% of that first frequency on each window. Use a 4096 point transform and fit a parabola to the peak bin and its neighbours in dB. Also take the root mean square level of the whole sound with the same window weights. Compare the 95th and fifth percentiles as before.

| What the meter follows | First sketch, dB | Current sketch, dB | Takes, dB | Small B6 take alone, dB |
|---|---:|---:|---:|---:|
| One frequency | 0.13 | 2.33 | 2.43 | 4.28 |
| Moving fundamental | 0.13 | 2.32 | 2.29 | 1.76 |
| Whole sound | 0.13 | 2.38 | 2.28 | 1.75 |

The first three columns are medians over seven notes. They tell the same story about the first sketch. On high B the two later tests change which way to turn the movement control.

### Playing the same pitch with different amounts of air

Use the whole sound for level and the earlier [energy between harmonics](2026-12-28-air-jets.md#what-changed-after-listening) for air. For each of the seven notes try Breath movement and Wind noise in steps of 1% at 48 kHz. Use the key in the table with A4 at 440 Hz, velocity 1 and seed 1. Start a three-second note at 0.1 s. At each movement setting mix the dry and fully noisy renders in different proportions. Wind noise changes only that mix. Keep the pair with the smallest sum of the two squared differences in dB. Then render that setting in the lab and measure again.

| Vessel and note | Movement, % | Noise, % | Level span, take / lab, dB | Air, take / lab, dB |
|---|---:|---:|---:|---:|
| Standard A4 | 43 | 26 | 2.14 / 2.14 | −33.41 / −33.40 |
| Standard D5 | 47 | 23 | 2.28 / 2.32 | −33.31 / −33.35 |
| Standard A5 | 52 | 14 | 2.35 / 2.32 | −32.75 / −32.80 |
| Standard C6 | 97 | 88 | 8.48 / 8.47 | −20.57 / −20.59 |
| Small B flat 5 | 75 | 45 | 4.25 / 4.24 | −25.44 / −25.44 |
| Small C6 | 15 | 13 | 0.90 / 0.84 | −38.49 / −38.45 |
| Small B6 | 20 | 2 | 1.75 / 0.88 | −39.06 / −39.09 |

Small B6 still moved too little. Turning up Breath movement spread more sound around the main tone. Keep the two settings and vary the pressure too. In a scene add `random = breath 2.1 0.05`. The level span reached 1.86 dB and the air measured −38.84 dB. Pitch moved over 15.2 cents, against 26.9 cents in the take.

These settings describe individual performances. The lab has no table of settings per key. To check a different breath, repeat each note with seeds 17, 47 and 343. Keep the pressure variation on the last B. On these 21 repeats the mean absolute difference in level span fell from 1.55 dB at the usual settings to 0.50 dB. The difference in air fell from 4.98 to 0.25 dB. The largest remaining difference in span was 3.18 dB on Standard C6.

Matching those two numbers leaves other differences. Count only the energy between harmonics above 2 kHz, still relative to the fundamental. The mean absolute gap on the repeats was 4.16 dB. On Small B flat the pitch moved much less than in the recording. The clock of the jet, room noise and the player's timing all affect the comparison.

Try the two long Cs at 22.1 and 26.1 s in the [ocarina scene](../../crates/kudelma-lab/scenes/ocarina.scene). The jet has run longer before each attack so it makes different small movements. At 48 kHz the two average levels agree within 0.05 dB. The spans are 5.36 and 0.67 dB. In the runs at 44.1 and 96 kHz the first spans 5.27 and 7.33 dB and the second 0.71 and 0.89 dB.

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

### A flute with and without vibrato

The five flute comparisons above use straight notes. What should move when a player adds vibrato? N. H. Fletcher, [Acoustical correlates of flute performance technique](https://www.phys.unsw.edu.au/music/people/publications/Fletcher1975.pdf), 1975, section V and table I, reports that the levels of the upper harmonics can move much more than the first.

Compare [Sonja Feig's single flute notes](https://theremin.music.uiowa.edu/MISflute.html) with and without vibrato, University of Iowa Electronic Music Studios, April 2000, [unrestricted use](https://theremin.music.uiowa.edu/mis.html). Take all the notes in both sets of `Flute.vib` and `Flute.nonvib` files ending in `pp.B3B4.aiff`, `mf.B3B4.aiff`, `ff.B3B4.aiff` and `mf.C5B5.aiff`. That gives 51 notes each. The two sets are separate performances by one player. They can differ in more than the vibrato.

1. Split each file at gaps of at least 120 ms below 25 dB down from the loudest 10 ms window. Play each key for the length of the take with vibrato. Use velocity 0.25, 0.68 and 1 for pp, mf and ff. Use Soft for pp and for B3 and C4, otherwise Tongued. Start each note with seed 1.
2. Use shorter windows here to see each pulse. Take 64 ms Hann windows every 10 ms, with centres from 380 ms after the start to 220 ms before the end. Measure the whole level, the frequency of the first harmonic and the levels of the first six. Find each peak within 4.3% of its expected frequency. Fit a parabola to the three highest neighbouring readings in dB. Add the powers of harmonics two to six for the upper level.
3. Remove a quadratic trend from each trace. Fit a sine and cosine to each at rates from 3.5 to 7.5 Hz, every 0.025 Hz. Choose the rate with the largest mean of squared amplitudes divided by trace variance across the whole level, pitch in cents and upper level. A straight note can still give a small reading. The search alone cannot show whether a pulse is present.

Each column gives the median amplitude of the fitted wave, from the middle to a peak. These numbers measure the pulse alone. The earlier **span** includes the other changes in level and runs from low to high.

| Player | Whole level, dB | Pitch, cents | First, dB | Upper, dB |
|---|---:|---:|---:|---:|
| Iowa straight | 0.18 | 0.77 | 0.13 | 0.26 |
| Lab straight | 0.09 | 0.10 | 0.07 | 0.10 |
| Iowa with vibrato | 1.53 | 10.22 | 0.87 | 3.10 |
| First trial | 2.31 | 10.55 | 0.49 | 4.38 |
| Lab at 50% | 0.84 | 5.12 | 0.40 | 1.63 |
| Lab at 100% | 1.64 | 10.23 | 0.85 | 3.11 |

The median rate on the Iowa notes with vibrato was 4.875 Hz. The first trial bent the pitch and pulsed the pressure by 6.8% on every key. The upper harmonics swung too far on medium notes. Vary the pressure less near medium strength and on the upper keys. Let the pulse change how much air reaches the edge and how much of the upper harmonics radiate. Keep the pressure for the octave jump steady. The movement grows after the first 80 ms. The speed and depth follow the small changes already in the air. At zero the old straight notes stay the same.

On C4 at mf the pictures show the second harmonic changing strength over a steadier first in both cases. The lab has more sound between the upper harmonics. Its third is about 5 dB below the first, against 25 dB down in the recording. On A5 the first and upper levels move by nearly the same amount. The pulses stay more regular in the lab. For a check on different players, repeat at full depth with seeds 149, 521 and 4177. Across all four seeds the median pitch movement per set ranges from 9.85 to 10.53 cents and the upper movement from 2.86 to 3.11 dB.

Try [the flute scene](../../crates/kudelma-lab/scenes/flute.scene) from 14.2 s. The second C adds vibrato at 16.9 s. The two high As start at 19.6 and 22.3 s. At 44.1, 48 and 96 kHz the peak stayed under 0.42. On the two notes with vibrato the fitted level amplitudes stayed within 0.06 dB and the pitch amplitudes within 0.12 cents of the 48 kHz readings.

### Aiming the flute jet

The angle of the jet already changed the air returning to the pipe. On the low C above, the third harmonic stayed strong even when the second came close to the recording. Can the player change that balance while holding one key?

N. H. Fletcher and Lorna M. Douglas, [Harmonic generation in organ pipes, recorders, and flutes](https://www.phys.unsw.edu.au/music/people/publications/Fletcheretal1980.pdf), 1980, equations 2 and 4, give a way to estimate what changes as the lip of a pipe cuts the jet at different points. Write `t = tanh(offset / jet width)`. Divide the next three derivatives of the flow by the first. Apart from constant factors they vary as `t`, `1 − 3t²` and `t(2 − 3t²)`.

Use those shapes for the gains of the second harmonic, the sound from the edge and the fourth harmonic. The edge also carries higher harmonics, so this is an approximation. Let Jet angle take `t` from 0 to 0.8. Divide each gain by its value at 0.4 to keep the usual tone at 50%. That range is a choice for the sketch.

Try each angle from 0 to 100% in steps of ten. Use the same 51 keys and strengths as above, once straight and once at full vibrato. Compare up to the first 1.8 s of each take. Leave 380 ms at the start and 220 ms at the end of that interval. Take a 64 ms Hann window every 40 ms. Find the strongest bin of an 8192 point transform within 4.3% of each harmonic. Take the median level of each in dB. Subtract the first from each of the next three and bound each difference to −35 to +25 dB.

For each note choose the angle with the smallest mean absolute difference from the three recorded values. Require a peak under 0.5 and a root mean square level within 4 dB of the usual angle. The table gives the mean over the 51 notes. It measures the range available to the player. The sketch never picks an angle for a key.

| How the player aims | Straight, dB | Vibrato, dB |
|---|---:|---:|
| Usual 50% | 4.25 | 5.61 |
| Change the returning air alone | 3.06 | 4.27 |
| Also vary the second and the edge, with `t` up to 2/3 | 2.51 | 3.94 |
| Vary all three, with `t` up to 0.8 | 2.40 | 3.67 |

On C4 at mf with vibrato, moving from 50% to 90% takes the third harmonic from 4.4 to 20.6 dB below the first. The recording gives 24.3 dB below. The fourth remains strong at 7.7 dB below, against 14.7 dB below in the take. An angle that works on this note can make the second too strong on A4.

The first trial with all three gains reached a peak of 0.90. Reducing the level at both ends of a turn also cost the top notes over 7 dB. Keep that reduction for strong low notes and ease it out as the pitch rises. On a loud straight C7 at 48 kHz, moving from 50% to 100% then lost 0.59 dB instead of 7.15 dB. Measure root mean square level from 0.4 to 1.8 s.

Try all 38 keys at full strength for 1.9 s, the eleven angles, both ends of Vibrato, all four seeds and the three sample rates. The largest of 10032 peaks was 0.479 at 415.30 Hz, with Jet angle at 30% and full vibrato at 44.1 kHz.

From 25 s in the flute scene the jet moves from the usual aim to one side, back through the middle of the jet and out again. At 48 kHz the second harmonic stands 5.8 dB above the first at 26.25 s and 28.8 dB below it at 28.75 s. Both readings stay within 0.3 dB of these at 44.1 and 96 kHz.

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

Across the 3606 cases each peak was under 0.5. Sweep the 129 controls and check that each middle setting sounds. Run a 0.5 Hz LFO at half depth on each of the 98 controls without a choice list for a minute at 48 kHz. Use Endless except for the phase control, which needs Follow. Switch off the LFO and measure the last 375 ms of the next second. Pitch came back within 2.20 cents. No sample reached the limit or lost its finite value.

Run `kudelma-lab report --against` on the same M1 Pro at 48 kHz, first against `bfb67fd`, then against `main` at `6a130c0`. The 37 unchanged instruments kept their tuning, onset, levels, bands, memory and random test results. The four winds with unchanged sounds kept those results too, apart from 16 extra bytes each. The 20 s random runs gave no invalid or limited samples on any wind.

A wind player used 184 to 824 bytes. In the first release report a single player took 0.19 to 0.26% of real time and 64 took 11.65 to 15.77%. The most costly group in both reports was the bass clarinet. It took 15.01% in the second. Other work on the machine affects these times.

After adding flute vibrato, compare again with `3ecbfbd`. The 54 other instruments kept their sound and memory measurements. The flute uses 800 bytes, up from 752. At full depth, 64 flutes took 13.53% of real time. At zero vibrato the two reports gave 12.74 and 12.99%. The 408 renders of the 51 notes at five depths and three extra seeds at full depth stayed below 0.46 peak.

After changing the jet, compare with `1f07773` and with `6a130c0`. The 54 other instruments kept their results from the first and the 37 untouched instruments from the second, apart from timing. All 408 flute notes above still match sample for sample at the usual angle. One flute now uses 824 bytes. In the two runs 64 flutes took 13.25 and 12.88% of real time. The most costly wind group was 64 bass clarinets at 15.53%.

## Back to the group

Longer low notes lost level as the players eased off. In the [orchestra](../../crates/kudelma-lab/scenes/orchestra.scene), raise the bass clarinet and tenor saxophone by 1 dB, baritone by 2 dB and trombone and tuba by 3 dB. Between 24.03 and 24.30 s all 25 parts sound. The root mean square levels range from −36.88 dB for piccolo to −32.11 dB for ocarina, relative to a full scale sample of one.

Repeat the [five plays and buffer checks](2026-12-28-lips-and-bells.md#playing-together) with the final parts. The wind quintet and the orchestra in turns move the flute jet while playing. The sum of the separate parts and both buffer sizes still agree sample for sample. The longest 200 ms interval in the first orchestra took 51% of the time available, and in the second 48%. These wall times include interruptions by other work.

| Scene | Peak | Median time, % | 95th percentile of short intervals, % |
|---|---:|---:|---:|
| Wind quintet | 0.401 | 3.22 | 3.39 |
| Brass quintet | 0.473 | 3.58 | 3.69 |
| Orchestra | 0.388 | 9.46 | 9.91 |
| Orchestra in turns | 0.417 | 10.89 | 11.40 |
