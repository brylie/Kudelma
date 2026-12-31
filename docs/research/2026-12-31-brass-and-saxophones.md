# A brass quintet and a saxophone quartet in the library

31 December 2026. Can a player hear the small changes within a note in a patch, then still pick out that voice in an ensemble? This follows the [first twelve wind modules](2026-12-30-wind-library.md).

## Play one chord

Open the [brass quintet](../../patch-library/patches/brass-quintet.ron) and hold middle C. The two trumpets use different seeds. One takes G4, the other C4. The horn takes E3, the trombone G2 and the tuba C2. Solo the trumpets on the final mixer, then switch between them on the first mixer. Listen for the upper harmonics to come in after the start of the note. Push the modulation wheel up and let it fall again without lifting the key.

On the [saxophone quartet](../../patch-library/patches/saxophone-quartet.ron) the same key gives C5, E4, G3 and C2. The mixer follows this order. The four players start with no added jaw vibrato. Listen for the slow change of colour on the low C. Now add 12 cents of Jaw vibrato on the baritone. The regular movement at 5.2 Hz starts after the attack.

```sh
out=$(mktemp -d)
for patch in brass-quintet saxophone-quartet
do
    cargo run --release -p kudelma-cli -- render "patch-library/patches/$patch.ron" \
        --note 60 --note-length 5 --seconds 6 --sample-rate 48000 --block 128 -o "$out/$patch.wav"
done
```

The renderer holds a key for nine tenths of its slot. A five-second slot gives the same 4.5-second note as the Library tracks in the acoustic tour.

For each of the nine parts, set all the other players' mixer levels to zero. Leave the pan, the level of the part under test and the sum of the trumpets alone. The solo renders added back to each chord within 0.000001 per sample. From 0.5 to 4 seconds the five brass parts lay within 2.1 dB of one another in root mean square level. The four saxophones lay within 0.3 dB. This checks the balance of these voicings on one key. The instruments vary with register.

## What moved on held notes

