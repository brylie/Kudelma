# Source Abstractions Specification

Five built-in sub-patches that build familiar sound sources from modules LoomDSP already has: an FM operator, a drum voice, a plucked string, a tone that rises for ever, and a pair of oscillators that modulate each other. For players who want the device at once, and want to open it and see how it works.

- **Kind:** living specification.
- **Status:** Proposed (draft for Brylie), 2026-12-12. No section is Agreed. The Cross-modulated pair also waits for hard sync ([oscillators](oscillators.md#hard-sync)).
- **Decision behind it:** [ADR-0017](../adr/0017-primitives-traits-and-abstractions.md) (open abstractions), [ADR-0081](../adr/0081-a-module-does-its-job-once.md) (rule 6: higher-order uses ship as abstractions).
- **Use case and requirements:** FR-LIB-24, FR-ENCAP-08. Catalogue entries MT-SRC-07, MT-SRC-09, MT-SRC-10, MT-SRC-11, MT-SRC-12 ([sound sources](../product/module-catalogue/sound-sources.md)).
- **Builds on:** [Sub-patches, built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14) (how a built-in ships, is listed, and is inserted), [Oscillators](oscillators.md), [Filters](filters.md) (the Comb Filter).
- **Background:** [abstraction](../learn/abstraction.md), [phase modulation and FM](../learn/phase-modulation.md), [feedback FM](../learn/feedback-fm.md), [endless glissando](../learn/endless-glissando.md), [hard sync](../learn/hard-sync.md).
- **Issues:** [#1002](https://github.com/brylie/LoomDSP/issues/1002), [#1006](https://github.com/brylie/LoomDSP/issues/1006).
- **Code:** not built yet. Each is a file in `crates/loom-app/library/`, an example patch in `examples/patches/`, and a test in `crates/loom-modules/tests/`, as Euclidean rings is.

## Goal

> I insert an FM operator, copy it three times, and patch them into one another for a bell. I insert a drum voice for a kick, then swap its source to noise for a snare. I play a plucked string from a keyboard. I open each one and change what is inside.

## Rules for all five

1. **Each ships as a built-in sub-patch,** as the Synth voice does: a patch file bundled with the app, listed first in the module browser with the mark `Built in`, inserted as a copy, with authors `LoomDSP contributors` and licence `CC0-1.0` ([sub-patches](sub-patches.md#built-in-abstractions-agreed-2026-11-14)). *Why:* an abstraction is an ordinary patch, so a player can open it and learn from it.
2. **No new DSP.** Each is built from modules that exist, so it sounds the same as the same patch built by hand. *Why:* the merge rule ([ADR-0017](../adr/0017-primitives-traits-and-abstractions.md)): a device that is a chain of primitives is an abstraction.
3. **Each has an example patch** that a test keeps equal to the built-in file, and a behaviour test from its theory.
4. **Names are our own,** chosen from what each does ([ADR-0018](../adr/0018-clean-room-module-development.md)).
5. **Exposed names are lowercase and short enough that no caption is cut on the tile,** as the Synth voice's are.

## FM operator (MT-SRC-07)

A sine at a whole-number ratio of the note, with its own envelope and level, to patch into another operator's `phase_mod`.

- **Ports:** inputs `pitch`, `gate`, `velocity`, `phase_mod`; output `out`.
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Phase | `loom.phase.generator` | | Patch input `pitch` into `pitch`; out to Ratio |
| Ratio | `loom.phase.ratio` | multiply 1, divide 1 | out to Sine `phase` |
| Feedback delay | `loom.route.one-sample-delay` | | Sine out in; out to Feedback |
| Feedback | `loom.level.amplifier` | gain 0 | out to Mod sum `b` |
| Mod sum | `loom.math.add` | | Patch input `phase_mod` into `a`; out to Sine `phase_mod` |
| Sine | `loom.osc.sine` | | out to Amp |
| Envelope | `loom.mod.envelope` | attack 0.005 s, decay 0.3 s, sustain 0.6, release 0.3 s | gate in; out to Velocity `in` |
| Velocity | `loom.level.amplifier` | gain 1 | Patch input `velocity` into `level` (normal 1); out to Amp `level` |
| Amp | `loom.level.amplifier` | gain 1 | out to Patch output `out` |

- **Surface:** `multiply`, `divide`, `attack`, `decay`, `sustain`, `release`, `level` (the Amp's gain, 0 to 1), `feedback` (0 to 0.5).
- **Why a phase and a ratio, not a tuned pitch:** two operators driven by one note through Phase Ratio stay in an exact whole-number ratio for as long as they play ([oscillators](oscillators.md#phase-modulation), rule 11). A ratio set in semitones would drift.
- **Depth.** `level` 1 gives a peak of 1 at `out`, which into another operator's `phase_mod` is a modulation index of 2π ([oscillators](oscillators.md#phase-modulation), rule 13). The help gives that rule's table, so a player knows 0.1 is mellow and 1 is harsh.
- **Feedback** runs the operator's own output, one sample late, back into its read position (J. Chowning, "The Synthesis of Complex Audio Spectra by Means of Frequency Modulation", *J. Audio Eng. Soc.* 21(7), 1973; [feedback FM](../learn/feedback-fm.md)). It stops at 0.5, where the tone is already close to a saw. *Why a limit:* above it the loop turns to noise.

## Drum voice (MT-SRC-09)

One template for a kick, a snare, a hat, or other percussion: a source, a shaper, a filter, and an envelope, each a slot.

- **Ports:** inputs `trigger` (a hit), `pitch`, `velocity`; output `out`.
- **Inside:**

| Module | Kind | Part and values | Wiring |
|---|---|---|---|
| Pitch envelope | `loom.mod.envelope` | mode AD, attack 0.0005 s, decay 0.05 s | Patch input `trigger` into `gate`; out to Sweep |
| Sweep | `loom.level.factor-offset` | factor 0.2 (2 octaves at the hit) | out to Pitch sum `b` |
| Pitch sum | `loom.math.add` | | Patch input `pitch` into `a`; out to Source `pitch` |
| Source | Sound source slot | Sine, octave -2 | out to Shaper `in` |
| Shaper | Shaper slot | Drive, drive 0.3 | out to Filter `in` |
| Filter | Filter slot | SVF, low-pass, cutoff 4 kHz | out to Amp `in` |
| Envelope | Envelope slot | Envelope, mode AD, attack 0.0005 s, decay 0.4 s | Patch input `trigger` into `gate`; out to Velocity `in` |
| Velocity | `loom.level.amplifier` | gain 1 | Patch input `velocity` into `level` (normal 1); out to Amp `level` |
| Amp | `loom.level.amplifier` | gain 1 | out to Patch output `out` |

- **Defaults make a kick:** a sine two octaves below the note, swept down two octaves over 50 ms, lightly driven.
- **The help and the example patch show two swaps:** a snare (Noise in the Source slot, the filter at band-pass 1.5 kHz, decay 0.15 s) and a hat (Noise, the filter at high-pass 7 kHz, decay 0.05 s). *Why swaps and not three built-ins:* one template is the catalogue's design, and a swap keeps the cables and the values the roles share.
- **Surface:** `sweep` (the Sweep's factor, 0 to 0.4), `sweep time` (the pitch envelope's decay), `drive` (the Shaper slot's role parameter), `cutoff` (the Filter slot's), `decay` (the Envelope slot's), `level`.
- **Why `trigger`, not `gate`:** a drum is hit, not held; both envelopes are in AD mode, so a gate's length changes nothing.

## String model (MT-SRC-10)

A plucked string: a short burst of noise rings in a tuned loop that loses its high harmonics first.

**Theory.** A delay line one period long, fed back through a gentle low-pass, rings at its period and its harmonics, and the low-pass makes the high ones die first, as on a plucked string (K. Karplus and A. Strong, "Digital Synthesis of Plucked-String and Drum Timbres", *Computer Music Journal* 7(2), 1983). The loop's pitch is set by the line plus the low-pass's phase delay, and a pluck at a share `β` of the string's length removes the harmonics that have a node there, which a feedforward comb with a delay of `β` periods does (D. A. Jaffe and J. O. Smith, "Extensions of the Karplus-Strong Plucked-String Algorithm", *Computer Music Journal* 7(2), 1983; J. O. Smith III, *Physical Audio Signal Processing*, 2010, "Extended Karplus-Strong Algorithm"). The Comb Filter in Peaks is that loop, already tuned for its damping filter's phase delay ([filters](filters.md)).

- **Ports:** inputs `pitch`, `gate`, `velocity`; output `out`.
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Noise | `loom.osc.noise` | white | out to Burst `in` |
| Pluck envelope | `loom.mod.envelope` | mode AD, attack 0.0005 s, decay 0.005 s | Patch input `gate` into `gate`; out to Velocity `in` |
| Velocity | `loom.level.amplifier` | gain 1 | Patch input `velocity` into `level` (normal 1); out to Burst `level` |
| Burst | `loom.level.amplifier` | gain 1 | out to Pick `in` |
| Position | `loom.pitch.constant` | `12 log2(1/β)` semitones, 27.9 for β = 0.2 | out to Pick sum `b` |
| Pick sum | `loom.math.add` | | Patch input `pitch` into `a`; out to Pick `frequency` |
| Pick | `loom.filter.comb` | Notches, frequency 261.6 Hz, depth 1 | out to String `in` |
| String | `loom.filter.comb` | Peaks, frequency 261.6 Hz, feedback 0.99, damping 0.3 | Patch input `pitch` into `frequency`; out to Patch output `out` |

- **Surface:** `decay` (the String's feedback, 0.9 to 0.99), `damping` (the String's damping), `position` (the Position constant, shown as the share β from 0.1 to 0.5; the constant's 48 semitones reach β = 0.0625), `level`.
- **Tuning:** the Comb Filter's knob at 261.6 Hz is middle C, so a note's pitch into its jack tunes the string to the note. A test checks the fundamental of held notes at 110, 440, and 1760 Hz within 1 cent.
- **Plucked only.** A bowed string needs a friction law at the bow, a different model. The catalogue's "or bowed" and "a tube" become Proposed. **Open for Brylie.**
- **How long it rings:** the Comb's feedback stops at 0.99, so a note falls 60 dB in about 690 periods: 1.6 s at 440 Hz, 6 s at 110 Hz. *Why not longer:* that limit is the Comb Filter's, and it keeps the loop safe.

## Endless glissando (MT-SRC-11)

A tone that seems to rise, or fall, for ever.

**Theory.** Eight sines an octave apart move up together. A fixed bell over log frequency sets each one's level, so a sine fades in at the bottom, is loudest in the middle, and fades out at the top, where it jumps back to the bottom while it is silent. The ear follows the motion and never hears the jump (R. N. Shepard, "Circularity in Judgments of Relative Pitch", *J. Acoust. Soc. Am.* 36(12), 1964, for octave-spaced tones under a fixed envelope; J.-C. Risset, "Pitch control and pitch paradoxes demonstrated with computer-synthesized sounds", *J. Acoust. Soc. Am.* 46, 1969, for the gliding form).

- **Ports:** output `out`. No input: it moves on its own.
- **Mode:** Stack, 8 copies. Inside one copy:

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Glide | `loom.mod.lfo` | rate 0.05 Hz | its `phase` output to Place `phase` |
| Place | `loom.phase.shift` | spread so copy `i` reads `p_i = wrap(p + i/8)` | out to Pitch, Bell `phase` |
| Pitch | `loom.level.factor-offset` | factor 0.8 (8 octaves over one cycle), offset `centre - 0.4` | out to Sine `pitch` |
| Sine | `loom.osc.sine` | | out to Amp `in` |
| Quarter | `loom.math.constant` | -0.25 | out to Bell `phase_mod` |
| Bell | `loom.osc.sine` | reads `p_i` moved back a quarter cycle: `-cos 2π p_i` | out to Bell level |
| Bell level | `loom.level.factor-offset` | factor -0.5, offset 0.5: `(1 - cos 2π p_i) / 2` | out to Amp `level` |
| Amp | `loom.level.amplifier` | gain 1 | out to Patch output `out` |

- **Every copy reads the same glide.** Copies start together and the LFO has no randomness, so each copy's phase `p` is the same, bit for bit.
- **Spread and copies go together.** Stack mode spreads a parameter evenly from -1 to 1 over the copies ([sub-patches](sub-patches.md#modes)), so offsets of `i/8` need a spread of 7/16 on Phase Shift's Offset, whose range is -1 to 1: the offsets then run from -7/16 to 7/16 in steps of 1/8. It holds for 8 copies only, and the help says to change both together. **Open for Brylie:** accept this (recommended), or wait for a stack index input.
- **Surface:** `rate` (the Glide's rate, 0.01 to 1 Hz), `centre` (the bell's centre pitch), `level`. To fall instead of rise, put a Phase Reverse between Glide and Place; the help shows where. **Open for Brylie:** leave it to the help (recommended), or ship a `fall` switch through a Selector.
- **A test:** over one full glide cycle, the output's level stays within 1 dB, and its spectrum has peaks an octave apart.

## Cross-modulated pair (MT-SRC-12)

Two oscillators, the second synced to the first, modulated by it, and multiplied with it.

- **Waits for hard sync** on the oscillators ([oscillators](oscillators.md#hard-sync)).
- **Ports:** inputs `pitch`, `phase_mod`; outputs `a`, `b`, `ring`, `out`. *Why four outputs:* they read one state, so they are not copies of a job ([ADR-0081](../adr/0081-a-module-does-its-job-once.md)); a player mixes them as the patch needs.
- **Inside:** Phase A at `pitch` into Osc A (a Sound source slot, Sine) and into Osc B's `sync`. Osc B (a Sound source slot, Saw) runs its own phase at `pitch` plus `ratio`, takes `sync` from Phase A, and takes Osc A's output through an Amplifier (`fm`) into its `phase_mod`. `ring` is `loom.math.multiply` of A and B. `out` is a Crossfade of B and `ring` by `mix`.
- **Surface:** `ratio` (B's pitch above A, 0 to 4 octaves), `fm` (0 to 1), `mix`, `level`.
- **One way, or both.** "Modulate each other" could mean B back into A as well, a loop through a one-sample delay. **Open for Brylie:** one way, with an optional `cross` amount for B into A (recommended), or one way only.
- **Ring uses Multiply,** which is a ring modulator for audio. When the Ring Modulator (`loom.fx.ring`) is on main it can take its place.

## Acceptance criteria

- [ ] Each built-in loads, is listed first in the browser, and inserts as a copy; its example patch equals its library file.
- [ ] FM operator: at ratio 1, a sine operator into a sine operator gives sidebands whose levels match `J_k(β)` within 0.5 dB before folding (Chowning).
- [ ] Drum voice: a hit's peak falls 60 dB within its decay plus 10%, and the kick's pitch falls two octaves in the first 50 ms.
- [ ] String model: held notes at 110, 440, and 1760 Hz are in tune within 1 cent.
- [ ] Endless glissando: the level stays within 1 dB over one glide cycle; the spectrum's peaks are an octave apart.
- [ ] Cross-modulated pair: B's period follows A's when synced.
- [ ] Each: a module sheet of its tile, looked at.

## Out of scope

- A bowed string and a tube model.
- A stack index input for the Endless glissando.
- More drum built-ins beyond the one template.
