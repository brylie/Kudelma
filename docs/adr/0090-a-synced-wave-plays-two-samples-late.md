# ADR-0090: A synced wave is made faster, filtered, and plays two samples late

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related requirements:** FR-LIB-01
- **Related decisions:** [ADR-0035](0035-pure-dsp-algorithms-in-loom-dsp.md) (algorithms apart from modules), [ADR-0065](0065-wavetables-are-band-limited-by-levels-built-at-load.md) (levels with fewer and fewer harmonics)
- **Specification:** [Oscillators](../design/oscillators.md), [DSP algorithms](../design/dsp-algorithms.md#hard-sync)
- **Refines:** [ADR-0074](0074-quality-standard-is-todays-sound.md): its point 3 says no quality level adds latency. This is not a level: it is a fixed, stated delay of two samples in two places, at every setting.

## Context

Hard sync cuts a wave short wherever its master wraps, and the Chaotic source's maps hold a value and then step. Both are jumps that no table can hold ready, because they fall somewhere else in each cycle. A jump left alone folds back into false tones.

Until now each jump had a correction over the two samples around it. It cost little and played one sample late under sync. But it reaches only those two samples, so false tones stay: 27 dB below a Saw synced to a 1,760 Hz master.

The other way is to make the plain wave many times per sample and filter all of it down to the sample rate. Such a filter looks as far ahead as behind, so it has to wait. The question is how long.

## Options considered

Figures are for a filter over 4 cells per sample, each the mean of 16 points where a jump falls.

1. **One sample late.** No more delay than before. With 8 taps the filter is loose. With the best settings found for it, the response is 2.1 dB down at 12 kHz and 3.8 dB at 16 kHz, and false tones are mostly 3 to 5 dB quieter than before.
2. **Two samples late.** 16 taps. The response is 0.5 dB down at 10 kHz and 2.8 dB at 16 kHz, with 1.0 dB at 12 kHz. False tones are 10 to 12 dB quieter than before up to a 1,760 Hz master.
3. **Three samples late.** 24 taps. The top is brighter: 0.5 dB down at 14 kHz and 1.6 dB at 16 kHz. Under 15 kHz the false tones are the same as option 2's. Under 20 kHz they are 7 dB quieter for a Saw under a 1,760 Hz master (-44 dB), and within 2 dB at 220 and 4,000 Hz. The dip against an unsynced copy moves down to 8 kHz.

For a synced Saw at 2.7 times its master, at 48 kHz, the false tones under 20 kHz and under 15 kHz:

| Master | Two-sample correction, one late | Option 1 | Option 2 |
|---|---|---|---|
| 220 Hz | -40 / -47 dB | -44 / -52 | -52 / -56 |
| 1,760 Hz | -27 / -34 | -30 / -39 | -37 / -46 |
| 4,000 Hz | -23 / -44 | -27 / -39 | -40 / -41 |

## Decision

Option 2, two samples late. Brylie chose it on 2026-12-16. A synced oscillator and the Logistic and Hénon maps of the Chaotic source run through one shared filter, two samples late. The delay is one constant, and the number of taps follows from it. The window was chosen for two samples, so another delay needs its window chosen again.

Free Saw and Pulse waves have no delay. They read a small table of their own in band-limited levels, a quarter of an octave apart. ADR-0065's levels for wavetables are half an octave apart, which is right for hundreds of frames and loses some of the top of the band for one saw.

## Consequences

- A synced wave is 42 µs late at 48 kHz, where it was 21 µs. The maps of the Chaotic source are 42 µs late, where they were on time. Nobody hears this as a delay.
- **A synced wave mixed with an unsynced copy of itself cancels near 12 kHz.** With one sample of delay the dip was at 24 kHz, out of hearing. Sync both or neither to avoid it.
- Sync costs more: about 1.3 to 1.5 times as much for Saw, Pulse, and Triangle at low notes, about 2.5 times for Sine, up to about 6 times for a Saw synced to a 4 kHz master, and about 4 times for the Additive oscillator.
- One case is worse. With a master near 4 kHz, the false tones of Saw and Pulse under 15 kHz are 3 to 5 dB louder than before. Over the whole band they are quieter.
- A graph has no latency compensation ([#538](https://github.com/brylie/LoomDSP/issues/538)). If it gets one, these two delays are known constants that it can use.
