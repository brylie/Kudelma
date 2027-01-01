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
from 21.73% to 18.83%. That build still exceeded the target.

## String Section

Compare with `7e01093dd` on an Apple M1 Pro with rustc 1.100.1.
Keep all eight players in each of eight sections. The section can
reuse each player's speed, weight and contact point once everyone
has heard the latest strike and joined at full level. A change to
those controls, the players, their differences or their drift ends
the reuse. Each hand still moves and reads its delayed pitch and
gate on every sample.

A steady stroke follows the arm between updates without working
out its shape again. The two waves use the same angle to measure
their loss, and each reads with the six polynomial weights directly.
The body filters, the bow noise and the rate of every update stay
the same.

Use the release lab's `report::cost` for exactly eight copies.
Each run takes the shortest of twenty 4,800 sample blocks at 48 kHz.
The table gives the median of three runs and the range across them.
Alternate which build runs first. The clock returns seconds.

```rust
use kudelma_lab::{find, report};
use std::time::Instant;

let clock = |play: &mut dyn FnMut()| {
    let start = Instant::now();
    play();
    start.elapsed().as_secs_f64()
};
for id in ["violins", "violas", "cellos", "double-basses"] {
    let cost = report::cost(find(id).unwrap(), 8, Some(&clock));
    println!("{id} {:.3}%", cost.percent.unwrap());
}
```

| Eight sections | Before | After |
|---|---:|---:|
| Violins | 20.059% (19.534 to 20.079%) | 15.494% (15.327 to 15.604%) |
| Violas | 19.603% (19.571 to 19.906%) | 15.534% (15.479 to 15.581%) |
| Cellos | 19.438% (19.388 to 19.535%) | 15.273% (15.159 to 15.317%) |
| Double basses | 19.397% (19.204 to 20.015%) | 15.234% (15.231 to 15.241%) |

The same lab runs for 64 solo copies of each of the six instruments
gave medians from 10.88% to 12.88%. The lab measures held notes.
It gives no upper bound for a busy machine or a passage with rapid
changes to the controls.

Repeat the direct violin test above, with bow turns. The minimum
fell from 18.51% to 15.11% and the median from 18.94% to 15.70%.
Run all six section choices directly as well, including the two
without section entries in the lab. In instrument order, the
minimum and median of 36 blocks were as follows.

| Section | Minimum | Median |
|---|---:|---:|
| Violins | 15.247% | 15.741% |
| Violas | 14.995% | 15.372% |
| Cellos | 15.444% | 15.725% |
| Double basses | 15.532% | 15.770% |
| Violas da gamba | 15.285% | 15.946% |
| Erhus | 13.249% | 13.792% |

Compare the bits against `7e01093dd` at 44.1, 48 and 96 kHz.
Repeat the solo and section comparison above, then hold each
technique with steady and changing controls. Include player counts
of 3, 8 and 12, delayed strikes, gate lifts, new seeds, resets and
state transfers. Check the mix at every sample and individual
players every seventeenth sample in the changing section test.
All 37,695,240 output samples and the individual checks matched.
