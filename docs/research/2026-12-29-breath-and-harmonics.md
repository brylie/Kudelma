# Which harmonics follow a breath?

29 December 2026. A follow-up to the [trumpet study](2026-12-29-trumpet-pressure.md) in the instrument lab. The earlier player here is [7c3160466](https://github.com/brylie/Kudelma/commit/7c316046630ac80b876b62b27706cb79743708a3).

On an open horn, hold G3 and let the pressure fall from 86% to 42%. Bring it back up. On the way back the first harmonic falls about 3 dB while the sixth gains 10 dB. On trombone F3 the second stays within 1 dB and the thirteenth gains 8 dB. A single volume curve cannot do either.

## Try it

Render [nine swells](../../crates/kudelma-lab/scenes/wind-swells.scene) and the [held quintet](../../crates/kudelma-lab/scenes/brass-hold.scene). Start at low volume. In the first scene each player has five seconds. The key stays down through the dip and the next push. Listen again with the `lfo` lines removed. In the second scene the players make their own small changes at steady settings.

```sh
scratch=$(mktemp -d)
scenes=crates/kudelma-lab/scenes
cargo run --release -p kudelma-lab -- render \
  "$scenes/wind-swells.scene" "$scenes/brass-hold.scene" \
  "$scenes/brass-quintet.scene" -o "$scratch"
cargo test -p kudelma-lab --lib sketch::tests::motion -- --nocapture
```

| Start | Player and sounding note | What to follow |
|---:|---|---|
| 0 s | Horn in F, G3 | Weight passes from 196 Hz to the region above 1 kHz. |
| 5 s | Tenor trombone, F3 | Compare 349 Hz with the edge near 2,270 Hz. |
| 10 s | Tuba, C2 | Listen above the weak fundamental. The seventh near 458 Hz stands out. Compare it with the second. |
| 15 s | B flat clarinet, C4 | Follow the third against the first. The fifth nearly disappears in the dip. |
| 20 s | Bass clarinet, E2 | The third speaks well before the ninth reaches its usual share. |
| 25 s | Soprano saxophone, A4 | The strong octave gains on the first. |
| 30 s | Alto saxophone, A3 | The first two stay close together as the upper edge changes. |
| 35 s | Tenor saxophone, E3 | The third comes about 2 dB short of the second, then recedes. |
| 40 s | Baritone saxophone, G2 | Follow the harmonics on either side of 700 Hz. |

### Can a volume curve do this?

Take each part alone, with seed 1. In one, leave the pressure at 64%. In the other, play the swell as written. Make the first take follow every change in level of the second.

At 48 kHz, square each [K-weighted](../../crates/kudelma-dsp/src/loudness.rs) signal. Smooth the power four times with a centred average over 1,537 samples. Multiply the first take by the square root of the ratio of the two curves. Measure again and apply the remaining difference twice. Take 0.30 to 4.05 seconds of each note's slot with a 45 ms fade at each end. Match the overall K-weighted level. Checking every 10 ms with a 100 ms Hann window, the differences across all nine pairs stay under 0.050 dB. With a rectangular window they stay under 0.22 dB.

Follow each pair of harmonics in 50 ms windows. Subtract the lower harmonic's level from the higher one's in dB. Compare that difference near the dip at 1.875 seconds and the crest at 3.125 seconds. The table gives the change from dip to crest, then the full distance between the highest and lowest readings along the way.

| Player | Higher against lower | Volume curve, dB | Breath, dB | Full range with breath, dB |
|---|---|---:|---:|---:|
| Horn | 6 against 1 | +0.3 | +13.4 | 13.8 |
| Trombone | 13 against 2 | −0.3 | +8.2 | 8.7 |
| Tuba | 18 against 2 | +2.1 | +21.0 | 21.9 |
| B flat clarinet | 3 against 1 | −0.4 | +19.2 | 19.7 |
| Bass clarinet | 9 against 3 | −0.3 | +19.7 | 21.3 |
| Soprano saxophone | 2 against 1 | +0.3 | +1.8 | 2.4 |
| Alto saxophone | 11 against 1 | +1.9 | +10.5 | 11.6 |
| Tenor saxophone | 3 against 2 | −0.7 | +0.2 | 3.1 |
| Baritone saxophone | 7 against 3 | −1.4 | +4.7 | 5.3 |

The player still makes small movements in the take with the steady pressure control. On the tenor, comparing just the two ends misses the third harmonic moving up and coming back. On the tuba the eighteenth rises from 33 dB below the tonal level to 18 dB below it. The second loses 6 dB against the same level.

## Put a small change into the air

A note can move at a steady setting and still ignore the player. The earlier horn ran out of room for the lips to respond. On the saxophones, one limit stopped changes in colour above a moderate pressure. A second limit reduced the drive well before the reed closed. At 85% pressure every one of the 133 saxophone keys got quieter on a small push.

Repeat the [trumpet test](2026-12-29-trumpet-pressure.md#where-the-pressure-stopped-working) at 48 kHz. Use velocity 1, seed 1 and endless air. Add a 4 Hz sine of ±1.2 percentage points to the pressure. Subtract the levels in dB of a second run without the sine. Keep the seed and the playing time fixed. This cancels much of the movement the player makes in both takes.

Read every 20 ms from 500 ms for eight cycles. Use a Hann window of at least 40 ms and eight periods rounded up to a power of two. Read up to 24 harmonics below 12 kHz. Sum the power within 0.34 of a harmonic spacing on either side of each nominal harmonic. Multiply each difference by twice the sine at the centre of its window and take the mean. This gives the part of the change in step with the pressure. A delayed response can have a small value here. Repeat with the cosine to find the other component.

| At 70%, dB | Whole note before | Whole note now | Harmonic numbers | Change at each harmonic now, dB |
|---|---:|---:|---|---|
| Horn G3 | 0.000 | 0.041 | 1, 2, 6 | −0.022, 0.036, 0.061 |
| Trombone F3 | 0.005 | 0.039 | 2, 5, 13 | 0.016, 0.026, 0.053 |
| Tuba C2 | 0.001 | 0.046 | 2, 7, 18 | 0.032, 0.038, 0.060 |
| B flat C4 | 0.002 | 0.055 | 1, 2, 5 | 0.004, 0.120, 0.117 |
| Bass E2 | −0.019 | 0.061 | 3, 5, 9 | 0.023, 0.060, 0.084 |
| Soprano A4 | 0.000 | 0.074 | 1, 2, 7 | 0.037, 0.079, 0.118 |
| Alto A3 | 0.000 | 0.055 | 1, 2, 11 | 0.040, 0.065, 0.111 |
| Tenor E3 | 0.000 | 0.039 | 2, 3, 8 | 0.015, 0.091, 0.075 |
| Baritone G2 | 0.000 | 0.055 | 3, 4, 7 | 0.029, 0.053, 0.068 |

On the tenor the third responds more than the eighth. On the B flat clarinet the second responds as much as the fifth, though it is about 18 dB weaker. The changes here come from a small push. The scene uses a much wider change. For the opening example, compare the windows closest to 1.875 and 3.125 seconds into each turn. The tenor also changes direction between those two windows. About 2.35 seconds in, the third is at its closest to the second.

The [tests](../../crates/kudelma-lab/src/sketch/tests/motion/pressure.rs) include a sharper return. Drop from 70% to 42% at 600 ms and return at 1.1 s without striking again. Start one window 20 ms after the return and one 440 ms after it. The horn's upper edge keeps building. The trombone has already regained most of its balance. On tenor E3 the third passes the second and then falls back below it.


## What each instrument does with the air

The [trumpet](2026-12-29-trumpet-pressure.md#how-one-breath-reaches-several-bands) and [bowed strings](../../crates/kudelma-dsp/src/bowed/wood.rs) suggested two useful tests. Let the vibration that drives the instrument change the sound it radiates. Then follow the harmonics on both sides of a resonance. The centre of the spectrum alone cannot tell which one moved.

The [common part](../../crates/kudelma-lab/src/sketch/air.rs) reads the energy in a vibrating mode twice. One reading follows the vibration quickly and the other takes longer. Their difference picks up a push or retreat, even in the middle of a note. Where the drive used to hit a ceiling, a curve rolls it off gradually. Above the knee an extra amount *x* with room *r* to spare gives *rx/(r+x)* more drive. It starts with slope one. The margin gets smaller as the player blows harder.

### Brass

[Myers and colleagues](https://pubmed.ncbi.nlm.nih.gov/22280689/) measured how the shape and size of the tube affect the growth of high harmonics. In the lab the lips make a pulse. Its width and edge change, and the vibrating air meets a different response at each bell. The moving peaks are fits to the radiated sound. They give no estimate of the change in dimensions of a real bell.

- On the [horn](../../crates/kudelma-lab/src/sketch/horn.rs) the two readings of lip energy take 10 and 73 ms. A peak near 480 Hz moves against a fixed one. The hand can close the opening. Near middle C the delayed reflection could reverse which harmonic gained. Reduce its share where the first two already trade weight.
- On the [trombone](../../crates/kudelma-lab/src/sketch/trombone.rs) the edge at the bell follows the faster reading, 8 ms. The body takes 97 ms. The broad peak is near 756 Hz. [Boutin and colleagues](https://pubmed.ncbi.nlm.nih.gov/25786934/) found that the lips themselves displace appreciable air low down. The sketch adds a small component at the frequency of the swinging lip. A strong breath also changes the [air between harmonics](#air-between-harmonics).
- On the [tuba](../../crates/kudelma-lab/src/sketch/tuba.rs) the readings take 16 and 78 ms. The bell near 454 Hz follows the narrowing of the pulse. On the pedal notes leave room for the opening to change and keep the first harmonic weak.

### The quiet horn

A pulse with one control for its width can move several harmonics together. On the high, quiet horn the octave and the third also need to move past each other. Let *x* be the sinusoidal lip position, from −1 to 1. Correct the part of the sound made by the lip's displacement in two ways.

- An uneven stroke adds a term proportional to `2x² − 1`. Subtracting one removes the mean. Let this bend develop as the player settles into the note. Near middle C the octave can then come forward and fall back.
- On a tight lip the extremes of the stroke also bend. Use `x³ − 3x/4`. For a sinusoid the part of the cube at the original frequency is `3x/4`. Subtract it so changing the third leaves the drive at the first harmonic alone.

Both terms use the player's current lip position and amplitude. Both enter before the reflection and bell. The fit lets tension move a peak while the opening and pressure change the pulse. These are fits to the radiated sound. We have no measurements of the player's lip displacement.

### Clarinets

[Almeida and colleagues](https://www.phys.unsw.edu.au/jw/reprints/PlayingParameters.pdf) varied lip force and pressure separately. With a light enough lip, higher harmonics can gain faster than the whole note. Beyond the playing range the reed can close. In their [attack measurements](https://www.phys.unsw.edu.au/jw/reprints/ICSV26_Almeida_Transients.pdf) the upper components sometimes fell at first.

The [clarinets](../../crates/kudelma-lab/src/sketch/reed.rs) already have a returning wave. Follow the absolute pressure in the bore and smooth it again, at 10 and 38 ms on the B flat and 16 and 78 ms on the bass. The reed resists a push more as the opening narrows. Keep the final closure. The changing pressure colours the air at the gap and the wave leaving the bore.

A sample of the returning wave minus the average of its two neighbours at distance *d* has gain `1 − cos(2πhd/N)` at harmonic *h* of a wave with period *N*. Choose five steps on the B flat and three on the bass. Vary that share as the reed moves. Adding samples half a period apart instead cancels odd harmonics. The B flat uses that path to change the even harmonics in the upper register. On the bass the upper part of the pulse comes through as the tube fills. A quick repeat can start with some of the previous vibration left.

On the bass the broad peak at the gap can move with the focus of the lips as well as their speed. The reed pulse follows the same small variations in breath as the pressure does. It need not wait for another trip through the bore. On the B flat, giving the pulse that extra movement increased the error on slow swells. Leave the two responses separate.

#### Keep the bottom of the swell in tune

A change in brightness also changes timing. On a low bass clarinet it could pull the note down as the higher harmonics fell away, then sharp as they returned. Listen across the dip at 1.875 seconds. The wave inside the tube can keep its period through that dip.

Here is the calculation for the [bell](../../crates/kudelma-lab/src/sketch/reed/player.rs). Write *s* for the share used to update the running mean and *t* for the gain of the bright part. With *z*⁻¹ for one sample of delay, the response is

```text
1 + t (1 − z⁻¹) / (1 − (1 − s) z⁻¹)
```

At the fundamental *f*, put `u = tan(π f / rate)` using the rate inside the bell. The response above becomes `(1 + i A u) / (1 + i B u)` with `A = 2(1 + t)/s − 1` and `B = 2/s − 1`. Only the numerator changes phase as the shelf rises. Its phase is `atan(A u)`.

Pass the combined tone through `(a + z⁻¹) / (1 + a z⁻¹)`. At a fixed setting this leaves the amplitude of every harmonic alone. With `a = (1 − d)/(1 + d)` its phase is `−2 atan(d u)`. The half-angle formula gives `d = A / (1 + sqrt(1 + (A u)²))` to cancel the varying part at the fundamental. Choose *a* at the same time as the brightness and interpolate both. The bell still changes its balance and the player still bends the pitch.

Use the full correction up to 380 Hz from velocity 0.50 up. Ease *d* back to one by 435 Hz where the third harmonic drives a second path. Do the same as velocity falls to 0.25. At one, the filter delays the whole tone by one sample. Close to the threshold, the reed can fall quiet and speak again. Applying the full correction through that new attack made pitch less steady.

### Saxophones

[Li and colleagues](https://newt.phys.unsw.edu.au/jw/reprints/SMACtimbre.pdf) found shifts in the spectral peaks as players changed the shape of the mouth. The [four saxophones](../../crates/kudelma-lab/src/sketch/saxophone/player/pressure.rs) let the opening, the slope of the pulse, the first two modes and the peak in the mouth move separately. The speed of a movement comes from the derivative of the same smooth path as the position. A player can pass through the same position in two directions.

On soprano and alto the energy in the cone takes 6 and 42 ms, and 9 and 57 ms respectively for the two readings. The soprano can bring out the octave. On its highest notes bring up the mouth peak too, to leave room for the next harmonics. On a low alto note the higher harmonics can pass their held level. High up, the octave stays strong as it passes 1,390 Hz. Fit the width of that region in Hz. The tenor takes 12 and 69 ms and can bring the third forward as the air returns. Near E3 the first push has to wait for the bore to fill. The baritone takes 15 and 90 ms. It also has a narrow moving peak around 700 Hz. Only the baritone follows that peak at each sample. The other three use fixed bell settings.

## Compare with recordings

Pressure is known in the model. In a recording we can only ask how the harmonics move as the sound gets louder. Other movements of the player and the room also affect the reading.

The earlier studies give the recording credits and terms for [brass](2026-12-28-lips-and-bells.md), [clarinets](2026-12-28-clarinets.md) and [saxophones](2026-12-28-cones-and-reeds.md). Use the University of Iowa [Musical Instrument Samples](https://theremin.music.uiowa.edu/mis.html) at velocities 0.25, 0.68 and 1 for pp, mf and ff. Use 0.90 for the bass clarinet. The soprano and alto scales are mf without vibrato. Leave out tuba E flat 1 at ff, about 77 cents sharp.

The tenor uses [VCSL](https://versilian-studios.com/vcsl/) under CC0, first take of `BrettTenor_NV_Main`, layers 2 and 3 at 0.68 and 1. Read the sounding octave. The baritone uses five short mono cuts from Good-sounds by the Music Technology Group, Universitat Pompeu Fabra, on Freesound, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). Use [C2](https://freesound.org/people/MTG/sounds/360240/), [D2](https://freesound.org/people/MTG/sounds/360242/), [F2](https://freesound.org/people/MTG/sounds/360245/), [G2](https://freesound.org/people/MTG/sounds/360247/) and [A2](https://freesound.org/people/MTG/sounds/360249/) at 0.85. The compressed previews and the small range limit what we can tell. All recordings stay outside the program.

### Start of the note

Read every 3 ms in a Hann window of 13 ms or four periods, whichever is longer. Take the median level of the harmonics from 300 to 800 ms, spacing the readings 25 ms apart from 640 ms on. Find the first window where they reach 12 dB below that median. Set time zero there. At low pitches even this short window spans much of the attack.


Follow up to 63 harmonics below 10 kHz. Find a common pitch near the expected note, then the peak near each multiple of that pitch. Add their powers to measure the level of the tonal part of the sound. To measure brightness, average the nominal harmonic frequencies weighted by those powers. Keeping the frequencies fixed here stops a little vibrato from counting as a change of colour.

The figures show how far below the held brightness the attack starts, in Hz. Each cell gives the recording, earlier sketch and revision in that order. Use the same held interval as for the level. Take the median in short intervals with edges at −4, 5, 14, 24, 38, 53, 72, 94, 120, 155, 190 and 240 ms. Take the median over notes and seeds at each step, then combine the steps within each column by their median.

| Sounding keys | Takes | −4 to 14 ms | 14 to 53 ms | 53 to 120 ms | 120 to 240 ms |
|---|---:|---|---|---|---|
| Horn F sharp 3 to E4, ff | 11 | 228 / 161 / 228 | 124 / 136 / 179 | 76 / 53 / 77 | 16 / 2 / 8 |
| Trombone G3 to E4, ff | 10 | 773 / 753 / 708 | 636 / 598 / 624 | 412 / 279 / 407 | 199 / 71 / 156 |
| Trombone G3 to E4, pp | 10 | 134 / 194 / 161 | 66 / 168 / 66 | 18 / 128 / 20 | 9 / 67 / 3 |

The loud trombone needs time for the high edge to arrive. The quiet one is already close to its held sound within the first 120 ms. Letting both take the same time made one too quick and the other too slow. The loud horn still takes too long at the second step.

For individual harmonics use a 27 ms window, again with a minimum of four periods. Measure the upper one against the lower one in dB. Follow the peaks while they have enough energy to stand out.

- On five quiet horn notes from C4 to E4 the second gains on the first between 20 and 40 ms. The median gain per note is 6.8 dB in Iowa, 1.1 dB before and 5.7 dB now. Let the pulse widen as the lip reaches about a quarter of its usual energy. At 85 ms the octave is 4.6 dB down in Iowa and 4.7 dB down here. It falls back to 7.1 and 7.6 dB down respectively. A test that asked it to stay at its early balance missed this part of the attack.
- On the ten quiet trombone notes the fourth is 12.8 dB below the second at 20 ms, 21.1 dB before and 13.3 dB now. It still ends about 2.5 dB too strong.
- On fifteen B flat clarinet notes at mf from D3 to E4, the fifth is 17.8 dB below the first at 40 ms. The earlier reading was 13.8 dB, now 17.5 dB. The first few cycles remain weak.
- On ten bass clarinet notes from D flat 2 to B flat 2, the ninth starts about 34 dB below the third, reaches 20 dB below at 60 ms and 13 dB below at 170 ms. The earlier sketch stayed about 12 dB below throughout. The revision gives 34, 21 and 12 dB.
- On tenor E3 the third reaches the second on the stronger attack in the recording. At 40 ms it is 4.3 dB below the second in the earlier player and 0.5 dB below in the revision. In the hold it stays about 3 dB too strong.

### Air between harmonics

On a loud low trombone the earlier sketch put too much air through the peak at 756 Hz. Even a small amount of noise can upset a reading on a weak harmonic. Give the fast stream its own broad band near 2,450 Hz. Keep the tongue and much of the softer air on the first path. Both draw on the same jet. Leave the wave returning to the lips free of this added air.

Measure the gaps on the twelve keys from E2 through E flat 3. Use seed 1. Start at 380 ms and take a reading every 91 ms until 1.7 seconds. Estimate the pitch in a 104 ms window. Take the spectrum in an 80 ms Hann window or ten periods, whichever is longer. Pad to the first power of two at least twice that length. Keep bins farther than 0.34 of the current pitch from the nearest harmonic. Sum their power in each band and divide by the fraction of bins kept in that band. Express this as dB relative to the whole sound. Take the median over time and then over notes. The gaps include room noise and unsteady playing as well as breath.

| Dynamic and band | Iowa | Before | Now |
|---|---:|---:|---:|
| pp, 500 Hz to 1 kHz | −33.2 | −37.7 | −35.2 |
| mf, 500 Hz to 1 kHz | −32.9 | −36.2 | −33.8 |
| ff, 500 Hz to 1 kHz | −34.9 | −30.4 | −34.9 |
| ff, 1 to 2 kHz | −30.9 | −30.5 | −31.8 |
| ff, 2 to 4 kHz | −31.8 | −34.9 | −31.4 |
| ff, 4 to 8 kHz | −38.3 | −42.1 | −37.8 |

The loud notes come close in the two higher bands. There is still too much high air on some softer notes. At mf the band from 4 to 8 kHz went from −51.2 to −49.9 dB. Iowa gives −57.1 dB.

### Held notes

Take readings every 10 ms in a 50 ms Hann window or four periods. Start at 300 ms. Stop at 2.45 seconds or 200 ms before the end of the recorded segment, whichever comes first. Shorten both ends to avoid a tail more than 4 dB down or the first 180 ms after the attack mark. Keep at least 700 ms.

1. For a quick change subtract a centred triangular mean extending 250 ms each way. Reflect the ends of the trace. For a slower change subtract readings 500 ms apart and divide by the square root of two.
2. Remove the mean change. Fit the change in each harmonic's level against the change in total tonal level, both in dB. A slope of one keeps the same share. Above one, the harmonic gains on a swell. Below zero, it gets quieter.
3. Compare slopes with the recording. Keep the harmonics whose median level in the recording is within 35 dB of total tonal level. Use that same list for both sketches. Take the median absolute error over the harmonics of each note, then the median over notes and seeds.
4. Subtract the fitted change from each trace. Take the root mean square of what remains. This checks for changes that a fixed response to level alone would miss. Nonlinear response, delay and noise can all contribute.

Choose a first set of keys across each range. Use all dynamics at each key. That gives 140 recordings. Compare on the other 348. Use seeds 1, 47, 149, 531 and 3011. The comparison keys also informed earlier sketches. We came back to the comparisons as we worked, so these numbers describe this collection. Different players, rooms and attacks still need checking.

The first column of keys gives the sounding MIDI numbers used for the first comparisons. A recording enters only once for a given key and dynamic. The last three columns use the **other** recordings. Each value gives the earlier error and then the new one. The two slope errors are in dB per dB. The last column gives the error in the shape of the attack, in Hz. Take the median absolute difference in brightness across the eleven steps, after subtracting the held brightness from each profile.

| Instrument | First keys | Other takes | Quick slope | Slow slope | Attack, Hz |
|---|---|---:|---:|---:|---:|
| Horn | 34, 36, 43, 48, 55, 60, 64, 69, 72, 77 | 72 | 0.69 → 0.53 | 0.60 → 0.47 | 22.6 → 19.1 |
| Trombone | 40, 43, 48, 53, 58, 60, 64, 69, 72 | 72 | 0.47 → 0.27 | 0.40 → 0.30 | 58.8 → 40.4 |
| Tuba | 24, 28, 31, 36, 40, 43, 48, 55, 60 | 83 | 0.63 → 0.51 | 0.82 → 0.67 | 35.7 → 34.0 |
| B flat clarinet | 50, 55, 60, 64, 67, 69, 72, 76, 81 | 41 | 1.10 → 0.95 | 1.24 → 1.13 | 25.2 → 27.6 |
| Bass clarinet | 37, 40, 45, 59, 60, 64, 69 | 15 | 2.27 → 1.51 | 2.24 → 1.84 | 156.7 → 84.7 |
| Soprano saxophone | 56, 60, 64, 69, 72, 76, 81, 84, 87 | 23 | 2.26 → 1.73 | 2.67 → 2.51 | 21.7 → 27.9 |
| Alto saxophone | 49, 52, 57, 60, 64, 67, 69, 72, 80 | 23 | 1.78 → 1.20 | 1.64 → 1.27 | 27.1 → 27.5 |
| Tenor saxophone | 44, 48, 52, 56, 60, 64, 68, 72, 76 | 16 | 2.28 → 1.34 | 2.47 → 1.72 | 40.4 → 38.3 |
| Baritone saxophone | 36, 45 | 3 | 1.58 → 1.44 | 1.47 → 1.48 | 54.3 → 55.2 |

Taking the median over seeds **first** gives one vote to each recording. Over the 348 takes the median error in the quick slope falls from 0.76 to 0.61 dB per dB. The slower one goes from 0.84 to 0.69. The quick slope comes closer on 266 of the 348 takes. The slower one comes closer on 239. Both improve on 191. The error in the brightness of the attack falls on 206. The soprano gains on the held note but loses ground in its attack. On the trombone 67 of 72 improve on the quick reading. On the horn it is 47 of 72. At the other extreme there are only three comparison takes for the baritone. Its slow slope changes very little. Its level through the attack has a larger median error, up from 0.60 to 1.12 dB.

### On either side of a peak

A slope can miss a reversal close to a strong resonance. Use the resting peaks of 480, 756 and 454 Hz. Take the nearest harmonics at or below 91% and at or above 109% of the peak. Leave out a note if either harmonic is absent or more than 35 dB below the tonal level in the recording. Compare the quick changes in the upper level minus the lower, in dB, with the quick changes in tonal level. A positive correlation means the higher one gains on a swell.

| At mf | Harmonics | Recording | Before | Now |
|---|---|---:|---:|---:|
| Horn C4 | 1, 2 | 0.76 | −0.26 | 0.52 |
| Horn D4 | 1, 2 | 0.57 | −0.70 | 0.49 |
| Trombone G2 | 7, 9 | −0.44 | 0.34 | 0.54 |
| Trombone F3 | 3, 5 | 0.90 | 0.59 | 0.87 |
| Trombone C4 | 2, 4 | 0.90 | 0.19 | 0.86 |

The table includes keys from both sets. On the comparison takes alone count each seed. The horn agrees in sign with the recording 217 times out of 270, up from 179. The trombone goes from 293 to 350 out of 360 and the tuba from 319 to 329 out of 415. G2 on the trombone still moves in the other direction. Even a small correlation gives a sign, so read its size too.

### What keeps moving after the level change?

Keep the same 35 dB rule for picking harmonics. Take the median of the individual residuals in each note, then the median over notes and seeds. Use all 488 takes here. Each cell gives the recording, earlier sketch and revision in that order. The unit is dB RMS.

| Player | Quick | Half a second apart |
|---|---:|---:|
| Horn | 0.16 / 0.18 / 0.15 | 0.27 / 0.28 / 0.24 |
| Trombone | 0.14 / 0.16 / 0.14 | 0.22 / 0.41 / 0.25 |
| Tuba | 0.34 / 0.38 / 0.34 | 0.40 / 0.49 / 0.45 |
| B flat clarinet | 0.26 / 0.17 / 0.19 | 0.40 / 0.27 / 0.29 |
| Bass clarinet | 0.41 / 0.31 / 0.34 | 0.70 / 0.53 / 0.62 |
| Soprano saxophone | 0.32 / 0.32 / 0.36 | 0.99 / 0.62 / 0.71 |
| Alto saxophone | 0.47 / 0.46 / 0.51 | 0.96 / 0.70 / 1.00 |
| Tenor saxophone | 0.34 / 0.34 / 0.33 | 0.65 / 0.64 / 0.64 |
| Baritone saxophone | 0.47 / 0.39 / 0.41 | 0.85 / 0.64 / 0.72 |

Repeat in bands below 500 Hz, from 500 Hz to 1 kHz, then each octave up to 8 kHz. Leave out a note if the band has no qualifying harmonic. The slow trombone residual at 1 to 2 kHz went from 0.32 to 0.19 dB against 0.22 in Iowa. The next octave still moves too much, 0.44 dB against 0.26, down from 0.72. On the baritone at 500 Hz to 1 kHz it went from 0.52 to 0.80 dB. The recordings give 0.80 here too. Both clarinets still have too little movement on the slower reading.

On the quiet horn, take all eighteen notes from C4 to F5. Follow the octave against the total level, before fitting the line. Its quick changes reach 0.26 dB RMS in Iowa, 0.17 dB before and 0.25 dB now. The third gives 0.44, 0.43 and 0.35 dB. It stays too closely tied to level. The median correlation of its share with level is 0.66 here against 0.33 in Iowa.

Repeat the [earlier four-seed check](2026-12-29-moving-wind-harmonics.md#four-seeds) as well. Of 424 plays, the quick movement of level falls between half and twice the recorded amount on 372, up from 362. The centre of energy goes from 347 to 358. Movement of individual harmonics against the whole goes from 375 to 371. After removing a change of slope the count is 332 of 388, down from 334. Improving how the harmonics follow a swell leaves some individual movements farther from the recordings.

## Checks

The [motion tests](../../crates/kudelma-lab/src/sketch/tests/motion.rs) run without any recordings. For a short test, take one reading every 20 ms. Compare the highest and lowest of three chosen harmonics in dB. For quick changes subtract the line through the readings 100 ms before and after. Keep the half-second comparison too. In the held notes checked by `check_player`, fitting the change in level must leave more than 0.05 dB of quick movement and 0.10 dB of slower movement. The middle harmonic must also move against the slope between the other two. Run all 37 motion tests with the earlier players and 14 fail. All 37 pass here, as do the other 100 sketch tests.

### Range and control

- Give the 316 keys the small push at both 70% and 85%. In all 632 cases the level responds in the same direction. The smallest reading is 0.014 dB. At 70% the median difference between the strongest and weakest response among harmonics within 35 dB of the whole sound is 0.110 dB. At 85% it is 0.086 dB. A few notes get a little darker as they grow louder.
- Repeat the small 4 Hz push around the usual pressure with the five comparison seeds and velocities 0.25, 0.68 and 1. Of 4,740 plays, 17 have a negative reading in step with the push. They are all on the lowest four keys of the bass clarinet at 0.25. On D flat 2 with seed 1 the response measures 0.46 dB but lags by 98 degrees, about 68 ms. The part in step is −0.065 dB.
- At the usual pressure raise velocity from 0.05 to 1 in steps of 0.05 on each key. The level over the second half of a note rises at each step. Then at velocities 0.25, 0.68 and 1 step the pressure by five points. On brass the level rises from 40% to 100%. On reeds it rises from 35% to 90%. At full velocity it falls on the last step from 90% to 95% as the reed starts to close. Very light breath or velocity can delay an attack past 100 ms.
- At the normal settings play every key at velocities 0.25 and 1, at 44.1, 48 and 96 kHz. Take 200 ms pitch readings at 0.30, 0.65 and 1.20 seconds. Across 1,896 notes the largest error is 4.154 cents and the highest peak is 0.350. From middle C up the longest onset is 75 ms. Use the [lab measures](../design/instrument-lab.md) for loudness and octave bands. The widest range of levels across a register is 5.68 dB. The largest change in an octave band across rates is 1.353 dB.
- At 48 kHz repeat the lab pitches with 36 seeds starting at 1 and adding 179 each time. Use velocities 0.25, 0.68 and 1. Across 9,072 notes the largest error is 4.581 cents. The longest onset from middle C up is 95 ms. On trombone repeat C4 to C5 with 48 seeds, at 0.25, 0.40, 0.55, 0.68, 0.85 and 1. Try both equal temperament and frequencies rounded to 0.01 Hz. The longest onset in 7,488 trials is 80 ms.
- Hold the lab pitches for eight seconds at 0.25, 0.68 and 1 with the first twelve seeds and normal breaths. Measure pitch every 100 ms in 200 ms windows starting 300 ms in. Skip a window whose peak is below a quarter of the note's peak. After two seconds look for 75 ms with less than 1.8% of the energy of the strongest 25 ms. Leave out windows crossing that intake. Start again 300 ms after the first 25 ms with more than 2% of that energy. On 3,024 notes and 221,409 windows the largest error is 4.904 cents, on tuba. After 1,068 intakes the largest error is 4.39 cents, on trombone.

### Tuning through a swell

Use a sustained supply at 48 kHz. At full velocity give all 316 keys the 0.4 Hz swell from 42% to 86%, then the two small 4 Hz changes. Use seeds 1, 149 and 3011. Play for 3.8 seconds on the wide swell and 2.4 seconds on each small one. Start a 200 ms pitch reading every 100 ms from 300 ms onwards. Across 2,844 notes the largest error is 4.484 cents. No window falls below 1% of its note's peak.

On bass clarinet move the window in 10 ms steps. Take the five comparison seeds and all 34 keys. Read until 1.5 seconds after the first dip. On the wide swell the largest errors are 4.28 cents at velocity 0.68 and 3.67 at full velocity. Speed the same swell up to 0.82 Hz. Two of the 170 plays at 0.68 go past five cents, reaching 5.49 cents. At 0.4 Hz and velocities 0.25 and 0.35 the reed can nearly stop. Even leaving out windows below a quarter of the peak, the error can reach 11.15 cents when the note speaks again.

### Cost and scenes

Of the 55 players in the release report, only these nine change on measures other than time or memory. None of the nine reach the limit or give a non-finite value under random controls. The highest random peak is 0.644. One voice takes up to 16,960 bytes. On this machine the final run reaches 0.242% of real time for one voice and 14.99% for 64. Four repeats with 64 voices reach 14.40% on horn, 15.10% on bass clarinet, 15.12% on trombone and 15.15% on baritone saxophone. With other measurements running at the same time, the trombone reaches 0.257% and 16.52%, over the [limit for 64 voices](../design/physical-instruments.md#limits).

Match the K-weighted level of each part to its earlier level in both quintets, the held brass, the wind phrases and the two orchestra scenes. The largest difference is 0.12 dB. In the [orchestra](../../crates/kudelma-lab/scenes/orchestra.scene) all 25 parts still exceed −38 dB RMS from 24.03 to 24.30 seconds. On the six scenes and the nine swells, rendering a sample at a time gives the same samples as blocks of 128 and as adding the separate parts.

Compare native and WebAssembly renders of 29 scenes, 27,552,960 samples. The largest RMS difference relative to the native signal is 0.01545%, on `orchestra-turns`. For `wind-swells` it is 0.00026%. Eleven native files, including all three trumpet scenes, are byte for byte the same as before.
