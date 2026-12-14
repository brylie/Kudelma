# Sound Source Built-ins Specification

How the built-in sound sources made from existing modules work: the String model.

- **Kind:** living specification.
- **Status:** Implemented, M3. Agreed with the navigator on Brylie's handover of 2026-12-13, from the plan for [#1006](https://github.com/brylie/LoomDSP/issues/1006) (2026-12-14).
- **Decision behind it:** none of its own. A built-in is an ordinary sub-patch shipped with the app ([built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14)). The Comb Filter's feedback jack follows [ADR-0076](../adr/0076-level-names-saved-values-and-parameter-jacks.md).
- **Use case and requirements:** FR-LIB-15. Catalogue entry [MT-SRC-10](../product/module-catalogue/sound-sources.md).
- **Background:** [Plucked strings](../learn/plucked-strings.md). The [Comb Filter](filters.md#comb-filter-mt-filter-05) and the [Low-Pass Gate](filters.md#low-pass-gate-mt-filter-06), which it is made of.
- **Prior art:** plucked-string synthesis from a delay loop is a textbook method, named after its authors. We use the published theory and our own names.
- **Issues:** [#1006](https://github.com/brylie/LoomDSP/issues/1006).
- **Code:** `crates/loom-app/library/String model.ron`, with its twin in `examples/patches/string-model.ron`; behaviour tests in `crates/loom-modules/tests/string_model.rs`. The Comb Filter's `feedback` jack is in `crates/loom-modules/src/filter/comb.rs`.

## Goal

A player plucks a string with each note, without patching the loop by hand. They make it ring longer or shorter, darker or brighter, plucked near the middle or near the end, and hold it sounding. Opening it shows how a string is made.

## String model (MT-SRC-10)

A built-in abstraction: a sub-patch shipped with the app, listed in the module browser and inserted as a copy.

- **Ports:** inputs `pitch` (the note, 0.1 per octave, 0 is middle C) and `gate` (each rising edge plucks; while high, Sustain excites the string); output `out` (mono).
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Exciter | `loom.osc.noise` | white | out to Pluck `in` and Held `in` |
| Pluck | `loom.filter.low-pass-gate` | decay 50 ms | Patch input `gate` into `trigger`; out to Excitation `in1` |
| Held | `loom.level.amplifier` | gain 1 | Patch input `gate` into `level`; out to Sustain amount `in` |
| Sustain | `loom.math.constant` | 0 | out to Sustain amount `level` |
| Sustain amount | `loom.level.amplifier` | gain 1 | out to Sustain level |
| Sustain level | `loom.level.factor-offset` | factor 0.15 | out to Excitation `in2` |
| Excitation | `loom.mix.mixer` | | out to Pick `in` |
| Pick point | `loom.pitch.math` | ratio 6 / 1 | Patch input `pitch` into `pitch`; `pitch` to Pick `frequency` |
| Pick | `loom.filter.comb` | Notches, 261.63 Hz, depth 1 | out to String `in` |
| String | `loom.filter.comb` | Peaks, 261.63 Hz, feedback 0, damping 0.3 | Patch input `pitch` into `frequency`; Ring into `feedback`; out to Makeup |
| Ring | `loom.math.constant` | 0.97 | out to String `feedback` and Loss `b` |
| One | `loom.math.constant` | 1 | out to Loss `a` and Makeup gain `a` |
| Loss | `loom.math.subtract` | | out to Makeup gain `b` |
| Makeup gain | `loom.math.divide` | | out to Makeup `level` |
| Makeup | `loom.level.amplifier` | | out to Level |
| Level | `loom.level.amplifier` | gain 1 | out to Patch output `out` |

- **Surface, in order:** `Ring` (Ring's value, 0.8 to 0.99, with its own hover text), `Damping` (String's damping, 0 to 1), `Pluck` (Pluck's decay, 10 to 300 ms), `Sustain` (Sustain's value, 0 to 1, with its own hover text), `Pick` (Pick point's ratio top, 4 to 16), `Level` (Level's gain, 0 to 2). The names are labels in sentence case, as the panel shows them. Ring and Sustain are Constants, so each reads as a share of its range, 0 to 100%.
- **Panel** (designed, 17 by 9 units): knobs Ring, Damping, and Pick in the first row; Pluck, Sustain, and Level in the second.

Rules:

1. **The string is a loop one period long** with a low-pass inside it (Karplus and Strong): the String Comb Filter in Peaks, tuned by the patch input `pitch`, with Damping as the loop's low-pass. Both combs are set to 261.63 Hz, middle C, so a pitch of 0 tunes them to middle C and every note to its own pitch. The comb keeps the loop in tune as Damping darkens it ([filters](filters.md#comb-filter-rules), rule 18).
2. **Ring is the loop's gain,** a share from 0.8 to 0.99, through the String comb's `feedback` jack. At one Ring a higher note dies sooner, since its sound goes round the loop more times each second, as on a real string. *Why a share and not a time:* a time would need a gain that changes with the note (`10^(-3 / (f × T60))`), and the knob would no longer say what the loop does. Ring's hover text, its own ([sub-patches](sub-patches.md#patch-file), `hover`), says so.
3. **A pluck is as loud at any Ring.** The comb scales its input by `1 - Ring` so its peaks stay at the input's level ([filters](filters.md#comb-filter-rules), rule 16). Makeup multiplies by `1 / (1 - Ring)`, from the same Ring value, so the burst's level reaches the output unchanged.
4. **A pluck is a burst of noise.** Each rising edge on `gate` strikes the Pluck Low-Pass Gate, which opens at once and closes over Pluck. The gate darkens as it closes, so a short Pluck gives a soft, dark pluck and a long one a bright, noisy one: the brightness of a harder pluck (Jaffe and Smith, the dynamics filter).
5. **Pick is where the string is plucked.** A string plucked at `1/k` of its length lacks every harmonic at a multiple of `k`. Jaffe and Smith model this with a comb on the excitation, `1 - z^(-βN)`, where `β` is the pick point as a share of the length and `N` the loop's length in samples, which cuts every multiple of the `1/β`-th harmonic. The Pick comb approximates it: in Notches at `2k` times the note's frequency, it cuts the odd multiples of the `k`-th harmonic, where Jaffe and Smith's comb cuts all of them. The even multiples, such as the `2k`-th harmonic, stay. *Why an approximation:* the Comb Filter's Notches put their zeros at odd harmonics of half its frequency, and its delay follows the note's pitch through the `frequency` jack, so `k` is set by a pitch ratio and the patch needs no delay of its own. Pick is `2k`, from 4 (the middle, `k = 2`, a hollow tone) to 16 (near the end, `k = 8`, bright). Pick moves in whole steps, as the ratio is a whole number.
6. **Sustain keeps the string sounding.** While the gate is high, Held lets the noise through beside the pluck, scaled by Sustain (a share, so it reads 0 to 100%) and by 0.15, so a held note is about as loud as a pluck. It is a steady excitation and not a model of a bow, which would need the friction of a bow on the string.
7. **No note, no sound.** With the gate low, the Pluck gate is closed and Sustain is at 0, so the output is silent.

### Acceptance criteria

- [x] The string rings at the note's pitch: A4's period is `48000 / 440` frames within 0.2% (`the_string_rings_at_the_notes_pitch`).
- [x] At one Ring, A4 dies sooner than A2 (`higher_notes_die_sooner`).
- [x] A pluck peaks between 0.3 and 0.8 at Ring 80% to 99% and notes A2 to A5 (`a_pluck_is_as_loud_at_any_ring_and_note`).
- [x] Ring's own hover text shows on the tile and in the inspector (`an_exposed_hover_text_replaces_the_inner_description`, `an_exposed_rows_hover_text_is_its_own`).
- [x] Pick 6 cuts the third harmonic to a quarter of its level at Pick 16, and keeps the second (`pick_cuts_the_harmonics_of_the_pick_point`).
- [x] Full Sustain keeps a held note sounding; without it the pluck dies away (`sustain_keeps_a_held_note_sounding`).
- [x] With no note the output is silent (`with_no_note_it_is_silent`).
- [x] The Comb Filter's feedback jack adds a share (`the_feedback_jack_adds_a_share`).
- [x] The example patch matches its reference render, and the built-in file matches the example (`loom-app` built-in tests).

## Out of scope

- A bowed string with friction (Smith, *Physical Audio Signal Processing*, "Bowed strings"): no module models the bow's stick and slip.
- A tube in place of the string, which the catalogue marks proposed.
- Decay as a time (rule 2).
- Fine tuning by an all-pass in the loop: the Comb Filter's fractional delay already tunes the loop exactly.
- A stereo string.

## Sources

- K. Karplus and A. Strong, "Digital Synthesis of Plucked-String Timbres", *Computer Music Journal* 7(2), 1983: noise into a delay loop of one period with an averaging low-pass.
- D. A. Jaffe and J. O. Smith, "Extensions of the Karplus-Strong Plucked-String Algorithm", *Computer Music Journal* 7(2), 1983: the pick-position comb, the dynamics filter, and how decay changes with pitch.
- J. O. Smith, *Physical Audio Signal Processing*, W3K, 2010, "The Karplus-Strong Algorithm" and "Bowed strings" (the latter only to say what is out of scope).
