# Sound Source Built-ins Specification

How the built-in sound sources made from existing modules work: the String model, the Cross-modulated pair, and the Endless glissando.

- **Kind:** living specification.
- **Status:** Implemented, M3. Agreed with the navigator on Brylie's handover of 2026-12-13, from the plan for [#1006](https://github.com/brylie/LoomDSP/issues/1006) (2026-12-14).
- **Decision behind it:** none of its own. A built-in is an ordinary sub-patch shipped with the app ([built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14)). The Comb Filter's feedback jack follows [ADR-0076](../adr/0076-level-names-saved-values-and-parameter-jacks.md).
- **Use case and requirements:** FR-LIB-15. Catalogue entries [MT-SRC-10 to MT-SRC-12](../product/module-catalogue/sound-sources.md).
- **Background:** [Plucked strings](../learn/plucked-strings.md). The [Comb Filter](filters.md#comb-filter-mt-filter-05) and the [Low-Pass Gate](filters.md#low-pass-gate-mt-filter-06), which the String model is made of. [Phase modulation and FM](../learn/phase-modulation.md) for the pair. [Endless pitch](../learn/endless-pitch.md) for the glissando.
- **Prior art:** plucked-string synthesis from a delay loop is a textbook method, named after its authors. We use the published theory and our own names.
- **Issues:** [#1006](https://github.com/brylie/LoomDSP/issues/1006).
- **Code:** `crates/loom-app/library/String model.ron`, with its twin in `examples/patches/string-model.ron`; behaviour tests in `crates/loom-modules/tests/string_model.rs`. `Cross-modulated pair.ron`, with its twin `examples/patches/cross-modulated-pair.ron`; behaviour tests in `crates/loom-modules/tests/cross_modulated_pair.rs`. `Endless glissando.ron`, with its twin `examples/patches/endless-glissando.ron`; behaviour tests in `crates/loom-modules/tests/endless_glissando.rs`. The Comb Filter's `feedback` jack is in `crates/loom-modules/src/filter/comb.rs`.

## Goal

A player plucks a string with each note, without patching the loop by hand. They make it ring longer or shorter, darker or brighter, plucked near the middle or near the end, and hold it sounding. They make two oscillators change each other's tone with one tile, and make a tone that seems to rise or fall forever. Opening a built-in shows how it is made.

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

## Cross-modulated pair (MT-SRC-12)

A built-in abstraction: two sines, A and B, that change each other by frequency modulation each way, ring modulation, and hard sync.

- **Ports:** input `pitch` (the note, 0.1 per octave); output `out` (mono). It has no gate: it sounds while it runs, and an envelope after it shapes each note.
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Phase A | `loom.phase.generator` | | Patch input `pitch` into `pitch`; `phase` to A `phase` and Sync phase `a` |
| A | `loom.osc.sine` | | out to A to B `a` and Ring of A `a` |
| B | `loom.osc.sine` | tune 12 st | Patch input `pitch` into `pitch`; out to B to A `a` and Ring product `a` |
| One | `loom.math.constant` | 1 | out to Sync `in` |
| Sync | `loom.route.mute` | off, fades 0 | out to Sync on |
| Sync on | `loom.level.factor-offset` | factor -1, offset 1 | out to Sync phase `b` |
| Sync phase | `loom.math.multiply` | | out to B `sync` |
| FM A to B | `loom.math.constant` | 0 | out to A to B `b` |
| A to B | `loom.math.multiply` | | out to B `phase_mod` |
| FM B to A | `loom.math.constant` | 0 | out to B to A `b` |
| B to A | `loom.math.multiply` | | out to A `phase_mod` |
| Ring | `loom.math.constant` | 0 | out to Ring of A `b` and Ring less `b` |
| Ring of A | `loom.math.multiply` | | out to Ring less `a` |
| Ring less | `loom.math.subtract` | | out to Ring gain |
| Ring gain | `loom.level.factor-offset` | factor 1, offset 1 | out to Ring product `b` |
| Ring product | `loom.math.multiply` | | out to Patch output `out` |

- **Surface, in order:** `Ratio` (B's tune, -24 to 36 st), `FM A to B` (0 to 1), `FM B to A` (0 to 1), `Ring` (Ring's value, 0 to 1), `Sync` (the Mute's switch, Off or On). Each has its own hover text.
- **Panel** (designed, 17 by 9 units): Ratio, Ring, and the Sync switch in the first row; FM A to B and FM B to A in the second, centred. Every control but Ratio reads 0 to 100% or Off and On.

Rules:

1. **B is A plus Ratio.** Both read the patch input `pitch`; B's Tune adds Ratio in semitones, continuous. Shift's fine step gives a precise ratio, such as 19 for an octave and a fifth. *Why semitones and not whole-number ratios:* a semitone knob plays both the clean ratios (12, 19, 24) and the detuned ones between, and it reads like every oscillator's Tune.
2. **FM is phase modulation.** FM A to B scales A's output into B's `phase_mod` jack, in cycles: at 100% A moves where B's wave is read by one whole cycle each way, an index of 2π. FM B to A does the same from B to A. Sidebands appear at B ± k × A (Chowning). Phase modulation keeps each oscillator's pitch as it modulates ([Phase modulation and FM](../learn/phase-modulation.md)).
3. **Each can modulate the other.** With both FM amounts up, A and B form a loop. The compiler runs it one sample at a time, with a one-sample delay where it closes (ADR-0002). The sound grows noisy as both rise, which is the point of the pair; it stays finite, as both waves are sines from -1 to 1.
4. **Ring multiplies.** The output is B × (1 − Ring + Ring × A). Ring 0 is B alone, the middle amplitude modulation, and 1 ring modulation, B × A, where only the sum and difference frequencies of A and B sound (sin a × sin b = ½(cos(a − b) − cos(a + b))). *Why arithmetic and not the Ring Modulator:* its Mix reads in its own words, not as a share, and it has no jack for a Constant to drive. The sum is the same blend.
5. **Sync restarts B with A.** On, A's phase goes into B's `sync` jack, so B starts its cycle again each time A wraps. The pair then sounds at A's pitch, and Ratio changes its tone, not its pitch. Off, the product is 0, which never wraps, so B runs free. *Why a Mute:* its switch is the panel's widget for a setting that stays on or off, as Reverse and Loop are. A Mute on a constant 1 gives 1 while off and 0 while on, and Sync on turns that into 1 − x, so the switch reads On while B is synced. Its fades are 0, so the switch acts at once.
6. **Both are sines.** *Why no Wave select:* no module offers a band-limited wave choice that a sub-patch could expose. Each oscillator is its own module with its own wave. A sub-patch can expose a module's own choice, but no module picks between other modules by name. Sync on a sine already gives a bright, edged wave.

### Acceptance criteria

- [x] With everything off, the pair is B alone at the note plus Ratio (`plain_it_is_b_at_the_ratio`).
- [x] Full Ring leaves only the sum and difference of A and B (`ring_leaves_the_sum_and_difference`).
- [x] FM A to B adds sidebands at B ± A (`fm_a_to_b_adds_sidebands`).
- [x] FM both ways stays finite and changes the sound (`fm_b_to_a_feeds_back`).
- [x] Sync makes B repeat with each cycle of A (`sync_locks_b_to_a`).
- [x] The example patch matches its reference render, and the built-in file matches the example.

## Endless glissando (MT-SRC-11)

A built-in abstraction: a Shepard-Risset tone. Eight sines an octave apart glide together, and each fades in at the bottom of the span and out at the top, so the whole seems to rise, or fall, forever.

- **Ports:** inputs `phase` (the glide's phase, 0 to 1; normal: Glide's own phase) and `pitch` (adds to Lowest, 0.1 per octave, normal 0); output `out` (mono). It sounds while it runs.
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Glide | `loom.mod.lfo` | Free, rate 0.02 Hz | Patch input `phase` into `phase`; `phase` to Reversed and Direction `in1` |
| Reversed | `loom.phase.reverse` | | `phase` to Direction `in2` |
| One | `loom.math.constant` | 1 | out to Down `in` |
| Down | `loom.route.mute` | off, fades 0 | out to Direction select |
| Direction select | `loom.level.factor-offset` | factor -0.5, offset 0.5 | out to Direction `select` |
| Direction | `loom.route.selector` | Select, count 2, fade 0 | out to Partials `glide` |
| Lowest | `loom.pitch.constant` | -48 st | out to Base `b` |
| Base | `loom.math.add` | | Patch input `pitch` into `a`; out to Partials `pitch` |
| Partials | sub-patch `partial`, Stack, 8 copies | spread on Place 0.21875 | out to Level |
| Level | `loom.level.amplifier` | gain 0.5 | out to Patch output `out` |

- **Inside Partials** (each copy): Place (`loom.phase.shift`, offset 0.5, exposed as `Place` on 0 to 1) moves the glide phase; Octaves (`loom.level.factor-offset`, factor 0.8) turns it into pitch above Base (Partial pitch, `loom.math.add`) for a sine (Partial); Window (`loom.mod.lfo`, driven by Place's phase, amount -0.5, offset 0.5) gives the level on `out90`; Partial level (`loom.level.amplifier`) multiplies the sine by it.
- **Surface, in order:** `Lowest` (-48 to 0 st), `Rate` (0.01 to 0.25 Hz), `Down` (Off or On), `Level` (0 to 2). Each but Level has its own hover text.
- **Panel** (designed, 17 by 9 units): knobs Lowest, Rate, and Level in the first row; the Down switch under Rate.

Rules:

1. **K = 8 partials an octave apart.** Copy `k` sits at the place `p_k = wrap(x + o_k)`, where `x` is the glide phase and the offsets `o_k` are 1/8 apart. Its pitch is Base + 0.8 × `p_k`, so the eight span eight octaves, and the lowest sits at Lowest. At the default, -48 st (C0, about 16 Hz), they span about 16 Hz to 4 kHz, the audible range where a sine is heard as pitch. *Why eight:* fewer leave gaps that the ear follows as separate glides; more reach above 4 kHz, where a sine adds little to the pitch (Shepard).
2. **The window is fixed.** A partial's level is `0.5 - 0.5 cos(2π p_k)`: zero at the bottom and top of the span, full in the middle, the same bell over log frequency for every partial (Shepard, Risset). So a partial fades in as it enters and out as it leaves, and the ear never hears one arrive or go. Eight raised cosines 1/8 apart sum to a constant, so the loudness holds as the tone glides.
3. **The offsets come from a stack.** Partials is one partial run as 8 copies (ADR-0040), with an even spread on Place. The spread moves a value by an offset from -1 to 1 in the parameter's own range, here Place's -1 to 1, so an amount of 7/32 puts the copies from 0.0625 to 0.9375, 1/8 apart. *Why a stack and not eight lanes:* one partial is the job, done eight times (ADR-0081); a player can open it and change the count, and the spread keeps the copies even.
4. **Rate is the glide's speed.** Glide runs free at Rate. Each partial moves eight octaves a cycle, so the tone moves 8 × Rate octaves a second: 0.02 Hz is about 6 seconds an octave.
5. **Down reverses the glide.** Direction picks Glide's phase or its reverse; the Down switch is a Mute on a constant 1, turned into a select of 0 or 0.5. *Why a switch:* the setting stays on or off, as Reverse and Loop do. Turning it moves each partial to the mirror of its place, a jump the window keeps quiet at the ends but not in the middle.
6. **Phase drives it.** The `phase` input feeds Glide's own `phase` jack. Unpatched, the flattener leaves that jack unconnected, so Glide runs its own phase at Rate (ADR-0043). A cable from a Transport, an LFO, or any phase sets the glide instead, and Rate does nothing then; a cable held still holds the tone at one place.

### Acceptance criteria

- [x] The partials are an octave apart (`the_partials_are_an_octave_apart`).
- [x] They glide up by 2^0.4 in 0.2 s at Rate 0.25 Hz (`the_partials_glide_up`), and down with Down on (`down_makes_them_glide_down`).
- [x] The level holds within 3 dB over an octave of glide (`the_level_holds_as_it_glides`).
- [x] A cable into `phase` drives the glide; one held still holds the tone (`a_cable_into_phase_drives_the_glide`).
- [x] The example patch matches its reference render, and the built-in file matches the example.

## Out of scope

- A bowed string with friction (Smith, *Physical Audio Signal Processing*, "Bowed strings"): no module models the bow's stick and slip.
- A tube in place of the string, which the catalogue marks proposed.
- Decay as a time (String model, rule 2).
- Fine tuning by an all-pass in the loop: the Comb Filter's fractional delay already tunes the loop exactly.
- A stereo string.
- A Spread knob on the Endless glissando for the octaves it covers: it has eight partials an octave apart (its rule 1).
- A Wave select on the Cross-modulated pair (its rule 6), and outputs for A and B on their own: the pair has one Out.

## Sources

- K. Karplus and A. Strong, "Digital Synthesis of Plucked-String Timbres", *Computer Music Journal* 7(2), 1983: noise into a delay loop of one period with an averaging low-pass.
- D. A. Jaffe and J. O. Smith, "Extensions of the Karplus-Strong Plucked-String Algorithm", *Computer Music Journal* 7(2), 1983: the pick-position comb, the dynamics filter, and how decay changes with pitch.
- J. O. Smith, *Physical Audio Signal Processing*, W3K, 2010, "The Karplus-Strong Algorithm" and "Bowed strings" (the latter only to say what is out of scope).
- R. N. Shepard, "Circularity in Judgments of Relative Pitch", *Journal of the Acoustical Society of America* 36(12), 1964: partials an octave apart under a fixed bell over log frequency.
- J.-C. Risset, "Pitch Control and Pitch Paradoxes Demonstrated with Computer-Synthesized Sounds", *JASA* 46(1A), 1969: the continuous glide.
- J. M. Chowning, "The Synthesis of Complex Audio Spectra by Means of Frequency Modulation", *Journal of the Audio Engineering Society* 21(7), 1973: the sidebands at the carrier plus and minus multiples of the modulator.
- The Cross-modulated pair is otherwise our own derivation from the modules it uses, as [#1006](https://github.com/brylie/LoomDSP/issues/1006) asks; the ring product is the product-to-sum identity.
