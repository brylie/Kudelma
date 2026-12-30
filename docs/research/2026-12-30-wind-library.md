# From the lab to twelve wind modules

30 December 2026. Can a player move a control while holding a note and still recognise the [wind instrument](../design/wind-instruments.md) from the lab?

## Play the modules

```sh
out=$(mktemp -d)
cargo run --release -p kudelma-cli -- review tour -o "$out"
```

Open `listen.html` there and start quietly. Each module plays its own patch, first soft, then loud, then the same key again, up a fifth and back. The last note lasts four seconds. The [examples](../modules/README.md) use the on-screen keyboard and a modulation wheel.

- On [Bass Clarinet](../modules/core.acoustic.bass-clarinet.md), hold E2. Follow the fifth harmonic near 412 Hz and the seventh near 577 Hz. See [the longer holds](2026-12-30-held-clarinets.md) for what changes with the key.
- On [Horn](../modules/core.acoustic.horn.md), move Hand on F3. On [Trombone](../modules/core.acoustic.trombone.md), compare moving the slide with changing Lip slur. One lengthens the tube. The other can jump from one resonance to the next.
- On [Ocarina](../modules/core.acoustic.ocarina.md), try E5 with Breath movement at zero and at full. Turn down Wind noise to follow the pressure alone.

In the tour, measure the middle of the last note from 2.74 to 6.42 s, every 20 ms. Use a Hann window of 12 periods or 48 ms, whichever is longer. Divide the power within 0.28 fundamentals either side of a harmonic by the power in the whole frame. A gain change alone leaves that share still.

| Sounding note | Level span | Lower harmonic | Lower share span | Higher harmonic | Higher share span |
|---|---:|---|---:|---|---:|
| Bass clarinet E2 | 2.99 dB | 5 | 1.13 dB | 7 | 1.01 dB |
| Clarinet D4 | 1.70 dB | 3 | 0.80 dB | 5 | 1.55 dB |
| Horn F3 | 1.26 dB | 2 | 0.26 dB | 4 | 0.17 dB |
| Trombone B flat 3 | 6.31 dB | 2 | 2.07 dB | 5 | 0.59 dB |

The span runs from the 5th to the 95th percentile, leaving out frames more than 24 dB below the loudest. These figures describe one note and one seed. Two moving harmonics can still move together. In particular, both shares here move little on the horn. For a test with a player changing pressure, see [breath and harmonics](2026-12-29-breath-and-harmonics.md).

## What the controls exposed

A local run played every semitone of each default instrument's [range](../design/wind-instruments.md#instruments) at key strengths of 0.2 and 1. At all 387 keys the harder note gave a higher root mean square level and used more air. Compare the level from 256 to 587 ms, with a fresh voice on each stroke. Before the first stroke, sweeping pitch could leave a small signal on Piccolo and Soprano Recorder. The jet now subtracts its resting flow with the same calculation it uses for the moving flow. All twelve start at exact silence.

Move each of the 52 smooth controls through its range for a minute at 0.45 Hz, on a held key at 48 kHz. Return to the usual setting for one second. All 52 runs kept taking breaths, reached at most 0.684 in absolute value and sounded again at the end. Three sharp bends on Trombone recurred on adjacent cycles of the note. On Ocarina sharp bends lined up with the updates of the breath, every 200 samples during a held E5.

To separate the two, hold E5 for two seconds at 63% pressure, full Breath movement and no Wind noise. Leave out the first 200 ms. Sum the squared second differences of the waveform from one sample before each update to two samples after. Divide by the same sum halfway between updates. The ratio fell from 44.65 to 1.014 when the flow began to approach its target over 1 ms. The [regression test](../../crates/kudelma-dsp/src/wind/tests.rs) keeps the update clock out of the sound.

The tour checks five settings per control. It flags steep steps from silence on Piccolo, Soprano Recorder, Pan Flute and Ocarina, and the change of register on the recorder as the thumb lifts. Bassoon Vent and the recorder's Tongue hiss change the start of a note. Test those with a fresh attack.

## Checks

Compare the lab with the [last tuning pass](https://github.com/brylie/Kudelma/commit/57f868588fa46eb188335f39b28ecde8ba080d11) on the same machine. Moving the voices alone preserved all 30 scene renders byte for byte. After the changes above, six differed. Those were Piccolo, Soprano Recorder, Ocarina, [wind phrasing](../../crates/kudelma-lab/scenes/wind-phrasing.scene) and the two orchestra scenes. All six contain one of the three changed players.

- At 48 kHz the largest error on 122 lab pitches at two strengths was 3.89 cents. From middle C up the longest measured attack took 70 ms. At 44.1 and 96 kHz the largest error was 3.92 cents and the largest octave band difference was 0.97 dB. Twenty seconds of random controls per wind player gave no non-finite or limited sample.
- The [limits](../design/physical-instruments.md#limits) use the lab's release build. The heaviest of the twelve took 0.245% of real time for one player and 14.97% for 64. One player took at most 16,960 bytes. Measure without a build running. With the compiler busy, 64 trombones reached 16.71%.
- A separate run timed the patch modules in 20 blocks of 4,800 samples, at 100 Hz plus 9 Hz per voice. The largest median for 64 was 15.28% on Trombone. These timings omit graph scheduling, the output and the window.
- Check every help patch, then replace Keyboard with MIDI Note for a scripted key. In each patch the same stroke rendered byte for byte at block sizes 1, 17, 128 and 512 at 48 kHz. Each played at 44.1 and 96 kHz too. With Dam on, the [Duduk](../modules/core.acoustic.duduk.md) example held A3 at 220 Hz.
