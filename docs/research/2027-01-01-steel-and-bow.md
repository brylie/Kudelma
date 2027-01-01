# Plucked string references and the cost of a bow

The starting point is the [first listening build](2026-12-31-string-dynamics.md),
`f8cb447bf`. Only measurements enter the model. The recordings stay
outside the repository. All comparisons use 48 kHz, the usual controls,
a fresh voice for each normal pluck and no effects.

## Steel guitar

[Meta Steel Guitar v1.0.1](https://github.com/facebookincubator/Meta-open-sound/releases/tag/meta-steel-guitar-v1.0.1)
has 375 individual plucks on six strings from E2 to C6. The
[collection lists the instrument under CC0](https://github.com/facebookincubator/Meta-open-sound).
The archive matches the published SHA-256 digest
`c48be95e9caf6eea324e6f60022b118b5097537765243b243dbd7af0a4952928`.

Compare the three recorded strengths with pulls of 0.35, 0.65 and 1.
The correspondence is approximate. Average the two recorded channels.
Start at the first millisecond with more than 6% of the strongest
millisecond's power in the first two seconds of the take or the
1.25 seconds of the model. For the attack, apply a Hann window to
the first 60 ms and sum the FFT power above each cutoff as a share
of the total. Measure the level of each later window against 20 to
80 ms. Use the median for each pitch and strength across strings.

After looking at the full set, tune on even MIDI numbers. Check the
other 22 pitches at all three strengths separately. These are mean
absolute differences over those 66 pairs. They describe this guitar
and this choice of strings and strengths.

| Measure | Before | After |
|---|---:|---:|
| Attack power above 2 kHz | 7.28 dB | 3.78 dB |
| Attack power above 5 kHz | 7.11 dB | 5.47 dB |
| Attack power centroid | 313 Hz | 220 Hz |
| Level at 120 to 200 ms | 2.18 dB | 1.91 dB |
| Level at 400 to 600 ms | 4.99 dB | 4.00 dB |
| Level at 850 to 1100 ms | 7.49 dB | 5.37 dB |

A light pick took too little time to let go, especially low down.
Give it longer, add more contact sound for a firm pick and let the
first motion die further up the neck. At the strongest pull the
median share above 5 kHz still falls 4.9 dB short.

## Two partial references

Both Freesound pages mark the sounds CC0. We used the high-quality
MP3 previews, decoded to mono. Compression, recording distance and
the unknown playing strength all limit what we can infer. Use a pull
of 0.75 for both.

[Koto C4](https://freesound.org/people/--DeletedUser--/sounds/223958/)
has a koto attack mixed with an edited sustain. Take only the first
40 ms from the first millisecond over 4% of peak power in the first
100 ms. With the same spectral measure, the share above 1.8 kHz is
−2.9 dB. At 261.63 Hz the model moved from −14.2 to −10.7 dB. The
short pick sound and brief emphasis near the ninth partial bring
it closer. We cannot tell where the edit begins. Leave the sustained
sound alone and check other notes by ear.

[29.Lute by miguelab1998](https://freesound.org/people/miguelab1998/sounds/408576/)
is a detuned lute with several pitches sounding together. For each
band, sum power within 6 Hz of its centre in 200 ms Hann windows,
every 100 ms from 0.6 to 2.7 seconds after the start of the sound
(277 ms into the file). Fit a straight line to dB against seconds.
Compare with one model note at each frequency.

| Band | Recording | Before | After |
|---|---:|---:|---:|
| 352 Hz | −4.68 dB/s | −11.80 dB/s | −10.01 dB/s |
| 380 Hz | −8.64 dB/s | −9.83 dB/s | −8.28 dB/s |
| 414 Hz | −6.07 dB/s | −8.98 dB/s | −7.48 dB/s |
| 432 Hz | −12.10 dB/s | −8.42 dB/s | −6.95 dB/s |

Only the 352 and 414 Hz bands follow a straight line to within
0.25 dB RMS. Both suggest less loss on the upper courses. The model
still beats more strongly, with about 4 dB of scatter. At 432 Hz the
difference grew. We cannot identify each string from this one sound.
Keep the tuning, attack and body modes as they were.

## Kora

We found no isolated kora take with clear open terms. The
[Kora Workshop tuning examples](https://thekoraworkshop.co.uk/about-the-kora/how-to-tune-your-kora/)
list pitches but give no open licence for the sounds. Street and
festival recordings mix other sounds with the strings. Keep the
estimate until separate plucks can tell us how a thumb and a finger
release the low, middle and high strings.

## Checks

The release lab played steel guitar, lute and koto at two strengths.
The reported pitch errors at 44.1, 48 and 96 kHz were at most 0.5
cents. In the 20 second random control runs the peaks were 0.39,
0.50 and 0.48 respectively. No sample reached the limit or became
non-finite.

For the bow, reuse the stopping distance when the requested speed,
acceleration limit and length have stayed the same. When the hair
sticks, the grip recovers at a rate set by the sample rate alone.
Keep every player, filter, delay, random draw and control update.

Compare the sample bits with the starting build at 44.1, 48 and 96
kHz. Run the six instruments through all nine techniques, alone and
in groups of eight. Vary pitch, weight, speed and arm position, turn
the bow and release the gate. All 16,612,992 output samples matched.

The release lab at 48 kHz takes the least time for a block of 4,800
samples out of 20 blocks. The unit is percent of real time on this
machine. The target for 64 voices is below 16%. The margin is small
and other work on the machine affects the figures.

| Instrument | 64 solo voices before | 64 solo voices after |
|---|---:|---:|
| Violin | 16.51% | 15.81% |
| Viola | 16.53% | 15.70% |
| Cello | 16.30% | 15.75% |
| Double bass | 16.62% | 15.64% |
| Viola da gamba | 16.45% | 15.77% |
| Erhu | 13.94% | 13.16% |

One solo voice took 0.21% to 0.24%. The lab reports groups in powers
of four. To time exactly 64 players in sections, run eight groups of
eight violins directly in the DSP at 100 to 163 Hz in 9 Hz steps.
Use the usual section settings, including 12 cents of vibrato. Hold
one note per group and alternate the two builds over 36 blocks of
4,800 samples. The minimum fell from 21.19% to 18.39% and the median
from 21.73% to 18.83%. This remains above the target.
