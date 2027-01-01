# Which instrument plays each recorded sound?

On 2027-01-01 we checked all 4,231 files in the local
[Versilian Community Sample Library](https://versilian-studios.com/vcsl/)
1.2.2 RC archive (CC0) against the SHA-256 values in the download manifest.
All opened and contained finite, non-silent audio. The archive hash is
`d7bd399a124ad36f40233a1288c1ec2499567d67ae34745b1c9c107fbe081698`.
See [how to get the same files](../dev/acoustic-review.md#the-shared-folder-of-recordings).
We measured the recordings offline. No sample plays in a patch.

## Reading the [104 rows](2027-01-01-vcsl-survey.csv)

One row represents an instrument folder, including its subfolders.
Several folders can describe the same instrument. A single folder can
also contain more than one. The Conga filenames distinguish Quinto, Conga
and Tumba. The route column records the instrument to compare, including
possible ways to group variants. Status refers to [main at the start of
the study](https://github.com/brylie/Kudelma/tree/0d78ef82f9383662b7565643f41433dce6b8ad79).

| Status | Folders | Meaning |
|---|---:|---|
| first | 6 | Five voices inside Bars and Bells. Two sets of tubular bells. |
| solo | 22 | A named module can play the instrument. A match by ear is still open. |
| family | 6 | A named option inside Bars or Shaker. |
| relative | 8 | A related instrument exists. Compare the technique and the range before reusing it. |
| lab | 10 | The lab has a grand, an upright and a tambourine. The makers identify reference sets, including a legacy Kawai. |
| new | 45 | No direct match. |
| consult | 4 | Check the specific tradition, permitted use, playing techniques and tuning before modelling. |
| electronic | 3 | Electronic keyboards. Keep separate from the acoustic piano comparisons. |

The archive spells out the four recorder sizes. The existing Recorder is
the soprano. The saxello needs a separate comparison from the soprano sax.
The concert harp and folk harp need different ranges and body measurements.
Đàn tranh is a zither. The five harpsichord sets include one whose maker
is unknown. Keep key releases separate from plucks, and the bowed psaltery
separate from the plucked one. For the piano comparisons see
[the grand and upright study](2027-01-01-pianos.md).

## How to repeat the measurements

For each file use channel one at the original rate. Start at the first
sample reaching 2% of the absolute peak. Split the remaining signal into
non-overlapping 10 ms windows, rounding the length down to whole samples
and padding the last window with zeros. Find the loudest window by RMS.

- **peak_ms** is the start of that window relative to the onset.
- **last_20_db_ms** is the end of the last window within 20 dB of that
  maximum. Longer holds, rolls, silence between hits and room sound all
  affect it. A designer cannot read a decay constant from this number.
- **early_centroid_hz** and **body_centroid_hz** use 0 to 40 ms and 50
  to 200 ms after onset. Take the power-weighted mean frequency of the
  positive spectrum including DC, with a symmetric Hann window and a
  32,768 point real FFT. Round each result to the nearest hertz.
  Omit a window if less than half of it is present. **body_count** gives
  the number of usable second windows.

Take the median of each column in each folder, rounded to the nearest
integer. These summaries help find useful contrasts. The mixes of notes,
mallets, releases, takes and microphones differ. Use individual strokes
at the same sounding pitch for a fit. The VCSL name alone is unreliable.
For instance the C4 marimba and C4 xylophone here both sound near C5.

## The five solo instruments

### What dies away

We filtered the fundamental on channel one of the struck notes. We
excluded the bowed vibraphone. For each note, use the sounding key at
A440, an octave above the label for these four sets. Resample to 48 kHz,
trim to the 2% onset and pass the note through a third-order Butterworth
bandpass from 93% to 107% of that frequency. Compare RMS in the 50 to
100 ms window and the same window a little later. Keep the pitch and
the usual mallet for the model. The recorded column gives the median of
the takes. A larger drop means a shorter note.

| Instrument and sounding key | Takes | Gap between window starts | Recorded drop | Bars | Solo |
|---|---:|---:|---:|---:|---:|
| Marimba C5 | 3 | 500 ms | 13.9 dB | 30.3 dB | 15.2 dB |
| Xylophone C5 | 6 | 200 ms | 4.7 dB | 18.0 dB | 4.5 dB |
| Xylophone C6 | 6 | 200 ms | 10.7 dB | 25.1 dB | 11.4 dB |
| Vibraphone D5 | 4 | 500 ms | 3.1 dB | 5.5 dB | 3.4 dB |
| Glockenspiel C6 | 3 | 500 ms | 3.8 dB | 3.8 dB | 3.8 dB |

The C5 xylophone files have C4 in the name. The six takes cover soft,
medium and hard mallets at two strengths. The glockenspiel C6 already
matched. At G6 the drop was 7.8 dB against 4.9 dB, and at C7 it was
10.9 dB against 6.4 dB. A shorter high register closes part of the gap.

We changed the loss of the first bending mode only. A blanket increase
in Ring also holds the tap and the high modes. The low marimba and
vibraphone recordings sometimes get louder between the windows. The
model still decays there. We limited the extension to twice the original
time so the bars always lose energy. The xylophone factor is 2093
divided by frequency in Hz, bounded to 2.2 through 4. The vibraphone
uses 950 divided by frequency, bounded to 1.15 through 2. The glockenspiel
uses 1046.5 divided by frequency, bounded to 0.8 through 1.

### The tube strike

In Tubular Bells 2, the files `TB_hit_C4_v4_1.wav` and
`TB_hit_F5_v4_1.wav` span the panel range. With the existing pairs
alone even the hardest mallet falls short of the recorded brightness.
We added four modes using the same damped resonators as the other
tones. In the first 100 ms of C4 we found peaks near 1069, 1402,
1771 and 2168 Hz. In F5 the first three move near 2759, 3541 and
4392 Hz. The highest ratio there is an estimate. We interpolate the
four ratios linearly in frequency. A soft mallet excites less of the
top pair.

We tried matching the four loud upper peaks independently at C4 and
C5. This picked different modes at each end. It made the top notes too
bright. Keeping the same modes across the range and reducing their
lifetimes on higher notes brought the tail closer too. The gains,
polarities and lifetimes are estimates. From E4 up, the times fall
with the inverse square of frequency to a quarter of the low values.

For the comparison use every natural key C4 through F5 at v2 and v4
(22 strikes). Use velocities 0.5 and 1 with the usual mallet. Use
the survey onset and power centroid after resampling to 48 kHz,
with a 24,000 point transform. The table gives the mean absolute
difference in Hz from the recorded centroid in each window.

| Window | Bells | Two independent fits | Tubular Bells |
|---|---:|---:|---:|
| 0–40 ms | 684 | 320 | 233 |
| 300–500 ms | 292 | 322 | 194 |
| 800–1100 ms | 233 | 230 | 123 |

At full velocity C4 still lacks brightness in the first window (1484
against 1996 Hz). C5 comes close (2049 against 2054 Hz), but drops
about 10 dB from the first window to 300–500 ms. The recording drops
about 4 dB. Over all 22 strikes the mean absolute error in this drop
is 3.5 dB for both Bells and Tubular Bells. Listen for this change in
level as well as the change of colour.

The extra modes made full strikes at the bottom too loud. The spread
from C4 to F5 was 6.7 dB on the four lab keys. We scaled the push on
all modes by the same factor to keep the attack colour. For velocity
`v` from 0 to 1 and position `s` from C4 (0) to F5 (1) in Hz, the
factor is `1 / (1 + v × (1 − 0.9 × s))`. The spread fell to 2.0 dB.

### Lab checks

We saved a report from the revision above and ran the same instrument
lab with the solo response. The lab tests the sounding body. The module
tests cover the stereo output, motor, swaps and gate behaviour.

| Instrument | Largest pitch error, cents | One voice | 64 voices | Largest band change at 44.1 or 96 kHz |
|---|---:|---:|---:|---:|
| Marimba | 0.008 | 0.074% | 3.12% | 0.54 dB |
| Xylophone | 0.003 | 0.130% | 3.12% | 0.79 dB |
| Vibraphone | 0.005 | 0.074% | 3.11% | 0.22 dB |
| Glockenspiel | 0.002 | 0.073% | 3.14% | 0.62 dB |
| Tubular Bells | 0.359 | 0.103% | 4.68% | 0.18 dB |

The measurements cover 23 keys at soft and full velocity. Costs are
percent of real time for a release build at 48 kHz on this machine.
Each voice used 704 bytes. No sample reached the limiter or became
non-finite in the 20 second random runs. Eleven positions per lab
control included silence near full damping. The recorded vibraphone
comparison covers strikes only. Listen separately to the motor on a
long held note.
