# Which parts of a held clarinet note move together?

30 December 2026. A second look at the [two cylindrical reeds](2026-12-28-clarinets.md) in the instrument lab. The earlier player here is [d67ae6c2e](https://github.com/brylie/Kudelma/commit/d67ae6c2e454b8199dc30f59ba971d2ea806ad59), after the [pressure study](2026-12-29-breath-and-harmonics.md).

Hold E2 on the bass clarinet. Listen for two notes inside that sound, the fifth harmonic near 412 Hz and the seventh near 577 Hz. They can grow together as the player blows harder. Can one also gain on the other while the whole note stays at the same level?

## Try the long notes

Render [six holds](../../crates/kudelma-lab/scenes/clarinet-holds.scene). Start at low volume. Each key stays down for 7.25 seconds. The pressure control stays at 50%. Endless air keeps the player from pausing for breath. Each part has one fixed gain so the notes sit at about the same level. Remove the `level` lines to compare their playing levels.

```sh
scratch=$(mktemp -d)
cargo run --release -p kudelma-lab -- render \
  crates/kudelma-lab/scenes/clarinet-holds.scene -o "$scratch"
cargo test -p kudelma-lab --lib sketch::tests::motion::clarinets -- --nocapture
```

| Start | Sounding note | Harmonics to follow | Frequencies, Hz |
|---:|---|---|---|
| 0 s | Bass clarinet, soft E2 | Third and fifth | 247, 412 |
| 8 s | Bass clarinet, medium E2 | Fifth and seventh | 412, 577 |
| 16 s | Bass clarinet, medium F3 | Fifth and seventh | 873, 1,222 |
| 24 s | Bass clarinet, loud C4 | Third and fifth | 785, 1,308 |
| 32 s | B flat clarinet, medium C4 | Third and fifth | 785, 1,308 |
| 40 s | B flat clarinet, loud C5 | Second and fourth | 1,047, 2,093 |

## Two ways a test can miss a steady tone

1. A player can breathe life into the level of a note while the balance of its harmonics stays fixed. Subtract the whole note's level in dB from each harmonic's level. A turn of the volume knob cancels out.
2. One moving filter can raise a harmonic by 2 dB and lower another by 1 dB on every push. Both shares now move. Yet knowing one still tells us exactly what the other is doing. Fit each harmonic's response to level, subtract that response and compare what remains.

[Farner and colleagues](https://www.pvv.ntnu.no/~farner/pub/pdf/farner06b-cmmr05.pdf) kept the envelope of clarinet playing while fixing the timbre. They reported a loss of naturalness. [Almeida and colleagues](https://www.phys.unsw.edu.au/jw/reprints/PlayingParameters.pdf) varied blowing pressure and the force of a mechanical lip separately. Both affected the sound. These experiments suggest testing the balance of the sound at a given level. The recordings here give us no direct measure of what the player did with her lip.

A correlation of +1 means the remaining changes follow each other in proportion. At −1 they mirror each other. Either can come from one movement. We use the absolute value to count both. A value near zero only rules out a strong straight-line link at the same instant. Hiss can also give a small value. Check the strength and motion of both tones as well.

## What changed on E2

On medium E2 the fifth and seventh harmonics used to follow each other even after allowing for the volume of the whole sound. Over the same portion of a note as in Iowa, their signed correlation at seed 1 went from +0.90 to −0.27. The recording gives −0.18. Other players take different paths. The median over five seeds went from +0.95 to +0.36. There is no single correct sign.

Soft E2 exposed a different failure. The fifth harmonic used to sit 47.9 dB below the whole note. It now sits 14.2 dB below, close to the recording's 13.2 dB. The seventh still sits 20.6 dB below, against 14.0 dB in Iowa. If we measured the movement of the old seventh, we would mostly measure hiss.

Take the eight semitones D2 to A2 at pp. Both the fifth and seventh are strong enough to follow on these notes in Iowa and in the new player. The pair failed the strength test on all eight in the old player. A first attempt brought back both harmonics but tied their changes together. In a trial over the bottom ten notes their typical correlation rose to +0.94. Keeping separate paths at the bell gave the following result.

| Quiet D2 to A2 | Fifth, dB below note | Seventh, dB below note | Movement of fifth, dB | Movement of seventh, dB | Signed correlation |
|---|---:|---:|---:|---:|---:|
| Recording | 14.38 | 19.59 | 0.207 | 0.323 | +0.38 |
| Lab | 14.32 | 20.34 | 0.210 | 0.317 | +0.48 |

## Across the range

The first three columns of numbers show how closely pairs follow one another after allowing for level. The last three show how much movement remains in each harmonic. Read both. Reducing the correlation by losing the sound of one of the harmonics would defeat the test.

| Instrument, strength | Notes | Correlation before | Now | Iowa | Movement before, dB | Now, dB | Iowa, dB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Bass, mf | 34 | 0.554 | 0.315 | 0.294 | 0.106 | 0.074 | 0.079 |
| Bass, ff | 34 | 0.626 | 0.325 | 0.375 | 0.096 | 0.077 | 0.088 |
| B flat, mf | 21 | 0.810 | 0.487 | 0.353 | 0.048 | 0.058 | 0.056 |
| B flat, ff | 25 | 0.597 | 0.364 | 0.410 | 0.040 | 0.053 | 0.053 |

Compare the distance from the recording for each note separately. Of the 68 medium and loud bass notes, 43 get closer on absolute correlation. The median distance falls from 0.253 to 0.109. On the B flat, 37 of 46 get closer and the median distance falls from 0.323 to 0.156. The median distances still fall on both instruments if we move the cut from 30 to 25 or 35 dB, or include even harmonics through the ninth.

On the bass at mf the typical absolute error in harmonic level falls from 2.21 to 1.76 dB and at ff from 2.73 to 1.96 dB. The B flat is still about 1.90 dB off at mf. At ff it loses ground, from 1.89 to 2.07 dB. The change in the balance through the register break differs from key to key in the recording. The smooth curve in the model misses some of those changes.

At pp very few notes have three strong odd harmonics in all three versions. Count the harmonics we can follow in Iowa instead. Of 94 on the bass, the previous model has 60 and the new one has 80. The B flat has all 52 in both versions. On the common harmonics, movement on the bass rises from 0.046 to 0.070 dB against 0.072 in Iowa. On the B flat it rises from 0.077 to 0.176 dB against 0.161. The quick changes of the whole note on the soft B flat are still too large, 0.344 dB against 0.238.

### Check the balance without a fit

Subtract the fifth harmonic's dB level from the seventh's. This cancels any common change in gain. Take the RMS of the quick changes in this difference. Keep the 32 bass keys where the first, third, fifth and seventh pass the strength test in all versions at the strength being compared. At mf this reading goes from 0.108 to 0.183 dB against 0.148 in Iowa. At ff it goes from 0.111 to 0.178 dB against 0.238. The model still makes too little distinction between the two strengths.

Also take pairs of readings 250, 380 or 500 ms apart where the whole note differs by at most 0.10 dB. Compare each harmonic's share in dB. Require at least eight pairs for a take. The median absolute change on the bass at mf falls from 0.379 to 0.328 dB. Iowa gives 0.165 dB. The changes over a fraction of a second can still be excessive even when the quick changes are close.

## Does the movement last?

The Iowa notes used here last 1.49 to 2.23 seconds. Test the lab separately with 12 seconds of Endless air. Play D flat 2, E2, G2, B2, D3, F3, A flat 3, C4, E4, G4 and B flat 4 on the bass. Play D3, G3, C4, E flat 4, G4, A4, C5, E5, A flat 5 and B5 on the B flat. With the three strengths and five seeds below, omitting soft E5 as in the recording comparison, that gives 310 holds.

Read six stretches of 1.45 seconds, starting at 0.45 seconds and spaced 1.95 seconds apart. Keep at least three odd harmonics clear in **every** stretch in both models. Take the median over pairs and then over takes. The last stretch starts at 10.20 seconds.

| Instrument, strength | Holds kept | First stretch before | Now | Last stretch before | Now |
|---|---:|---:|---:|---:|---:|
| Bass, mf | 55 of 55 | 0.615 | 0.326 | 0.599 | 0.376 |
| Bass, ff | 55 of 55 | 0.631 | 0.330 | 0.615 | 0.385 |
| B flat, mf | 34 of 50 | 0.780 | 0.481 | 0.785 | 0.504 |
| B flat, ff | 35 of 50 | 0.665 | 0.377 | 0.584 | 0.409 |

No soft hold had three strong odd harmonics all the way through in both versions. On soft E2 in the new player the fifth and seventh stay clear of the noise floor. Their signed correlation across the five seeds is +0.34 in the first stretch and +0.42 in the last. On medium E2 the last stretch goes from +0.93 to −0.03.

## How two paths change the tone

The [tube](../../crates/kudelma-lab/src/sketch/tube.rs) keeps 64 positions per period. At the [outlet](../../crates/kudelma-lab/src/sketch/reed.rs), add readings taken *d* positions either side of one period ago. On a sinusoid at harmonic *h*, their sum is the original wave times `2 cos(2π h d / 64)`. Each side cancels the phase shift of the other. The pair changes the sound sent to the listener. It adds no delay to the wave that drives the reed.

| Spacing on either side | First | Third | Fifth | Seventh |
|---|---:|---:|---:|---:|
| Bass, 11 | +0.94 | −1.99 | +1.27 | +0.58 |
| Bass, 14 | +0.39 | −1.11 | +1.66 | −1.96 |
| B flat, 8 | +1.41 | −1.41 | −1.41 | +1.41 |
| B flat, 12 | +0.77 | −1.85 | +1.85 | −0.77 |

The [player](../../crates/kudelma-lab/src/sketch/reed/player.rs) already moves the jaw, changes lip tension and brings the sound into focus at different speeds. The new pair gives these movements another way to reach the sound. They still share the vibration of one reed. No oscillator or random gain is added for any harmonic.

- On the low bass the two pairs push the first and third in the same directions. Take 40% of the quiet change at spacing 14 off the gain at spacing 11. The first barely changes. The fifth and seventh can still trade strength. In the middle register the speed of the change in focus matters as well as the opening.
- On a soft low note, changing what escapes from the tube could do little while the reflection inside it removed the upper harmonics on each return. Reduce the amount of the broader reflection, tapering the change away between 95 and 151 Hz. This lets a little of the reed pulse through too.
- On the B flat the pair at spacing 12 lets the third and fifth pull apart. Toward the top, both pairs oppose the third but almost cancel at the fifth. Applying both too early also took too much out of the fourth on C5. Give that change more weight high in the register.

The spacings are fits to the measured sound. They do not locate holes in an instrument. The [original study](2026-12-28-clarinets.md#sources) gives the sources for the reed and the returning wave.

## Repeat the comparison with recordings

Christine Bellomy played the [bass clarinet](https://theremin.music.uiowa.edu/MISbassclarinet.html) and [B flat clarinet](https://theremin.music.uiowa.edu/MISBbclarinet.html) in the University of Iowa anechoic chamber on 3 August 1998. Use the mono 44.1 kHz AIFF files at pp, mf and ff. The [collection terms](https://theremin.music.uiowa.edu/mis.html) allow this use. The recordings stay outside the program.

- Take the sounding semitones from D flat 2 to B flat 4 on the bass and D3 to B5 on the B flat. Read the actual pitches. The last note of `BassClarinet.pp.Db2C2.aiff` is C3. Use the first of the two E3s in `BassClarinet.pp.Db3B3.aiff`.
- Take 10 ms RMS readings. Keep those within 24 dB of each file's maximum. Split the notes where the distance between retained readings exceeds 120 ms. Take the run through the middle of each note within 4 dB of its 78th percentile tonal level. Trim away at least the first 350 ms and last 200 ms. Require 740 ms. Soft B flat 4 and E5 on the B flat fall out. That leaves 102 bass and 100 B flat notes. The notes last about two seconds. The middle portions last 0.75 to 1.69 seconds.
- Play the same durations in the lab at 48 kHz with the usual finite breath. Use velocities 0.25, 0.90 and 1 on the bass and 0.25, 0.68 and 1 on the B flat, as in the earlier comparisons. Use seeds 1, 47, 149, 531 and 3011. Keep the same part of each note in all versions.

### Follow the pitch before measuring level

Take one reading every 10 ms. First estimate pitch with a Hann window of 55 ms or four periods, whichever is longer. Find the strongest set of peaks within 85 cents of the expected pitch. Refine the estimate twice with the stronger harmonics carrying more weight. For the trim above, sum the peak powers through harmonic 63 or 10 kHz, whichever comes first.

Interpolate this pitch at each sample and add up cycles. Use cubic interpolation to read the waveform at equal steps of phase. Take the nearest even number of periods to 84 ms, with a minimum of eight. Each harmonic now falls on a known Fourier bin. Remove the weighted mean and apply a Hann window. Read the power in the centre bin and its two neighbours. Compare this with the total power in the same window. This keeps small changes of pitch from looking like changes of strength.

For each level in dB, subtract a centred triangular average with weights 1 through 26 and back to 1. Reflect the ends of the trace. Subtract the mean of what remains. Call the resulting change in the whole sound *v* and that in one harmonic *h*. Fit the slope `sum(v * h) / sum(v * v)` for that harmonic. Subtract the slope times *v* from *h*. Read the RMS of this remainder in dB and its correlation with the remainder at another harmonic.

Check the reader with a synthetic note containing the first, third and fifth in the amplitude ratio 1, 0.8, 0.25. Move the pitch by up to 12 cents and the common level by up to 3.3 dB. At E2, middle C and F sharp 5 each remainder stays below 0.001 dB. Give the fifth alone a sine of ±1 dB at 18 radians per second. The reader now finds about 0.60 dB of motion there.

### Which harmonics count?

Take the first five odd harmonics. Require a median level within 30 dB of the whole sound and at least 15 dB of clearance over the mean power halfway to either neighbour for 80% of the readings. Require a majority of seeds to pass. Use the same harmonics in the recording and both models. For a comparison of pairs, keep notes with at least three such harmonics. Where two carry almost all the energy, a gain in one's share almost forces a loss in the other.

Take the median over harmonics for movement and over pairs for absolute correlation. Then take the median over seeds and finally over notes. The same recordings informed the adjustments. This tests the fit to one player. It gives no estimate of the spread across people or instruments.

## Checks

The [lab tests](../../crates/kudelma-lab/src/sketch/tests/motion/clarinets.rs) need no recordings. Start each note from the scene without the preceding silence. Read from 4.5 to 6.9 seconds after the attack. Use the [same bands and 20 ms step](2026-12-29-breath-and-harmonics.md#checks) as the pressure tests. Subtract the average of readings 100 ms before and after each reading. Check the weakest level, motion left after fitting to volume and absolute correlation. A synthetic pair that mirrors a single change still gives −1. On medium E2 the fifth and seventh give −0.20. On F3 they give −0.30.

- At 48 kHz, sweep the eight controls on E2, F3, C4 and A4 on bass and D3, C4, C5 and A5 on B flat. At the middle three of eleven steps the largest pitch error is 3.4 cents. Outside that region the repetition finder reads 20.62 Hz on bass E2 with Flutter. Check a half-second spectrum at one second. There are peaks near 82, 247 and 412 Hz. The level near 20 Hz is more than 40 dB below the first.
- From D flat 2 to B flat 4 on the bass and D3 to C6 on the B flat, play every semitone at velocities 0.25 and 1 at 44.1, 48 and 96 kHz. On 414 notes the largest pitch error is 3.33 cents, the highest peak is 0.356 and the largest change in an octave band across sample rates is 1.343 dB. From middle C up the slowest start is 75 ms. The level rises at every step from velocity 0.05 to 1 in steps of 0.05 at normal pressure. The small 4 Hz push in the [pressure study](2026-12-29-breath-and-harmonics.md#put-a-small-change-into-the-air) raises level on all 69 keys at both 70% and 85%.
- Repeat the [36-seed test and eight-second holds](2026-12-29-breath-and-harmonics.md#checks). The largest error in 1,836 short notes is 4.012 cents. On 612 holds the 45,804 settled windows stay within 4.012 cents. Windows that include the return from a breath can read as much as 25.61 cents off. After the usual 300 ms to settle, the largest error after 96 intakes is 2.652 cents.
- Repeat the [wide pressure swing](2026-12-29-breath-and-harmonics.md#tuning-through-a-swell) on all 34 bass keys. At 0.4 Hz the largest errors over five seeds are 4.32 cents at velocity 0.68 and 3.61 at full velocity. At 0.82 Hz two of 170 plays at 0.68 go past five cents, reaching 5.38. The deep swing at low velocity can still nearly stop the reed. At 0.4 Hz with the quarter-peak cut, the largest errors are 10.17 cents at velocity 0.25 and 6.43 at 0.35.

### Cost and scenes

Of 55 instruments in the release report, the only changes outside cost and memory are on the two clarinets. Each takes 1,152 bytes for one voice. Under 20 seconds of random controls neither reaches the limit or produces a non-finite value. Peak levels are 0.472 on the bass and 0.652 on the B flat.

With 64 bass clarinets the [first revision](https://github.com/brylie/Kudelma/commit/4f698c95f9e03c47277467cb3fa9a4300c62d367) reached 16.01% of real time while other measurements ran. This exceeded the [16% limit](../design/physical-instruments.md#limits). The [tube](../../crates/kudelma-lab/src/sketch/tube.rs) visits every position on low notes, then every second or fourth position as the pitch rises. Giving the compiler a separate copy of the mouth calculation for each spacing cost more on a group of players. Pass the spacing to the same loop. It still fills in the same positions between readings.

Run `kudelma-lab report bass-clarinet reed flute` on both release builds at 48 kHz. Alternate which build runs first over five pairs. These are percentages of real time for 64 voices. The concert flute shares the tube.

| Instrument | Median before | Median now | Range now |
|---|---:|---:|---:|
| Bass clarinet | 16.32 | 13.00 | 12.93 to 13.66 |
| B flat clarinet | 15.06 | 11.69 | 11.42 to 12.63 |
| Concert flute | 14.05 | 13.20 | 13.17 to 13.33 |

For one voice the highest figures now are 0.226% for bass clarinet, 0.207% for B flat and 0.198% for flute. Across all 55 players the two reports agree on every number except timing. All 30 scenes keep exactly their native samples and exactly their WebAssembly samples. Also bend the pitch by up to 20 semitones in both directions while the pressure varies at 1.9 Hz. On these three instruments at 44.1, 48 and 96 kHz all 1,805,952 WebAssembly samples match across builds.

The [orchestra](../../crates/kudelma-lab/scenes/orchestra.scene), its [phase-driven version](../../crates/kudelma-lab/scenes/orchestra-turns.scene) and the [nine swells](../../crates/kudelma-lab/scenes/wind-swells.scene) have small changes of gain. Every part in the [seven earlier scenes](2026-12-29-breath-and-harmonics.md#cost-and-scenes) stays within 0.07 dB of its earlier K-weighted level. Those scenes and the six holds give identical samples in blocks of 128, one sample at a time and as the sum of the separate parts.

Compare native and WebAssembly renders of 30 scenes, 29,856,960 samples. The largest RMS difference relative to the native signal is 0.01543% on `orchestra-turns`. For `clarinet-holds` it is 0.000044%. The other 21 scenes without either clarinet keep their previous native samples.
