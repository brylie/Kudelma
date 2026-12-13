# Sound sources

Part of the [module catalogue](../module-catalogue.md), which says how to read an entry and how to change one.

| ID | Type | What it does | Traits | Phase | Req. | Status |
|---|---|---|---|---|---|---|
| MT-SRC-01 | Oscillator | A band-limited periodic wave with pitch, phase, and phase modulation inputs (phase modulation in place of linear FM, [ADR-0071](../../adr/0071-phase-modulation-in-cycles-after-the-phase-is-chosen.md)), and hard sync. A sub octave is a patch of Phase, Phase Scale, and a second shape, not a port ([oscillators](../../design/oscillators.md#the-sub-octave)). The shape comes from the shape source trait. Can be read by an external phase, so it also works as a lookup table. | Shape source, Timebase, Retrigger, Quality | M1 to M3 | FR-LIB-02 | Built in part (`loom.osc.sine`, `loom.osc.saw`, `loom.osc.pulse`, `loom.osc.triangle`: pitch, phase, and phase modulation (`phase_mod`) inputs, tune and octave, and a hard sync input (`sync`, band-limited on both sides of each restart), [oscillators](../../design/oscillators.md); the wavetable and drawn-curve shapes to come; `loom.osc.wavetable` Agreed in [wavetables](../../design/wavetables.md), not built yet) |
| MT-SRC-02 | Noise | White, pink, and other noise colours. Proposed: random impulses at a set density, alone or in clusters, or from a crowd of units that each fire once, so the impulses thin out. | Seed | M1 | FR-LIB-02 | Built (`loom.osc.noise`: white, pink, and brown); impulses are proposed, not built |
| MT-SRC-03 | Additive oscillator | Builds a tone from many sine partials, with level control per partial and per group. | Quality | M3 | New | Planned |
| MT-SRC-04 | Chaotic source | Signals from chaotic systems, such as iterated maps, attractors, and stochastic waveforms, at audio rate as sound sources. The slow modulators MT-MOD-06 (Attractor) and MT-MOD-11 (Iterated map) may share their algorithms. | Seed | M3 | New | Planned |
| MT-SRC-05 | Swept sine | Sweeps a sine between two frequencies, for tests, risers, and effects. | Timebase | M3 | New | Planned |
| MT-SRC-06 | Modal resonator | A bank of tuned resonant modes that rings like a bar, plate, or membrane when excited. | Character | M3 | FR-LIB-15 | Planned |
| MT-SRC-07 | FM operator (abstraction) | An oscillator with a phase modulation input, its own envelope, and its own level, for building FM voices. | | M3 | New | Planned (the oscillators' `phase_mod` input is built, [oscillators](../../design/oscillators.md#phase-modulation)) |
| MT-SRC-08 | Synth voice (abstraction) | A subtractive voice with slots for oscillators, a filter, an amplitude envelope, and a modulation envelope. Stackable for unison. | | M2 | FR-ENCAP-08 | Built (`crates/loom-app/library/Synth voice.ron`, a built-in; [sub-patches](../../design/sub-patches.md#the-synth-voice-mt-src-08)) |
| MT-SRC-09 | Drum voice (abstraction) | One template for kick, snare, hat, and percussion: slots for an exciter (oscillator, noise, or sample), a shaper, a filter, and an envelope. | | M3 | New | Planned |
| MT-SRC-10 | String model (abstraction) | A plucked or bowed string from a tuned delay line, a filter, and feedback. Proposed: a tube in place of the string. | | M3 | New | Planned |
| MT-SRC-11 | Endless glissando (abstraction) | A tone that seems to rise or fall forever, from octave-spaced partials with level shaped by position. | | M3 | New | Planned |
| MT-SRC-12 | Cross-modulated pair (abstraction) | Two oscillators that sync, frequency-modulate, and ring-modulate each other. | | M3 | New | Planned |