Use the [same recordings and method](2026-12-29-moving-wind-harmonics.md#read-the-shape-of-the-spectrum-through-time) as in the lab. These are individual notes from Iowa, VCSL for the tenor and the Music Technology Group at Universitat Pompeu Fabra for the baritone. Match the loudness once for listening. The measurements below use the original levels.

Leave out the first 300 ms and last 200 ms. Follow the pitch every 10 ms. For each harmonic, subtract the total level in dB. Keep a harmonic if its median share in the recording exceeds −29 dB. Use the same harmonics for the module. Subtract a triangular moving average extending 250 ms on either side. The three readings below use the root mean square of the remaining movement in dB.

- **Level** measures the whole note.
- **Harmonics** measures the changes in the share of the sound each harmonic carries.
- **Independent** also removes the change in overall brightness. Fit a straight line against the logarithm of harmonic number at each instant and subtract it. A common swell or a simple tilt of the spectrum leaves little here.

Take the median over harmonics, then over notes. Each pair reads **recording / module**.

| Instrument | Notes | Level | Harmonics | Independent |
|---|---:|---:|---:|---:|
| Trumpet | 11 | 0.09 / 0.09 | 0.12 / 0.14 | 0.07 / 0.08 |
| Tuba | 11 | 0.47 / 0.42 | 0.38 / 0.28 | 0.28 / 0.22 |
| Soprano saxophone | 8 | 0.14 / 0.12 | 0.38 / 0.29 | 0.37 / 0.24 |
| Alto saxophone | 9 | 0.22 / 0.18 | 0.55 / 0.40 | 0.31 / 0.54 |
| Tenor saxophone | 8 | 0.09 / 0.14 | 0.23 / 0.25 | 0.22 / 0.22 |
| Baritone saxophone | 5 | 0.12 / 0.17 | 0.50 / 0.38 | 0.48 / 0.33 |

The trumpet comes close on all three readings. On the baritone the whole note moves a little more than the recordings while the individual harmonics move less. Adding a pulse to the volume would take it further away. The tuba also holds its colour more steadily on some low notes. On the low alto the attack is quicker and the tongue less audible than on the Iowa notes. The table covers only the hold. These small sets describe particular players, registers and takes.

## Check the signal path

Compare each patch voice with its lab voice at 48 kHz. Use the same attack, key strength and controls. Convert the pitch through the patch cable first and use the resulting frequency in the lab too. Match the random stream by using the upper 16 bits of the module's stream word as the lab voice number and the lower 16 bits plus one as the lab seed. Apply the same 10 ms velocity glide to the lab output. All 127 comparisons across the [eighteen instruments](../design/wind-instruments.md) then matched sample for sample. The recordings serve as listening references. Both sides of the sample check are Kudelma players.

Play every semitone of each default range at velocities 0.2 and 1, starting from reset each time. Hold each key for 28,160 samples. Read the level from sample 12,288 until release and the breath used at release. The harder note used more air and sounded louder at all 592 keys across the eighteen players. This includes 205 keys on the six new entries.

Hold a second note for a minute and take one control through its range 27 times. Start at its default, rise to the maximum, return through the default to the minimum and back. Use a sine times its absolute value so the movement slows down on each return to the default. Repeat for all 87 continuous controls and the trumpet mute. The largest sample magnitude was below 0.684. All eighteen players sounded again at their default settings.

Four sweeps stood out when checking for clicks. On the trombone they were Pressure, Slide travel and Lip slur. On the tenor sax it was Pressure. The second difference between samples peaked at over nine times its local root mean square level. Compare a 510-sample window at each peak with nearby cycles before and after it. In all four cases the correlation exceeded 0.99 on both sides. The sharp bend recurred in the wave. On the tenor it repeated every 245 samples, about 196 Hz.

Run the [acoustic tour](../dev/acoustic-review.md) to compare controls. A sweep of Third slide on its own first appeared to do nothing. With the third valve up, air bypasses that loop. The tour now holds the first and third valves down for both the stepped and the moving slide. The [playing tests](../../crates/kudelma-modules/src/acoustic/wind/tests/gestures.rs) also check the pitch correction with two and three valves down and the contact at both ends of a stroke.

## Release on the desktop and in the browser

The [reference notes](../../crates/kudelma-modules/tests/reference/acoustic_set.rs) change key at sample 12,000 and release at 18,000. On the soprano sax the desktop and WebAssembly versions began to diverge just after release. The peak difference reached 0.0000198. Rounding the exponential for an 80 ms time constant differently by one bit had changed the pressure at every following sample.

The wind players now use the [shared filter calculation](../../crates/kudelma-dsp/src/share.rs). In the same check the soprano sax difference fell below 0.00000012. Across all eighteen reference notes the largest audio difference was below 0.00000053. Breath and Turn matched exactly. In the 30 lab scenes the change affected six renders. The largest difference relative to a whole scene was about −95 dB on the soprano sax.

## Cost of a chord

```sh
cargo run --release -p kudelma-lab -- report trumpet tuba soprano-sax alto-sax tenor-sax baritone-sax
```

The baritone was close to the [lab limit](../design/physical-instruments.md#limits) and crossed it on some runs. Its bell centre and reed move on the same clock, so one interpolation can carry both. On most of a low note the cone's pressure pulse is closed. Its rounded edge and slope only need computing when it opens. The [pulse test](../../crates/kudelma-dsp/src/wind/cone/tests.rs) checks the joins and the mean over a cycle. All 127 module notes and 36 wheel renders kept the same samples through these changes.

On this machine at 48 kHz one of the six players used 0.208% to 0.272% of real time. For 64 copies the same run gave 15.47% for the trumpet, 12.66% for the tuba and 14.78%, 14.58%, 14.76% and 15.64% for the saxophones from soprano to baritone. The lab takes the shortest of twenty blocks. With builds and other renders running, the trumpet and trombone also crossed 16%. A patch has cables, controls and displays too. Leave room for those and for other work on the machine.

The largest pitch error in the soft and loud rows was 4.02 cents or less. From middle C up the slowest attack took 70 ms. The 20 seconds of random controls per instrument gave finite samples and none reached the lab limit.
