# What moves inside a wind note

29 December 2026. A second look at [Stage C](../product/instrument-catalogue.md#stage-c-breath) in the instrument lab. [#1482](https://github.com/brylie/Kudelma/pull/1482) is the baseline. Its [held notes study](2026-12-29-held-wind-notes.md) checked how much the *level* changed. Brylie heard a thin body in the quintet and a dark, static trumpet. Two notes can have the same curve of level while only one changes colour.

The [trumpet pressure study](2026-12-29-trumpet-pressure.md) starts from the trumpet measured here. It follows what happens at the upper end of the pressure control and when a player swells again without a fresh attack. The [next study](2026-12-29-breath-and-harmonics.md) gives the same changes of breath to the other brass, the clarinets and the saxophones.

## Read the shape of the spectrum through time

Start with the three middle Cs in the trumpet comparisons. Match the loudness of a pair once, over the hold. Leave all movement inside each note intact.

1. Find the pitch every 10 ms in a Hann window of 60 ms or 5½ periods, whichever is longer. Find the strongest set of peaks near multiples of the note. Refine the fundamental using the strong peaks. Read each harmonic at its own peak. Looking at just one fixed frequency would mistake a little pitch movement for a change of strength.
2. Keep the attack and release separate. For the hold, leave out the first 300 ms and last 200 ms. Subtract the whole sound's level in dB at each instant from each harmonic's level. If every harmonic doubles together, all these differences stay still.
3. For each trace, subtract a centred triangular average reaching 250 ms each way. Reflect the ends of the trace. Take the root mean square of what remains. This gives the quick movement around the longer curve. Use the same rule for the centre of spectral energy, measured in Hz using power up to 16 kHz. A change of 10 Hz here means a change in **brightness**, even when the pitch stays the same.
4. For each note, take the median movement of the harmonics that reach a median level within 29 dB of the whole sound in the recording. Compare the same harmonic numbers in the model. Also inspect the levels. A missing harmonic can show a great deal of movement if all that remains in its place is air.
5. Check how the harmonics move together. For each time slice fit a straight line in dB against the logarithm of harmonic number, across those same quick movements. Subtract it before measuring again. A simple change of slope in dB per octave drops out. This last reading needs at least three harmonics.

The two players need not move at the same instant. Compare the size and speed of their movements. For a longer view, take the difference between readings a given time apart. Keep the interval fixed. Omit a note if fewer than 20 pairs of readings fit. Use the root mean square of the differences divided by the square root of two. A slow swell can show up across a second and scarcely register across 30 ms.

## Catch a return to a fixed tone

Run `cargo test -p kudelma-lab --lib sketch::tests::motion -- --nocapture`. The [test](../../crates/kudelma-lab/src/sketch/tests/motion.rs) prints two readings in dB and a correlation per note. It takes one held key, no moving controls and no second player. The test needs no recordings. Use it when trying a new wind voice.

- Pick three strong harmonics in the part of the range where the note sounds too still. Sum the power within 0.34 times the fundamental frequency on each side of each peak. Check that the smallest mean share of the total power is above −35 dB. A nearly empty band can give a false reading.
- **Balance span** is the distance from the fifth to the 95th percentile of the top level minus the bottom level. This catches a return to the same proportions under a moving volume control.
- **Local movement** follows the middle level above or below the straight line through the other two on a log frequency scale. Compare it with the mean of its values 100 ms earlier and later, then take the root mean square. This catches a return to just one moving slope.
- **Direction** compares the same brief changes in level and in the centre of spectral energy. Round each bin to its nearest harmonic number before finding the centre, so a moving pitch has little effect. The [saxophone comparison](#when-a-player-swells) explains why the sign matters. Try both signs. The trumpet brightens as the level rises on middle C. On A flat 6 the piccolo's fundamental grows faster than its upper harmonics.
- The test also reads a signal with simultaneous changes in pitch, gain and slope. The middle reading stays below 0.03 dB until one harmonic moves separately. The lower bounds on actual instruments guard against losing the change. More movement is not always better.

## A player and an instrument

In the [bowed strings](2026-12-21-bowed-strings-after-a-simulated-violin.md), movement at the hand takes the harmonics across resonances of the body. A wind player has several ways to move a resonance or change the energy going into it.

The [embouchure](../../crates/kudelma-lab/src/sketch/embouchure.rs) gives each player repeatable changes of focus, tension, opening and the finer edge of the air stream. A cubic curve with zero slope at each end joins two draws. Use the slope of a curve for a quick pull that returns to rest. The four paths average about 2, 10, 9 and 29 changes per second, with different lengths for successive moves. The paths continue across keys. A fresh key changes the future draws. A seed and voice number separate players in unison.

The experiments set these rates. They do not measure four muscles. The player supplies motion. Each instrument decides where it acts. The note needs no wheel movement, added vibrato or second voice. The lab calculates the slower changes every 32 samples and interpolates the controls between them. The sound and the phase still advance at audio rate.

## Brass

Use the [same 44 comparisons](2026-12-28-lips-and-bells.md#how-we-compared), 11 per instrument. The reference notes are from the University of Iowa Electronic Music Studios. The players and the [terms of use](2026-12-28-lips-and-bells.md#sources) are in the first study. The studio allows unrestricted use. The recordings stay outside the program and the repository.

### What changes in the air column

A simple change in the width of the lip pulse brought the trumpet's quick movement part of the way back. Many harmonics still rose and fell together. Let a weak wave come back from the flare. Its travel time depends on the tube. A little of the wave makes another trip, losing high frequencies each time. The lip can move the pitch through this pattern of peaks. A slur leaves the length of the pipe alone. A valve or a slide changes it.

The [return](../../crates/kudelma-lab/src/sketch/lips.rs) is a damped comb. Read between the two nearest delay samples, filter the result with a single pole and feed 0.36 back. The filter cannot raise the gain above one. The loop stays below unity. Only a small share of this second path reaches the ear. The main lip model still sets the pitch. The wave travels inside the instrument. There is no room effect.

- A B flat trumpet starts with a rounder pulse. The narrower pulses that follow reach a second region near 2.56 kHz above the main one near 1.34 kHz. A soft note brings out a narrower peak at 1.305 kHz. Ease back the level as this peak comes forward. A straight mute needs some of the edge sooner or a soft note may miss its main resonance. A mute replaces the open path. The inactive filters empty so putting the mute back cannot recall part of the previous note.
- The French horn in F keeps its low and middle resonances. A little air comes through as the lips find the note. On a strong breath the high edge grows after the first few cycles, earlier on the high notes. A little energy reaches the smaller cavity around the hand even on a quiet note. The hand can bring out the upper resonance on its own. The lab name now gives the instrument and its key. The scene and ID still use `horn`.
- On the tenor trombone the tongue holds back the high frequencies longest on a strong attack. The tongue lets go by 145 ms. The high harmonics can keep growing until 389 ms. The low end takes time to fill. The highest notes need a quicker response. The lip eases as the breath runs out. The slide and the F attachment act on the return as well as the pitch.
- The CC tuba keeps its two broad resonances and the weak fundamental on pedal C. Leave more headroom at the bottom. On a low, soft note the player takes longer to fill the pipe.
- In the sketches with a piston or rotor control, a valve reaching either end gives a short impulse to the air. Let the valve move clear before it can hit the same end again. Holding a valve still, moving a slide or just striking the next key cannot make it rattle. The impulse needs air and does not model a separate metal mechanism.

### Listen for the entrance

Use the [quintet](../../crates/kudelma-lab/scenes/brass-quintet.scene) with the same pitches, levels, seeds and timing as before. Start with the short notes into the long third note. The second player answers through a cup at 4.59 s. Listen for the horn from 8.33 s and the change in colour inside the last chord. Try the two open middle Cs in the [trumpet scene](../../crates/kudelma-lab/scenes/trumpet.scene) from 3.3 s, then the moving first valve from 10.6 s. The [horn](../../crates/kudelma-lab/scenes/horn.scene), [trombone](../../crates/kudelma-lab/scenes/trombone.scene) and [tuba](../../crates/kudelma-lab/scenes/tuba.scene) each have a separate phrase.

Take the first moment within 30 dB of the peak as zero. In 12 ms Hann windows compare the share of power between 2.4 and 11 kHz at 12 to 36 ms with its share at 280 to 880 ms. On the additional loud notes the upper band starts this far below its share in the hold. Measure the rise of the whole sound from the same zero until it comes within 6 dB of peak. Each cell gives **recording / merged / revision**.

| Instrument | Upper band, dB below hold | Rise, ms |
|---|---:|---:|
| Trumpet | 6 / 0 / 6 | 15 / 10 / 16 |
| French horn | 12 / 0 / 14 | 37 / 18 / 30 |
| Trombone | 22 / 0 / 24 | 79 / 40 / 70 |

These are medians. A high, loud trombone can still fill too quickly. A slower version left some notes above middle C waiting more than 100 ms for a response. The lab tests that delay from the key press. It also checks the gain of one upper harmonic against the second from 20 to 400 ms after the press on each brass instrument.

On the trumpet listen for a short puff as the lips settle. The merged sound had a steady hiss and missed the lower rush of air. Let most of the air pass through a resonance near 2.8 kHz. Leave a small share of the direct path for the rest of the breath.

To check the puff, take a 41 ms Hann window centred 24 ms after the start above. Measure power in the gaps between partials. Leave 2.65 window bins on either side of each multiple of the median pitch. Use a 4096 point transform. Within a band take the median power of the remaining bins, divide by the natural log of two and multiply by the number of bins in the full band. This estimates the energy of a flat random component. A changing pitch can also leave energy here, particularly at the attack.

| Thirty medium trumpet notes | Iowa | Merged | Revision |
|---|---:|---:|---:|
| 1.8 to 3.5 kHz at 24 ms, dB below whole | 25 | 40 | 26 |
| Same band during the hold | 42 | 40 | 42 |
| 6 to 12 kHz at 24 ms, dB below whole | 64 | 48 | 61 |
| Same band during the hold | 70 | 48 | 68 |

Use the median at 310, 400, 480, 560 and 640 ms for the hold. Across 27 soft and 29 loud notes the lower band at 24 ms is within 1 dB of the two recording medians. The window at 24 ms is still a little bright above 6 kHz.

### What changes in the long slide

On a loud trombone the peak of a compression wave travels faster than its foot. The rising edge steepens on the way to the bell. Treat the pulse from the lips as a loss of flow. A small delay proportional to that loss changes a pulse `p` to about `p - a p dp/dt`. Subtract half of `a` times the slope of `p²`. This simple approximation adds to the high harmonics as pressure rises. Apply it only on the outward path. The return still determines how the body rings.

Use 42.5 microseconds times the player's current pressure for half of `a`. This fits the notes. It does not measure a wave speed or model a full shock. For five successive squared samples A to E, the slope at C is `(8 (D - B) - (E - A)) × sample rate / 12`. An early trial with just B and D lost too much near the top at 44.1 kHz. Over the second from 480 ms, compare the octave centred at 8 kHz with the one at 1 kHz. On loud middle C the upper one is 17.7 dB down on the recording, 20.1 dB down in the merged version and 16.9 dB down here. Check that relationship in the lab.

### Compare the hold

Median over the 11 notes in each row. Each cell gives **recording / merged / revision**. The first column describes the tone. The other three describe how it moves. The last measures the movement left after removing the slope.

| Instrument | Centre, Hz | Quick change of centre, Hz | Quick change of a harmonic, dB | After removing slope, dB |
|---|---:|---:|---:|---:|
| Trumpet | 1400 / 1375 / 1441 | 6.94 / 1.49 / 6.74 | 0.12 / 0.04 / 0.16 | 0.07 / 0.05 / 0.11 |
| French horn | 511 / 497 / 503 | 3.51 / 0.81 / 3.06 | 0.17 / 0.07 / 0.14 | 0.13 / 0.08 / 0.08 |
| Trombone | 791 / 848 / 848 | 10.15 / 1.75 / 9.02 | 0.31 / 0.06 / 0.24 | 0.13 / 0.07 / 0.16 |
| Tuba | 400 / 398 / 396 | 6.20 / 1.51 / 5.50 | 0.38 / 0.13 / 0.25 | 0.28 / 0.16 / 0.20 |

The medium C4 on the trumpet shows how a still picture can mislead. The first model was within 8 Hz of the recording's centre. The quick movement was 1.37 Hz against 10.21 Hz. The revision gives 6.65 Hz. Over all eleven trumpet notes the movement across 1.2 s is now 22.9 Hz, against 21.0 Hz on the takes and 2.9 Hz before. In the pictures the high lines brighten and recede while the middle of the note holds.

Check another 289 individual notes from the same Iowa scales outside the original comparisons and fits, using 0.25, 0.68 and 1 for the three dynamics. These also informed the revision. There are 75 trumpet, 67 horn, 69 trombone and 78 tuba notes. One low tuba take is more than 50 cents from the marked key. Keep it in the counts.

- For the extra trumpet notes the quick movement of the centre is 7.21 / 1.36 / 6.92 Hz. Check that the brighter notes are the right ones. Take the absolute error of the share above 2 kHz in dB on each note before finding the median. On the trumpet this falls from 2.14 to 0.87 dB.
- Can a single shared movement account for the changes? Keep harmonics within 29 dB of the whole in both the recording and the revision. On 68 trumpet notes at least four qualify. Centre each trace on its mean over the hold and give it unit variance. The largest eigenvalue of their correlation matrix divided by its trace is the share of variation explained by the first principal component. The median is 68% on the takes. An early revision reached 83%. Moving the effective end of the return with the opening and varying the mix of the returning wave separately brought this to 63%. Use this beside the sizes in dB. It gives a nearly still harmonic as much weight as a moving one.
- The tuba still moves less on the original notes. On the 35 soft and 34 medium Iowa notes with room to measure before the attack, the bands from 3.5 to 6 and 6 to 12 kHz each grew by only about 1 dB from the gap to the sounding note. This makes the room or the recording chain part of the measured brightness. Raising the hiss to match that reading would give the instrument the noise of the room.

### When the trombone leans into the note

On a high note the player can swell before the air runs low. Check the ten medium takes above 270 Hz. Split the part from 350 ms to 1.90 s into five equal parts. Stop 200 ms before release if that comes sooner. Take the median level and centre of each part. Compare the middle and last parts to the first, then take the median over notes.

| Change from the first fifth | Recording | Merged | Revision |
|---|---:|---:|---:|
| Level in the middle, dB | +1.0 | −1.7 | +1.0 |
| Centre in the middle, Hz | +39 | −7 | +35 |
| Level at the end, dB | −0.4 | −3.1 | −0.1 |
| Centre at the end, Hz | −10 | −8 | −25 |

A steady fade missed the swell. Let the player take a firmer hold of the lip after the tongue releases. As the breath goes on, the opening changes at a different rate from the pressure. The effect on pulse width is strongest in the middle register. High notes get more support. Driving the breath from outside leaves the swell to the player. The test checks both changes over six high keys. A gain curve alone would leave the centre still.

Over 1.2 s, movement of individual harmonics relative to the whole is 1.58 / 0.13 / 1.27 dB on the original eleven notes. On the other takes it is 1.12 / 0.13 / 1.04 dB. Two of those 69 takes are too short for this interval. The highest loud notes still brighten too early. The medium notes still lose a little too much brightness at the end.

### Where the low tuba lost its movement

A low note gives the lip a long time to close. The pulse model limits the ratio of inverse duration to pitch to 45. Trace that ratio every ten samples, from 320 ms into the note until 180 ms before the release. On three loud Iowa comparison pitches near 35, 37 and 39 Hz, the first revision reached the limit for 100%, 65% and 70% of the hold. The player kept moving. The pulse stayed nearly the same shape.

Leave room for the opening to move at full pressure. Cap the steady ratio at 39.5 before applying the movements of the lip. The pulse broadens a little and carries more energy, so allow for that in the gain. At medium pressure let the changing gap affect the return. With a strong breath let the bright edge respond more than the return. None of the readings on the three notes now reach the limit.

Measure the movement of the strong harmonics alone to leave out the noise of the room. Keep those within 24 dB of the whole in the recording and within 30 dB in each model. Find the centre of their power using the harmonic numbers times the nominal pitch. Measure the quick change as before. Omit the first and last 13 readings or a sixth of the hold at either end if shorter. These are medians over all 29 comparison notes below 68 Hz, including the extra notes.

| Breath | Notes | Iowa, Hz | Merged, Hz | First revision, Hz | With room for the pulse, Hz |
|---|---:|---:|---:|---:|---:|
| Soft | 8 | 5.92 | 0.90 | 5.50 | 5.52 |
| Medium | 11 | 6.62 | 1.11 | 4.78 | 7.41 |
| Strong | 10 | 13.51 | 3.37 | 5.32 | 13.76 |

The loud notes still move less in pitch. The quick change is 1.59 cents against 4.04 on the recordings. Listen for the change in colour separately from this difference.

### Which way does a note move?

Count a pitch bend separately from a change of colour. Divide the centre in Hz by the ratio of the tracked frequency to its target. Trim a further 140 ms at the start and 70 ms at the end of the hold. Subtract the same moving averages from the level in dB, the corrected centre and the pitch in cents. Compute Pearson's correlation on each pair of traces, then take the median over the eleven notes. Each cell gives **recording / merged / revision**.

| Instrument | Level and centre | Level and pitch |
|---|---:|---:|
| Trumpet | 0.80 / 0.05 / 0.66 | −0.58 / 0.73 / −0.48 |
| French horn | 0.55 / 0.17 / 0.82 | 0.52 / 0.48 / 0.33 |
| Trombone | 0.89 / 0.42 / 0.87 | −0.12 / 0.68 / −0.11 |
| Tuba | 0.72 / 0.51 / 0.73 | −0.60 / 0.71 / −0.45 |

On the trumpet the centre and the pitch often go opposite ways. Their correlation is −0.71 / 0.07 / −0.80. Making every swell pull the pitch up gave the wrong impression even when the sizes were close. Let the lip opening and tension change separately. The [test](../../crates/kudelma-lab/src/sketch/tests/motion.rs) checks the direction on C4 and A4 with a second pitch reader. The horn still brightens too consistently with the level. These tendencies describe the particular players and notes.

### Back in the quintet

Render each part alone, including its written gain, and check that the parts sum to the ensemble. Leave the playing gestures in place. Measure the quick change in the centre from 190 ms after each key until 35 ms before release. Keep notes with at least 19 readings at 10 ms intervals. Take the median within each part. A neighbour can still be ringing here.

| Part | Notes measured | Merged, Hz | Revision, Hz |
|---|---:|---:|---:|
| Open trumpet | 9 | 0.94 | 6.24 |
| Trumpet with cup | 14 | 0.96 | 2.97 |
| French horn | 16 | 0.64 | 1.48 |
| Trombone | 18 | 1.65 | 17.91 |
| Tuba | 19 | 1.58 | 5.07 |

The quintet has no valve movements. To isolate one, hold F4 on the trumpet at 0.68. Set the first valve to full after 800 ms and release it 1.1 s later. With the lab's glide it reaches each stop about 47 ms after the command. Subtract a render without the contact impulse. Across successive 8 ms windows the strongest part of that difference is about 26 and 23 dB below the held level. A valve left in place adds no further contacts.

### Checks on the brass

Read each semitone at velocities 0.25 and 1 and at 44.1, 48 and 96 kHz. Repeat the trumpet with a straight mute and a cup. Measure pitch in 200 ms windows starting at 0.30, 0.65 and 1.20 s. The onset column starts at C4. The loudness spread uses full velocity. The last column gives the largest change against 48 kHz in an octave band within 30 dB of the strongest.

| Instrument | Notes | Worst cents | Onset, ms | Peak | Spread, dB | Band change, dB |
|---|---:|---:|---:|---:|---:|---:|
| Trumpet | 210 | 3.69 | 40 | 0.397 | 3.13 | 0.40 |
| Straight mute | 210 | 3.69 | 40 | 0.096 | 4.16 | 0.16 |
| Cup mute | 210 | 3.68 | 40 | 0.106 | 4.46 | 0.18 |
| French horn | 264 | 4.09 | 60 | 0.410 | 3.55 | 0.20 |
| Trombone | 198 | 3.35 | 75 | 0.417 | 3.08 | 1.00 |
| Tuba | 222 | 3.82 | 60 | 0.366 | 5.42 | 0.59 |

Repeat the listed lab pitches at 48 kHz for velocities 0.25, 0.68 and 1. Use 36 seeds, starting at 1 with a step of 179. Use 48 on the tuba. This caught a pedal C over 0.5 peak, pitch excursions just over five cents and a late start high on the trombone and tuba. Leave more space on the pedal, round the largest pitch excursions and let the high notes fill faster. The 4,824 notes then stayed within 4.59 cents, 0.458 peak and 95 ms from C4 up.

On the low tuba a narrowing pulse can cost more level than a harder attack adds. Give the player more support in the last fifth of the velocity range. Leave extra room for the returning wave on pedal C. The steps from 0.77 through 0.85, 0.90 and 0.95 to 1 now all add to the level. Check the loudest 200 ms at 13 velocities from 0.25 to 1 on each semitone of each instrument.

Try 512 further seeds on each of the lowest twelve tuba keys at velocities 0.85, 0.90 and 1. An earlier trial reached 0.554. With the extra headroom the highest of these 18,432 peaks is below 0.456. Try all 149 brass keys again with 50 seeds each. The 7,450 notes stayed below 0.453. The peak and pitch tests use different windows. Even the rounding of a frequency in a scene can give the player a different seed.

Try those 36 players on each quiet trumpet key from C4 to D6. The latest onset is 45 ms open, 50 ms through the straight mute and 40 ms through the cup. On the trombone from C4 to C5 the latest is 80 ms at all three velocities. A rounded C5 with seed 3223 took 105 ms to reach half its loudest level. Let a little more sound through as the tongue lifts at medium pressure. That key now also starts in time. Keep the slow cases in the [tests](../../crates/kudelma-lab/src/sketch/tests/winds.rs).

Sweep each control and run the continuous ones under separate 60 s cycles of a 0.5 Hz LFO at half range. All returned within 2.84 cents. There were no invalid or limited samples. The moving return uses a two-point read. A four-point read took over 16% of real time for 64 muted trumpets in one trial.

## Clarinets

Use the [seven Iowa notes](2026-12-28-clarinets.md#beside-the-recordings) again. Keep the three middle Cs together when listening. In one pair the pressure changes on the same clarinet. In the other pair the tube changes under the same pitch.

Pressure in the mouthpiece is the sum of the outgoing and returning waves. Flow in the same units is their difference. Take a small share of the flow with the pressure. Let the [player](../../crates/kudelma-lab/src/sketch/reed/player.rs) change the opening, the reflection and this mix separately. Listen to the wave at pairs of points equally spaced either side of one period. The two readings reinforce some harmonics and oppose others. The [bass](../../crates/kudelma-lab/src/sketch/reed.rs) also takes a pair half a period away to bring out the odd harmonics down low. These paths to the ear leave the feedback alone.

| Instrument | Centre, Hz | Quick change of centre, Hz | Quick change of a harmonic, dB | After removing slope, dB |
|---|---:|---:|---:|---:|
| B flat clarinet | 553 / 469 / 554 | 4.86 / 1.11 / 5.03 | 0.22 / 0.08 / 0.20 | 0.14 / 0.11 / 0.09 |
| Bass clarinet | 517 / 510 / 556 | 8.76 / 3.02 / 9.99 | 0.48 / 0.26 / 0.41 | 0.43 / 0.26 / 0.47 |

On the bass, the centre moves by 6.8 / 2.8 / 7.9 Hz on D flat 2 and by 30 / 4 / 25 Hz on E2. Keep the difference between notes. Check 18 more bass notes and 55 more on the B flat clarinet from the same scales. The quick movement of the centre on the extra bass notes is 7.35 / 1.75 / 5.89 Hz. On the B flat it is 3.70 / 3.28 / 4.59 Hz. Listen through the long change too. Divide each hold into eighths. Subtract the median centre in the second eighth from the median in the last. On ten more loud B flat clarinet notes the median change is +33 Hz in the recordings and +35 Hz here. On the 18 bass notes it is −22 and −27 Hz. One player opens the sound while the other lets the edge soften.

The low bass takes longer to fill. Using the same attack readings as on the brass, the high part of the opening puff comes down from 15 dB above the hold to 4 dB. The recordings give 5 dB. The level reaches 6 dB below peak in 202 / 142 / 164 ms.

Each opening releases a puff. Part of it follows the reed. Part of it is noise. Both excite a resonance near 5.5 kHz. To measure just the hiss, look between the harmonics. In windows of 107 ms or 13 periods, whichever is longer, use a four-term Blackman-Harris window. Leave out four bins at the window's resolution each side of the tracked harmonics. Scale up the remaining power to cover the band. Between 6 and 12 kHz this gives −46 / −38 / −46 dB relative to the whole on the four bass notes.

Listen again high on the bass. The two halves of a cycle move different amounts of air. Let the third harmonic excite the sixth. On A4 the sixth, seventh and eighth are 15, 33 and 33 dB below the whole at Iowa. They were 20, 23 and 23 dB down here. Now they are 17, 28 and 29 dB down. Test all 34 keys at 13 strengths from 0.25 to 1. The spread in level across the keys is 4.4 dB at 0.25 and 1.4 dB at 1. Every key gets louder at every step.

### Check the spaces between harmonics

A reed under high pressure can alternate between two cycles. A pitch reading can miss this. Listen for a rough undertone on a strong note. The revised model takes a little pressure off a wide opening under heavy blowing. The noise of the air still runs at the full sample rate. The model interpolates the output of the tube at 22.05 or 24 kHz.

Play every semitone at nine velocities from 0.25 to 1 with the noise down. On the hold, sum power within 0.105 times the fundamental frequency of each half-integer multiple below the twelfth harmonic. At 48 kHz use Hann windows of 8,192 samples, twice as long below C3, at 50 ms steps from 350 ms. Take the 95th percentile of this fraction of the whole across windows. The worst reading falls from −31 to −44 dB on the B flat and from −25 to −49 dB on the bass.

The three-rate check covered 210 notes on the B flat and 204 on the bass. The largest errors were 3.34 and 2.71 cents. The largest band changes were 0.41 and 1.32 dB. The same 36 seeds as on the trumpet gave another 1,836 notes, all within 4.01 cents, 0.401 peak and 85 ms from C4 up.

## Saxophones

Return to the [thirty notes](2026-12-28-cones-and-reeds.md#thirty-single-notes). The soprano and alto are Michael Giles at Iowa, the tenor is from VCSL and the five baritone notes are from the Music Technology Group, Universitat Pompeu Fabra. Try the two strengths of middle C on the tenor before changing any controls.

### A straight note

The takes on the three smaller instruments have no deliberate vibrato. The lab now starts all four with Jaw vibrato at zero. Change it to hear the additional pulse at 5.2 Hz. This control still spans 35 cents. A slow change of pressure, the [player's mouth](../../crates/kudelma-lab/src/sketch/saxophone/player.rs) and a quicker change of opening move even on a straight note.

The pressure pulse in the [cone](../../crates/kudelma-lab/src/sketch/cone.rs) can close at a different height from where it opens. Give the top a slope centred on its midpoint. Adding this odd part to a symmetric pulse keeps its area, yet fills the deep holes between groups of harmonics. At a fixed pulse width, the first two modes can also change separately. The second uses the double angle of the first.

The sound passes through the lower resonance of the bore. Part of the reed sound also meets a moving peak near 2 kHz. Li and colleagues found that moving the tongue changed several harmonics in this region even at a steady pitch and level. The frequencies and weights come from experiments with the recordings. The sketch does not solve the acoustics of a vocal tract.

- On the soprano the lowest notes have a dip around the third harmonic. A pulse nearly a third of a cycle wide puts it there. The note eases down over a breath.
- On the upper alto the pulse narrows. The second harmonic can recede while the higher ones brighten. Raising the whole top end at once made these notes too bright.
- In the tenor takes the pitch moves much less. As the bore shortens the octave takes over from the third harmonic. Around the break pressure can reverse the way the brightness changes on a swell. On the shortest tube the first broad peak catches the fundamental. A light breath holds it there. With more pressure the lip can pull it away.
- On the baritone the existing slow lip response still brings out the bell near 700 Hz. Varying the closing edge as well lets some harmonics fall while others rise. The low C and D have a strong octave. It was down 16 and 15 dB. It is now down 9 and 9 dB, against 6 and 8 dB in the recordings.

### Compare the hold on the four sizes

Each cell gives **recording / merged / revision**. The last column uses the share of all power above 4 kHz in the measured spectrum.

| Instrument | Centre, Hz | Quick change of centre, Hz | Quick change of a harmonic, dB | Above 4 kHz, dB |
|---|---:|---:|---:|---:|
| Soprano | 762 / 730 / 785 | 4.39 / 0.72 / 4.34 | 0.38 / 0.05 / 0.26 | −31 / −40 / −32 |
| Alto | 505 / 482 / 469 | 10.42 / 0.90 / 6.96 | 0.55 / 0.08 / 0.40 | −34 / −37 / −34 |
| Tenor | 472 / 452 / 485 | 2.72 / 0.35 / 1.61 | 0.23 / 0.06 / 0.22 | −35 / −51 / −36 |
| Baritone | 585 / 616 / 594 | 11.44 / 3.60 / 11.01 | 0.50 / 0.13 / 0.39 | −32 / −32 / −32 |

Check 24 more notes on the soprano and 23 on the alto from the same Iowa scales. On the tenor use 26 more notes from the same two layers. These notes also informed the fits. The quick movement of a harmonic is 0.27 / 0.06 / 0.35 dB on soprano, 0.38 / 0.07 / 0.38 on alto and 0.29 / 0.06 / 0.31 on tenor. Some notes still have too little movement. On the original eight tenor notes, harmonics change by 1.53 / 0.07 / 0.62 dB across 1.2 s. On the extra 26 the same reading gives 0.80 / 0.06 / 0.85 dB. Here use harmonics within 30 dB of the whole in the recording and 36 dB in the model.

The time between readings matters. On the extra soprano notes pitch movement over 30 ms is 0.27 / 0.76 / 0.29 cents. Across 1.2 s it is 3.92 / 1.28 / 2.65 cents. Turning up jaw vibrato would move the short reading further from the recording.

### When a player swells

The first trial could get the size of the movements right and still reverse the effect of a breath. On a swell the fundamental grew and the edge receded on the alto. Listen through A3 to D4. Let the third harmonic fall back by making the open part of the pulse close to a third of a cycle. Vary how strongly the first two modes ring as the reed changes angle. Let the air through the gap drive both the edge and the level. The long tube favours a different angle on each size.

Measure the direction as well as the amount. Use the same holds. Exclude another 140 ms at the start and 70 ms at the end. Divide each centre reading by the ratio of the tracked pitch to the intended pitch. A change of pitch alone then leaves the reading still. Compare the quick changes of level and of this corrected centre with Pearson's correlation. A positive value means brief swells tend to brighten the note. Take the median across notes. No matching of one player's timing to another is needed.

| Instrument | Notes | Recording | Merged | Revision |
|---|---:|---:|---:|---:|
| Soprano | 8 | +0.68 | +0.17 | +0.38 |
| Alto | 9 | +0.76 | +0.23 | +0.85 |
| Tenor | 8 | +0.38 | +0.01 | +0.25 |
| Baritone | 5 | +0.67 | −0.02 | +0.62 |

On the extra notes the same readings are +0.60 / +0.17 / +0.53 on soprano, +0.77 / +0.23 / +0.85 on alto and +0.63 / −0.09 / +0.70 on tenor. Some individual notes go the other way.

Compare two Es on the tenor. On E3 at medium strength the second harmonic leads. The correlation is +0.75 / +0.16 / +0.56. On a strong E5 the fundamental comes forward as the player swells. The correlation reverses to −0.84 / +0.19 / −0.83. Quick changes of the corrected centre measure 109.67 / 0.97 / 88.92 Hz. In the first revision the bell carried much of the first three harmonics together. Let the moving body peak reach the first harmonic so it can swell against the others. Keep the quiet E5 rounder. Repeat the loud E5 with 16 players, starting at seed 1 with a step of 1,579. The median correlation is −0.79. The middle 80% runs from −0.87 to −0.60.

### Checks on the saxophones

The three-rate check covered 198 notes per size and 204 on baritone. The largest errors were 3.81 cents and 0.77 dB between rates. Each instrument stayed within 4.16 dB over the loud notes. At 48 kHz, try all 133 fingerings at 13 strengths from 0.25 to 1. The level rose with every increase in strength. The largest step between neighbouring keys at any one strength was under 1.87 dB. The 36 seeds gave 3,888 more notes. The largest readings were 3.81 cents, 0.422 peak and 90 ms from middle C up. The eight continuous controls on each size returned within 2.77 cents after the long sweeps. On tenor try 52 more seeds at full pressure on each of the 33 keys. All 1,716 peaks stayed below 0.377.

Extend the hold to 5.5 seconds with the first eight seeds. Check at 1.6, 2.1, 2.6, 3.1, 3.7, 4.2, 4.7 and 5.2 seconds where the peak over 200 ms reaches 42% of the peak of the note. On middle C a soprano player went just over five cents flat. Apply the same pull towards the centre of the note as on brass with a little less room at the edge. Leave the player's bends and vibrato outside this pull. All 864 notes then stayed within 4.63 cents on these readings.

## Air jets

Use the same [held notes](2026-12-29-held-wind-notes.md) with their original settings. The last five pan flute notes have a deliberate pulse. The other twenty have none. Each cell gives **recording / merged / revision**. On a near sine there may be too few harmonics to measure the slope. Omit those notes in the last column. Leave the ocarina as it was.

| Instrument | Notes | Centre, Hz | Quick change of centre, Hz | Quick change of a harmonic, dB | After removing slope, dB |
|---|---:|---:|---:|---:|---:|
| Concert flute | 5 | 902 / 779 / 794 | 21.64 / 1.28 / 14.39 | 1.23 / 0.10 / 0.95 | 0.93 / 0.19 / 0.75 |
| Piccolo | 4 | 1890 / 1691 / 1656 | 48.35 / 1.06 / 18.21 | 0.96 / 0.14 / 0.85 | 0.78 / 0.53 / 1.15 |
| Soprano recorder | 5 | 1052 / 1047 / 1048 | 17.20 / 1.95 / 5.07 | 1.31 / 0.44 / 1.10 | 1.46 / 0.65 / 1.27 |
| Pan flute | 11 | 801 / 738 / 737 | 40.30 / 16.87 / 10.13 | 1.36 / 2.03 / 1.34 | 0.84 / 0.97 / 0.62 |

### Where the flute catches the air

Listen to soft and strong low C. On the strong note the sixth harmonic lies 18.0 dB below the whole in the Iowa take, 36.5 dB below before and 17.5 dB below now. A stronger pulse of air alone brings up the second too much.

Read the returning wave a little before and after a full turn. With a spacing of an eighth of a turn either side, subtract the pair from √2 times the centre sample. This cancels the fundamental. With three sixteenths either side, use twice the cosine of 3π/8 instead. These two readings disagree in sign at the fifth harmonic. Moving between them changes the colour. Apply the first reading to the odd part of the wave and take it again a quarter turn away. Subtract the squares. A pure third gives a sixth with no constant pressure. All three readings colour the output. The wave that returns to the player is still the one from the pipe.

The quarter-turn sum passes the eighth and twelfth along with the fourth. Listen to the returning pressure across four successive cells. Give each outer cell weight `w` and each inner cell `0.5 − w`. The middle stays at the same instant even when the jet widens. For the eighth harmonic on a 32-cell pipe, a step is a quarter turn. The gain is `(1 − 4w) / √2`. Keep `w` between 0.005 and 0.225. On strong low C the eighth moves by 1.24 / 0.11 / 1.16 dB. The twelfth sits 40 / 26 / 39 dB below the whole.

Spreading the sound also took away too much air. Some of the jet misses the edge. Give it its own breath noise at the output rate, with a broad peak near 7 kHz. Across the five notes the power between harmonics from 6 to 12 kHz reaches −42 / −50 / −42 dB. The whole band above 4 kHz still has less power than in the recordings.

Check how the second and third move together. Express both in dB relative to the whole sound. Take the correlation between the two curves from 27.5% to 73% of each note, inside the hold. Take the median by strength, including another 46 straight notes from the Iowa flute. The soft notes give +0.31 / +0.99 / +0.47. The strong ones give −0.90 / −0.59 / −0.94. At medium strength the jet sometimes feeds both harmonics together. This gives −0.45 / +0.53 / −0.48. Across the extra notes the quick movement of the centre is 17.48 / 2.21 / 15.50 Hz.

Keep the [deliberate pulse](2026-12-29-held-wind-notes.md#a-flute-with-and-without-vibrato) as a separate choice. At full depth the measured rate is 4.80 Hz, the level change 1.44 dB and the pitch change 10.23 cents. The first harmonic moves 0.85 dB and the next five together move 2.83 dB.

### Three shorter pipes

- **Piccolo.** On A flat 6 the second harmonic falls near 3.32 kHz. The take is very bright. Ease that register in both bores. Measure the 95th percentile of each harmonic's level through the hold. The second and third come down by 4.2 and 3.3 dB at the instrument output. Match the K-weighted level over the hold with one gain per note and they still come down by 2.1 and 1.2 dB. The fundamental grows faster than the upper harmonics on a swell. On G7 the upper harmonics gain a little ground instead. On G7 the take sits about 26 cents sharp. Keep the centre of the model on the key and follow the smaller motion around it.
- **Recorder.** Let the returning air change how much the edge deflects the stream in the windway. On D5 and E6 it also reduces the fourth harmonic. On E6 the third comes up from −26 to −15 dB against −16 in the take. The large swells of this particular performance remain a job for the player.
- **Pan flute.** With the [same changes of pressure](2026-12-29-held-wind-notes.md#pressure-on-the-pan-flute), compare the fifth harmonic against the first. On B4 at 88% it goes from −24 to −12 dB against −10 on the recording. On the shorter B pipe at 94% it goes from −27 to −17 dB against −18. At the usual pressure the power between harmonics is −24 / −21 / −24 dB across the eleven notes. On straight notes the air spilling past the rim can change the fifth independently of the third. During a pulse they mostly follow one another. The ordinary notes still have less energy above 2 kHz than the takes.

### Checks on the jets

Use the three-rate check on the whole range again. The flute gives 228 notes, the piccolo 210 in each bore, the recorder 162 and the pan flute 192. The largest pitch error was 4.11 cents. The largest band change between rates was 1.23 dB. The largest spread over the loud notes was 4.76 dB. The same 36 seeds as on the trumpet gave 4,320 more notes. The largest readings were 4.30 cents, 0.341 peak and 70 ms from middle C up. At each semitone play thirteen strengths from 0.25 to 1. All four get louder at every step. The largest spread across the keys at one strength was 5.3 dB on flute.

Repeat the [flute angle check](2026-12-29-held-wind-notes.md) at the eleven angles and both ends of Vibrato. The largest peak across 10,032 notes was 0.401 at 369.99 Hz, with the angle at 20%, full vibrato, seed 17 and a rate of 44.1 kHz.

## Four seeds

A particular player might happen to hold one note very still. Repeat the 106 notes on the fourteen changed instruments with seeds 1, 17, 47 and 343. Compare each render to the same recording. The table counts how often the quick movement lies between half and twice the recorded amount. This is a check for large differences. It gives no extra credit for more movement.

| What moves | Brass, merged | Brass, revision | All fourteen, merged | All fourteen, revision |
|---|---:|---:|---:|---:|
| Level | 46 of 176 | 150 of 176 | 161 of 424 | 356 of 424 |
| Centre of energy | 17 of 176 | 165 of 176 | 46 of 424 | 346 of 424 |
| Harmonics relative to the whole | 37 of 176 | 152 of 176 | 102 of 424 | 374 of 424 |
| Harmonics after removing slope | 116 of 176 | 154 of 176 | 194 of 388 | 334 of 388 |

These are repeated players on notes used during tuning. The counts tell us how well the revisions carry across seeds. Other notes and players may behave differently. Nine of the notes have too few strong harmonics to measure slope. The last row leaves them out. Among the brass, the median ratio of model to recording for movement of the centre went from 0.20 to 0.96. For the trumpet alone it went from 0.20 to 1.10. On the tuba, movement of the individual harmonics is still small beside the recording. On tenor saxophone this ratio for the movement of individual harmonics went from 0.16 to 0.86. Listen for both too much and too little change.

### Does the movement last?

Hold [one chord](../../crates/kudelma-lab/scenes/brass-hold.scene) for ten seconds. All five players press and release their keys together. They use the normal breath mode. No wheel, LFO or random control moves. Listen from the attack to the first intake of air on the tuba, near five seconds. The trombone follows around seven seconds, then the horn, then the trumpets.

Measure each part alone to exclude beats between players. Read the quick changes in the centre of energy every 10 ms in two stretches of 1.25 s. Start 0.35 and 2.45 s after the press. On the open C4 the revision gives 7.55 and 7.61 Hz. The merged version gives 1.33 and 1.49 Hz. On the muted A3 the revision gives 7.41 and 3.43 Hz. The merged version gives 1.26 and 1.06 Hz. The [test](../../crates/kudelma-lab/src/sketch/tests/motion.rs) also checks the movement between harmonics during the second stretch on both trumpets.

Repeat the longer hold on the same 106 notes with seeds 1 and 47. In the second stretch the median quick movement of the centre goes from 1.45 to 6.75 Hz. With the supply set to Endless, start the later reading at 6.25 s. The median then goes from 1.40 to 7.35 Hz. These are comparisons between sketches. Many recordings end before these readings.

## Sources

- The [air jet study](2026-12-28-air-jets.md#sources) gives the papers by Fletcher, Douglas and Rindel, the recordings and their terms. The two spacings and the mix of the returning pressures are experiments here.
- The [conical reed study](2026-12-28-cones-and-reeds.md#sources) gives the pressure pulse and bore. [The notes and their terms](2026-12-28-cones-and-reeds.md#thirty-single-notes) stay with that study.
- W. Li, J.-M. Chen, J. Smith and J. Wolfe, [Vocal tract effects on the timbre of the saxophone](https://newt.phys.unsw.edu.au/jw/reprints/SMACtimbre.pdf), 2013, figure 2. The tongue and upper harmonics.
- UNSW Music Acoustics, [Saxophone acoustics](https://newt.phys.unsw.edu.au/jw/saxacoustics.html). The changing relation between harmonic frequencies and the resonances of the bore.
- The [clarinet study](2026-12-28-clarinets.md#sources) gives Fletcher's reed law, the travelling waves of McIntyre, Schumacher and Woodhouse, and Christine Bellomy's Iowa recordings.
- The [first brass study](2026-12-28-lips-and-bells.md#sources) gives the lip law, lengths, mutes and hand measurements.
- A. Hirschberg, J. Gilbert, R. Msallam and A. P. J. Wijnands, [Shock waves in trombones](https://doi.org/10.1121/1.414698), 1996. Why the outward wave changes shape on a strong note.
- N. H. Fletcher and A. Tarnopolsky, [Blowing pressure, power, and spectrum in trumpet playing](https://newt.phys.unsw.edu.au/music/people/publications/Fletcheretal1999.pdf), 1999. Pressure, the growth of the high harmonics and the role of the mouthpiece and bell.
- J. A. Moorer, [About This Reverberation Business](https://dev.kaud.io/docs/assets/pdfs/projects/moorer-reverb/moorer-paper.pdf), 1979, figure 4c. A filter in a comb's feedback loop.
- G. Marsaglia, [Xorshift RNGs](https://doi.org/10.18637/jss.v008.i14), 2003. The lab uses Kudelma's existing generator. The motion curves, combinations of paths and choices of frequency and depth are experiments here.
