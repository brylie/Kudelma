# Effect Built-ins Specification

How the built-in effects made from existing modules work: the Envelope filter.

- **Kind:** living specification.
- **Status:** Implemented, M3. Agreed with the navigator on Brylie's handover of 2026-12-13, from the designs of plan round 1 for [#999](https://github.com/brylie/LoomDSP/issues/999) (2026-12-08).
- **Decision behind it:** none of its own. A built-in is an ordinary sub-patch shipped with the app ([built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14)).
- **Use case and requirements:** catalogue entry [MT-FX-15](../product/module-catalogue/time-effects.md).
- **Background:** [Dynamics detection](../learn/dynamics-detection.md) for the level the filter follows.
- **Prior art:** envelope-controlled filters and wah pedals are common in guitar effects and synthesizers. We use the idea and our own names, not any product's design.
- **Issues:** [#999](https://github.com/brylie/LoomDSP/issues/999).
- **Code:** `crates/loom-app/library/Envelope filter.ron` and its twin `examples/patches/envelope-filter.ron`; behaviour tests in `crates/loom-modules/tests/envelope_filter.rs`.

## Goal

A player can make a filter follow how hard they play, or a pedal, without patching a follower, two scales, an add, and a filter by hand. Opening the built-in shows how it is made.

## Envelope filter (MT-FX-15)

A built-in abstraction: a sub-patch shipped with the app, listed in the module browser and inserted as a copy ([built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14)).

- **Ports:** inputs `in` (the sound) and `pedal` (0 to 1, normal 0); output `out`.
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Level | `loom.mod.envelope-follower` | attack 5 ms, release 80 ms | Patch input `in` into `in`; out to Sensitivity |
| Sensitivity | `loom.level.factor-offset` | factor 0.25 | out to Sweep `a` |
| Pedal span | `loom.level.factor-offset` | factor 0.4 | Patch input `pedal` into `in`; out to Sweep `b` |
| Sweep | `loom.math.add` | | out to Wah `cutoff` |
| Wah | `loom.filter.multimode` | cutoff 300 Hz, resonance 0.5 | Patch input `in` into `in`; `band_pass` to Trim |
| Trim | `loom.level.amplifier` | gain 0.2 | out to Patch output `out` |

- **Surface, in order:** `amount` (Sensitivity's factor, 0 to 0.5), `cutoff` (100 to 2000 Hz), `res` (0 to 1), `attack` (1 to 100 ms), `release` (10 ms to 1 s). The names are short so no caption is cut on the tile.

Rules:

1. The cutoff jack reads pitch, 0.1 per octave. So the filter sits `10 × (amount × level + 0.4 × pedal)` octaves above `cutoff`. At the most amount, 0.5, a full-scale level of 1 opens it five octaves. A pedal at 1 opens it four.
2. The sound is the band-pass output. *Why:* a wah's voice is a resonant band-pass whose centre moves (Zölzer, DAFX, wah-wah filter). An auto-wah moves the same band by the input's level. The SVF has one output for each response and no choice parameter, so a response choice cannot be exposed. A low-pass auto-filter is a Filter slot or SVF patched by hand.
3. The band-pass peak rises with the resonance: about 2 times at 0.3, 5 times at 0.5, and 10 times at 0.7. Trim at 0.2 brings a tone at the band's centre back to its own level at the default resonance. *Why a fixed trim:* without it the defaults raise the band by 14 dB, and a player who drops the built-in into a chain hears a jump.
4. `pedal` unpatched reads its normal of 0 (ADR-0043), so only the playing moves the filter. For a wah, set `amount` to 0 and cable an expression pedal (a MIDI Controller) into `pedal`.

## Acceptance criteria

- [x] A tone two octaves above the cutoff passes more than twice as strongly when the input is loud as when it is soft (`a_louder_input_opens_the_filter`).
- [x] With `amount` 0, a pedal at 1 opens the filter four octaves: a 4.8 kHz tone passes at least four times as strongly as with the pedal at rest, near the band's peak (`the_pedal_opens_the_filter_four_octaves`).
- [x] At the defaults, a tone at the 300 Hz centre comes out at its own level within 0.5 dB (`a_tone_at_the_centre_keeps_its_level`).
- [x] The example patch holds the built-in's definition, and no tile overlaps and no caption is cut (`each_example_patch_holds_its_builtins_definition`, `builtins_have_no_overlap_and_no_cut_caption`).

## Out of scope

- A choice of filter response on the surface (rule 2).
- A designed panel: the surface is the derived one until the module designer draws one.

## Sources

- U. Zölzer (ed.), *DAFX: Digital Audio Effects*, 2nd ed., Wiley, 2011, chapter 2, "Filters and delays", the wah-wah filter: a band-pass with a moving centre frequency.
