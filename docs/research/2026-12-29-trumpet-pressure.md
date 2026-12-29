# How the trumpet brightens as the player blows

29 December 2026. A closer look at the B flat trumpet in the [wind study](2026-12-29-moving-wind-harmonics.md). Brylie heard the edge come through as the air sped up, then small changes in the breath that should move the harmonics too. The earlier player here is [81329a3ce](https://github.com/brylie/Kudelma/commit/81329a3ce079329f96188e03fc8318ccf6af7422).

## Where the pressure stopped working

Hold a strong middle C. At 60% pressure a small push changed the tone. At 70% it barely changed anything. The player still moved the lips, so a plot of the variation in each harmonic could miss this.

Three limits coincided. With key velocity one, the control of pulse width reached its ceiling just above 60%. The vibrating lip reached its own limit at 67%. A level envelope was already at its maximum. The rounding of the first pulse followed the time since the key went down. A player easing off and then blowing again on the same key had already used up that part of the attack.

Start with the [slow swell](../../crates/kudelma-lab/scenes/trumpet-swell.scene). Keep the key down as the pressure rises from 40% near 1.9 s to 86% near 3.1 s. The ninth harmonic gains about 19 dB against the second over this rise. It gained about 4 dB before.

Try the [pressure scene](../../crates/kudelma-lab/scenes/trumpet-pressure.scene). Two runs use the same seed, note and supply of air. In one run remove the `lfo` line. The other adds a sine of ±1.2 percentage points to the pressure at 4 Hz. The sine is a test signal. Leave it off for listening to the player's own movement.

For each run, read the level and the strength of the second, ninth and sixteenth harmonics. At 48 kHz, read 2,048 samples every 20 ms, starting at 500 ms. Sum power within 0.34 of a harmonic spacing on either side of each peak. Subtract the plain trace in dB. Multiply the difference by the sine at the centre of each window. Twice the mean over eight cycles gives the change in step with the pressure.

| Strong C4, response in dB | Whole note | 523 Hz | 2,355 Hz | 4,186 Hz |
|---|---:|---:|---:|---:|
| Earlier at 70% | 0.000 | 0.000 | 0.000 | 0.000 |
| Revision at 70% | 0.066 | 0.039 | 0.105 | 0.156 |
| Revision at 85% | 0.040 | 0.025 | 0.062 | 0.093 |

A gain change alone gives the same answer in all four columns. On the second push in the [held key test](../../crates/kudelma-lab/src/sketch/tests/motion/trumpet.rs), the player goes from 60% to 40% at 600 ms and back to 60% at 1.1 s. The ninth harmonic gains 19.0 dB against the second between the windows starting at 900 and 1,540 ms. It gained 6.5 dB before. This test and the small ripple catch different faults.

## How one breath reaches several bands

[David Luce and Melville Clark Jr.](https://www.ibew.org.uk/dvarch/DV04046.pdf) measured how the partials of brass notes start. They found a delay in the higher ones and short changes in their level during the attack. The pattern depends on the note. [Jean-Claude Risset](https://minio.la.utexas.edu/webeditor-files/france-ut/pdf/risset_2.pdf#page=4) describes how relating the higher harmonics to the strength of the note could give each one its own time of arrival.

A useful example in Kudelma is the [bowed string](../../crates/kudelma-dsp/src/bowed/wood.rs). Small changes in the player's [hand](../../crates/kudelma-dsp/src/bowed/hand.rs) take the harmonics up and down different slopes of the body's response. The trumpet has an air column. A weak wave already returns from its bell. Its [lip model](2026-12-28-lips-and-bells.md#where-the-pulse-comes-from) gives us the motion that starts each pulse.

1. **Let a push reach the lip.** Ease into the limits of both lip drive and pulse width. A small change of opening changes the pressure above the starting threshold. Keep the lip oscillator's own limit. The player's pressure is a control in relative units. It is not a measurement of air speed.
2. **Follow the vibration.** The square of the amplitude of the lip mode settles near drive less loss. Divide it by that value for a normal breath at this velocity. Follow the result with averages of 7 and 22 ms. The faster one leads as the lips begin to vibrate. Their difference gives a first swell. A longer memory lets the pulse narrow over about 124 ms on low notes or as little as 12 ms on a strong high note. It empties quickly when the lip stops. The [player](../../crates/kudelma-lab/src/sketch/trumpet/player.rs) keeps all three values across a slur. The age of the key still sets the pitch lock and the puff at the tongue.
3. **Change the flow near closure.** On a low soft note a small change in the width of the whole pulse moved too many harmonics together. Let the slit also shorten as the lips meet. If the ordinary flow is `u` between zero and one, use `u (1 − c (1 − u)²)`. This leaves both endpoints alone. For `0 ≤ c ≤ 1` the slope stays at least `1 − c`. Tension and small movements of the lip edge vary `c`. This is a trial curve. [Stevenson, chapter 3](https://www.acoustics.ed.ac.uk/wp-content/uploads/Theses/Stevenson_Samuel__PhDThesis_UniversityOfEdinburgh_2009.pdf) measured opening area against height in brass players, including horn players. Those observations motivate the distinction. They do not give this curve for a trumpet.
4. **Move a peak across the harmonics.** [Kemp and Smith](https://www.ibew.org.uk/dvarch/DV03760.pdf) found that how far the lips enter the cup affects impedance peaks. Their measurement used still lips. In the [sketch](../../crates/kudelma-lab/src/sketch/trumpet.rs) let pressure, vibration and lip position move a broad peak near 1.32 kHz against a narrower one at 1.305 kHz. Keep the travel time and loss of the returning wave separate from that motion. As in the [saxophone](../../crates/kudelma-lab/src/sketch/saxophone.rs), interpolate the integrator gain between gestures. Run the filter every sample.
5. **Let the outward wave steepen.** [Fletcher and Tarnopolsky](https://newt.phys.unsw.edu.au/music/people/publications/Fletcheretal1999.pdf) measured the increasing reach of the high harmonics with pressure. Use the first correction from the [trombone](2026-12-29-moving-wind-harmonics.md#what-changes-in-the-air-column), a centred derivative of the squared pulse. Use a scale of 29 microseconds on the trumpet and keep 42.5 on the trombone. Only the outgoing pulse takes this route. The return stays stable. A broader upper peak near 3.75 kHz and a separate path for air near 2.62 kHz let the ring and the puff change separately.

The timing, peak movements and weights are choices from these trials. No recording plays inside the instrument. The settings of the other brass players stay their own.

## Listen at two time scales

Play the [trumpet phrase](../../crates/kudelma-lab/scenes/trumpet.scene) from 3.3 s. Listen to the soft and strong middle Cs, then to the same note through the straight and cup mutes. Try the [quintet](../../crates/kudelma-lab/scenes/brass-quintet.scene) and the [held chord](../../crates/kudelma-lab/scenes/brass-hold.scene) with the old and new players. Match each pair in level once. Listen to the first 300 ms separately from the next two seconds.

The reference is [Aren Van Houzen on B flat trumpet](https://theremin.music.uiowa.edu/MISBbtrumpet.html), University of Iowa Electronic Music Studios, without vibrato. The [terms](https://theremin.music.uiowa.edu/mis.html) allow this use. The recordings stay outside the repository. Use concert pitches, equal temperament at A = 440 Hz, rounded to four decimals in Hz. Play open at 0.25, 0.68 and 1 for pp, mf and ff. These are choices of key velocity. The recordings give us sound at a microphone, with no simultaneous record of the player's mouth pressure.

Use E3, A3, C4, E4, A4, C5, E5, A5, C6 and D6 for the trials. Leave the other 25 semitones in that range at all three dynamics for a check after setting the model. All 105 takes come from one player. The [earlier study](2026-12-29-moving-wind-harmonics.md#compare-the-hold) already used the extra notes. They only test generalisation within this pass.

### Attack

Follow the peaks at multiples of the tracked pitch below 10 kHz. Use Hann windows of 13 ms or four periods, whichever is longer, every 2 ms. Use each harmonic number times the written frequency when finding the power weighted centre, so a change of pitch alone keeps the same centre. Mark zero at the first frame within 12 dB of median harmonic power from 300 to 860 ms. Compare with the note's own centre 300 to 730 ms after that marker. Each cell below takes a median over a short interval, then over the first or last five trial pitches.

| Change of centre in Hz | At the marker | 12 to 22 ms | 46 to 65 ms | 146 to 180 ms |
|---|---:|---:|---:|---:|
| Lower mf, Iowa | −170 | −81 | −96 | −93 |
| Lower mf, earlier | −106 | −135 | −120 | −39 |
| Lower mf, revision | −198 | −75 | −125 | −56 |
| Upper ff, Iowa | −309 | −101 | −10 | −69 |
| Upper ff, earlier | −165 | −193 | −186 | −77 |
| Upper ff, revision | −360 | −110 | −30 | −17 |

The first low swell now gives way to a darker sound. The high notes brighten sooner. The later dip on a loud high note is still small. The amount of air is a different question. Use the [gaps between harmonics](2026-12-29-moving-wind-harmonics.md#listen-for-the-entrance) from 1.8 to 3.5 kHz. On the ten medium notes at 24 ms that estimate gives −24.0 dB for Iowa, −27.7 before and −25.2 now. During the hold the same figures are −42.0, −42.9 and −41.5 dB.

### Hold

Read the same peaks every 10 ms from 320 to 3,030 ms with a 50 ms window. Use the sum of peak powers for the level of the note. For quick changes subtract a centred triangular average reaching 250 ms each way, reflecting the ends. For slower changes take differences 900 ms apart. Work in dB. For each harmonic, divide its covariance with the level by the variance of that level. A result of two means a rise of about 2 dB in that harmonic for a 1 dB swell. This describes the recording. Only the paired pressure test above can say which change the control caused.

Compare each slope with its counterpart on the same recorded note. Keep the harmonics whose median share of the recorded power is above −35 dB. Find the median absolute error over these harmonics on one key, then over all 75 reserved notes. In the first two rows the unit is dB per dB. For the next three rows compare the median share of each harmonic against the whole note. The strongest harmonics are above −28 dB on the recording. The weaker ones lie between −48 and −28 dB. Sum peak powers in the top band and use only cases above −52 dB on the recording. The last row compares the median centre over the hold.

| Median absolute error | Earlier | Revision | Notes closer |
|---|---:|---:|---:|
| Response to quick swells | 0.77 | 0.56 | 51 of 75 |
| Response to slower changes | 0.83 | 0.59 | 52 of 75 |
| Strong harmonics, dB | 0.84 | 0.96 | 27 of 75 |
| Weaker harmonics, dB | 2.32 | 1.90 | 51 of 75 |
| Share from 6 to 10 kHz, dB | 3.20 | 1.28 | 39 of 49 |
| Centre of harmonic energy, Hz | 38.9 | 44.0 | 35 of 75 |

Repeat with seeds 47, 149, 531 and 3011. Both median slope errors fell on every run. On the medium trial C4 alone the quick movement of level was 0.128 dB in the take, 0.076 before and 0.134 now. The ninth harmonic still moves less than in the recording, at 0.460, 0.227 and 0.282 dB respectively. On the strong C4 that harmonic gives 0.227, 0.173 and 0.226 dB.

Listen particularly to the soft B5 and the medium B flat 3. Some quiet notes still change too much as a group. Apply the [principal component check](2026-12-29-moving-wind-harmonics.md#compare-the-hold) to quick changes in each harmonic's share in dB. Select the harmonics within 29 dB of the recording's total and use that set on both models. Keep notes with at least four. On the reserved quiet notes the first component accounts for a median 56% on Iowa, 73% before and 82% now. The average spectrum and the movement need separate judgements. These figures do not decide the listening comparison.

## Checks

- Run `cargo test -p kudelma-lab --lib sketch::tests::motion::trumpet`. Each of the three tests failed on the earlier voice. The [lip tests](../../crates/kudelma-lab/src/sketch/lips/tests.rs) check the derivative on a ramp. The [player tests](../../crates/kudelma-lab/src/sketch/trumpet/tests.rs) start the lip late, pause, and swell again.
- Repeat the [brass range checks](2026-12-29-moving-wind-harmonics.md#checks-on-the-brass) across 44.1, 48 and 96 kHz including both mutes. The 630 notes stayed within 3.31 cents, 50 ms from C4 up, 0.310 peak, 3.19 dB spread and 0.59 dB change in an octave. The continuous controls returned within 3.18 cents after a minute of cycling each one.
- Repeat every soft key from C4 to D6 with 36 seeds and all three mute settings. Across 2,916 notes the latest onset was 50 ms. On the ten lab keys at three velocities, the same 36 seeds stayed within 4 cents through 5.5 seconds. Check 12 of these seeds for eight seconds. Leave out windows that cross an intake of breath. The largest deviation was 4.20 cents or less.
- At 48 kHz vary pressure from 40% to 100% in steps of five points on the ten lab keys, at all three velocities and all three bell settings, with endless air. Separately vary velocity from 0.05 to 1 in steps of 0.05 on every semitone at normal pressure. Check both the level and the level of the first difference relative to it, a rough measure of brightness. Both rise through both sweeps. With 48 seeds on each key at full velocity and pressure, tongued and accented, the largest peak in the first 820 ms of 3,360 notes was 0.478.
- The [lab report](../dev/commands.md#the-instrument-lab) at 48 kHz gave 4,808 bytes and 0.24% of real time for one open trumpet, 15.0% for 64. A separate stress test with 64 muted voices reached 16.24% on some runs. That leaves little room against the 16% target. Timing depends on the machine. The shared wave calculation left all 180 trombone probes identical sample for sample. The pressure, swell, trumpet, trombone, horn, tuba and two ensemble scenes differed by less than 0.000002 per sample between the native and WebAssembly players.
