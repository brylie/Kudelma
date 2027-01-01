# Hand chimes, tubular glockenspiel and balafon

What separates these three attacks? The low hand chime swells after
its clapper hits. The high tube speaks at once. The lowest balafon
keys start with more energy in an upper mode than at the pitch.

## What we measured

The [VCSL survey](2027-01-01-vcsl-survey.md) covers the local CC0 copy of
[Versilian Community Sample Library 1.2.2 RC](https://versilian-studios.com/vcsl/).
We used all 100 strikes in these three folders. No take ships with the model.

| Folder | Takes | Sounding register | How we read the name |
|---|---:|---|---|
| Hand Chimes | 19 | C4 to C7 | One octave above the label |
| Tubular Glockenspiel | 27 | G6 to A7 | Six octaves above the label, three strengths |
| Balafon | 54 | C♯4, F4, C5, F5, C6, F6 | One octave above the label, three beaters at three strengths |

These are pitch targets. Some tubes are far from equal temperament.
We kept the tuning of the recordings and played the models at concert
pitch with A4 at 440 Hz. We mapped the three strengths to 0.33, 0.67
and 1. Hand Chimes has one layer. We used full strength there.

Read the first channel at 48 kHz. Start the recording at 2% of its
peak. Start the model at the gate. Use the usual strike point, half
Hardness, Ring at 1 and no damping. Apply a Hann window, zero pad to
one second and divide the Fourier magnitude by the window length in
samples. Take the largest peak within 10% of the note as the fundamental.
For the competing tone, take the strongest other peak more than 75 Hz
away. The strongest tone can change from one window to the next.

The table gives median absolute differences between model and recording
in dB. Rise compares the fundamental in the first 40 ms with 50 to
180 ms. Fall compares that second window with 250 to 500 ms. The two
balance columns compare the competing tone with the fundamental in
each of the first two windows. These are fits to the same strikes used
to choose the modes.

| Instrument | Rise | Fall | Attack balance | Body balance |
|---|---:|---:|---:|---:|
| Hand Chimes | 4.2 | 0.7 | 5 | 9 |
| Tubular Glockenspiel | 2.3 | 1.6 | 4 | 6 |
| Balafon | 3.8 | 1.9 | 5 | 5 |

## What shapes each voice

The hand chime is a fork coupled to a tube. See
[Acoustics of Choirchimes, JASA 93, 2382 (1993)](https://pubs.aip.org/asa/jasa/article/93/4_Supplement/2382/662111/Acoustics-of-ChoirchimesTM).
We let the first mode rise for about 18 cycles while the clapper
modes decay. At C4 the fundamental rises 6 dB in the recording and
7 dB in the model. At C5 the figures are 7 and 2 dB. At C7 the
model loses its upper tones too quickly.

For the short tubes we started with the bending modes of a beam
free at both ends. See [Tom Irvine, section 9.1.7](https://www.vibrationdata.com/tutorials2/Shock_Vibration_Response_Spectra.pdf#page=90).
The second mode runs from about 2.74 times the note on the longest
tube to about twice the note on the shorter tubes. The very short
high mode represents the tap near 9 kHz. At G6 the strongest upper
tone starts 15 dB below the note in the loud take and 13 dB below
in the model. Individual tubes decay unevenly. From the body to
750 to 1000 ms, loud D7 falls 7 dB in the recording and 18 in the
model. G7 falls 39 and 24 dB respectively.

For the wooden keys see [I. Bork on bars and resonators (1995)](https://www.sciencedirect.com/science/article/pii/0003682X9593953F).
The [communities' description of the balafon](https://ich.unesco.org/doc/src/17331-EN.pdf#page=26)
describes gourds and rubber beaters. [Balla Kouyaté](https://necmusic.edu/faculty/balla-kouyate/)
also plays chromatically. The module follows the patch tuning. It
does not prescribe the tuning or playing style of any community.
We paired Soft, Rubber and Hard with the softM, tradM and hardM
recordings. Rubber is a design choice. The file names alone do
not tell us the material.

The second bending mode moves from 3.86 to about 2.5 times the
pitch. A short group at two, three and five times the pitch follows
the first mode's motion. This approximates the buzz without simulating
the membrane. A slower rise of the first mode on the longest keys
brings out the strike. At C♯4 with the hard beater the strongest
upper tone starts 24 dB above the note in the loud take. Our first
fit gave 5 dB. The slower rise and stronger bending modes give 22 dB.
At F4 the model still gives only 13 dB against 27 in the take.

## How to repeat the checks

Render the three solo scenes and the group from the project root.

```sh
cargo run --release -p kudelma-lab -- render crates/kudelma-lab/scenes/{hand-chimes,tubular-glockenspiel,balafon,chimes-and-balafon}.scene -o /tmp/chimes
```

Each solo repeats the same six notes with an LFO and a random source.
In the group, check whether you can still follow the wooden keys after
the tubes enter. Compare the long chime tail with a chime stopped by
a Damp cable in the module.

We swept every lab control at C5 on Hand Chimes and Balafon and at
C7 on Tubular Glockenspiel. All pitched readings stayed within 0.1 cent.
Full damping left no measurable pitch. At C5 the lab measured Balafon
brightness at 645, 936 and 1094 Hz from Soft to Hard.

Across the 16 pitches in the lab report, soft and loud notes stayed
within 0.1 cent. The longest attack took 20 ms. Changing the sample
rate from 48 to 44.1 or 96 kHz changed octave levels by at most
0.8 dB. In 20 seconds of random controls no sample reached the limit
or lost its finite value.

| Model | One voice | 64 voices | Peak with random controls |
|---|---:|---:|---:|
| Hand Chimes | 0.07% | 2.82% | 0.13 |
| Tubular Glockenspiel | 0.07% | 2.96% | 0.29 |
| Balafon | 0.07% | 3.23% | 0.57 |

Costs are fractions of real time for the sounding bodies at 48 kHz on
the development machine. Each uses less than 1 KB per voice.
