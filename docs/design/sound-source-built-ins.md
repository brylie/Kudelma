# Sound Source Built-ins Specification

How the built-in sound sources made from existing modules work: the String model, the FM operator, and the Drum voice.

- **Kind:** living specification.
- **Status:** Implemented, M3. Agreed with the navigator on Brylie's handover of 2026-12-13, from the plan for [#1006](https://github.com/brylie/LoomDSP/issues/1006) (2026-12-14). The FM operator and the Drum voice agreed with the navigator on the plan for [#1002](https://github.com/brylie/LoomDSP/issues/1002) (2026-12-14).
- **Decision behind it:** none of its own. A built-in is an ordinary sub-patch shipped with the app ([built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14)). The Comb Filter's feedback jack follows [ADR-0076](../adr/0076-level-names-saved-values-and-parameter-jacks.md).
- **Use case and requirements:** FR-LIB-15. Catalogue entries [MT-SRC-07, MT-SRC-09, and MT-SRC-10](../product/module-catalogue/sound-sources.md).
- **Background:** [Plucked strings](../learn/plucked-strings.md). [Phase modulation](../learn/phase-modulation.md) and [feedback FM](../learn/feedback-fm.md) for the FM operator. The [Comb Filter](filters.md#comb-filter-mt-filter-05) and the [Low-Pass Gate](filters.md#low-pass-gate-mt-filter-06), which it is made of.
- **Prior art:** plucked-string synthesis from a delay loop is a textbook method, named after its authors. Frequency modulation synthesis is Chowning's published method (1973). We use the published theory and our own names.
- **Issues:** [#1006](https://github.com/brylie/LoomDSP/issues/1006), [#1002](https://github.com/brylie/LoomDSP/issues/1002).
- **Code:** `crates/loom-app/library/String model.ron`, with its twin in `examples/patches/string-model.ron`; behaviour tests in `crates/loom-modules/tests/string_model.rs`. The Comb Filter's `feedback` jack is in `crates/loom-modules/src/filter/comb.rs`. `crates/loom-app/library/FM operator.ron`, with its twin in `examples/patches/fm-operator.ron`; behaviour tests in `crates/loom-modules/tests/fm_operator.rs`. `crates/loom-app/library/Drum voice.ron`, with its twin in `examples/patches/drum-voice.ron`; behaviour tests in `crates/loom-modules/tests/drum_voice.rs`.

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

## FM operator (MT-SRC-07)

A built-in abstraction: one operator for frequency modulation synthesis. A player builds an FM voice from two or more, cabling one operator's output into another's `phase mod` input.

- **Ports:** inputs `pitch` (the note), `gate`, `velocity` (normal 1: full level unpatched, through the Velocity Amplifier's `level` normal, as on the [Synth voice](sub-patches.md#the-synth-voice-mt-src-08)), and `phase mod` (in cycles, as the oscillators' [phase modulation](oscillators.md#phase-modulation) input); output `out`.
- **Inside:**

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Ratio | `loom.pitch.math` | ratio 1/1 | Patch input `pitch` into `pitch`; `pitch` to Pitch sum `a` |
| Fine span | `loom.pitch.constant` | 1 st | out to Fine `in` |
| Fine | `loom.level.factor-offset` | factor 0 | out to Pitch sum `b` |
| Pitch sum | `loom.math.add` | | out to Osc `pitch` |
| Osc | `loom.osc.sine` | | Patch input `phase mod` into `phase_mod`; out to Amp `in` |
| Envelope | `loom.mod.envelope` | ADSR, attack 0.005 s, decay 0.3 s, sustain 0.7, release 0.3 s | Patch input `gate` into `gate`; out to Velocity `in` |
| Velocity | `loom.level.amplifier` | gain 1 | Patch input `velocity` into `level`; out to Amp `level` |
| Amp | `loom.level.amplifier` | gain 1 | out to Level `in` |
| Level | `loom.level.factor-offset` | factor 1 | out to Patch output `out` |

- **Surface, in order:** `ratio` and `divide` (Ratio's ratio top and bottom, 1 to 16), `fine` (−1 to 1, which is ±1 semitone at the ends), `attack`, `decay`, `sustain`, `release` (the Envelope's own ranges), and `level` (0 to 4, linear). Ratio, divide, fine, and level have their own hover text ([sub-patches](sub-patches.md#patch-file), `hover`).
- **Panel** (designed, 23 by 8 units): number boxes Ratio and Divide, then knobs Fine and Level in the first row; knobs Attack, Decay, Sustain, and Release in the second. The first row starts at the panel's top row, so no empty band sits between the ports and the controls.

Rules:

1. **The frequency is the note times ratio over divide,** plus `fine`. Chowning's ratios are whole numbers or their quotients, such as 1/1 for brass and 5/7 (ratio 5, divide 7) for a bell, so Ratio and Divide move in whole steps, as Pitch Math's ratio does. `fine` detunes by up to a semitone either way, built as the Synth voice's fine tune is. *Why a detune:* a small offset makes the reflected side frequencies miss the upper ones, so the tone beats (Chowning 1973, p. 532).
2. **With nothing in `phase mod`, the operator is a sine** at that frequency, shaped by its envelope and level, so one operator plays on its own.
3. **The modulation index is 2π times the modulator's output.** The sine's `phase_mod` is in cycles, so a modulator whose output peaks at `L` gives an index of `I = 2πL` radians at the carrier, and through the envelope `I(t) = 2π · level · envelope(t) · velocity`. The carrier and its side frequencies, `n` steps of the modulator's frequency away, have amplitudes `|J_n(I)|`, the Bessel functions of the first kind (Chowning 1973, eq. 1). *Why the modulator's envelope:* Chowning shapes the index with an envelope so that the spectrum changes through the note; here the modulator's own envelope does it.
4. **Level runs from 0 to 4, linear.** Chowning's examples peak at an index of 2 (drum-like), 5 (brass), 10 (bell), and 25 (wood drum) (pp. 532–533). A Level of 1 is an index of about 6.3, so Level reaches 4, an index of about 25. Above 1 the output is louder than full scale, which is for a modulator only; a carrier stays at 1 or below. *Why linear and not decibels:* as a modulator, Level is the index, and the theory and the explainers read it linearly. *Why a Scale and not an Amplifier's gain:* the gain stops at 2.
5. **Feedback** is a cable from `out` into the operator's own `phase mod`. The graph breaks the loop with a one-sample delay ([live patching](live-patching.md)). Phase feedback stays tamer than pitch feedback but still turns to noise at a high level ([feedback FM](../learn/feedback-fm.md)). There is no feedback knob.

The example patch, `fm-operator.ron`, is Chowning's brass-like tone (p. 532): a modulator into a carrier at 1/1, the modulator's Level 0.8, an index of about 5, with both envelopes alike, so the tone brightens as it grows louder. Each operator in it holds its own copy of the definition, as two inserted built-ins do.

### Acceptance criteria

- [x] With nothing in `phase mod`, the operator is a sine at the note, with no energy at the octave (`with_phase_mod_unpatched_it_is_a_sine_at_the_note`).
- [x] Ratio over divide sets the frequency: 2/1 an octave up, 3/2 a fifth (`ratio_over_divide_sets_the_frequency`).
- [x] A modulator at level `L` gives side frequencies of amplitude `|J_n(2πL)|` within 0.01, at indices 1 and 2, for `n` from 0 to 3, measured at c:m = 8/1 so that no reflected side frequency lands on a measured one (`side_frequencies_follow_the_bessel_functions`).
- [x] The example's modulator level of 0.8 is Chowning's brass index of 5, and its carrier plays no louder than its level (`the_example_is_chownings_brass_index`).
- [x] The example patch matches its reference render, and the built-in file matches the example (`loom-app` built-in tests).

## Drum voice (MT-SRC-09)

A built-in abstraction: one template for a kick, snare, hat, or other percussion. Each rising gate strikes it. Its parts follow the subtractive model of a drum: a pitched body whose pitch drops fast after the hit, noise for snares and hats, a shaper, a filter, and a short decay. The exciter, shaper, filter, and amplitude envelope are slots, so a player swaps a part to make another drum.

- **Ports:** inputs `pitch` (the note), `gate` (each rising edge strikes), and `velocity` (normal 1, as on the Synth voice); output `out`. These are the Voice role's names.
- **Inside:**

| Module | Kind | Part and values | Wiring |
|---|---|---|---|
| Sweep envelope | `loom.mod.envelope` | AD, attack 0.5 ms, decay 50 ms, curve 0.6 | Patch input `gate` into `gate`; out to Sweep span |
| Sweep span | `loom.level.factor-offset` | factor 0.3 | out to Pitch sum `b` |
| Pitch sum | `loom.math.add` | | Patch input `pitch` into `a`; out to Phase `pitch` |
| Phase | `loom.phase.generator` | octave −2 | Patch input `gate` into `reset`; `phase` to Exciter `phase` |
| Exciter | Sound source slot | Sine | out to Body mix `a` |
| Noise | `loom.osc.noise` | white | out to Noise level |
| Noise level | `loom.level.amplifier` | gain 0 | out to Body mix `b` |
| Body mix | `loom.math.add` | | out to Amp `in` |
| Amp envelope | Envelope slot | Envelope, AD, attack 1 ms, decay 0.4 s, curve 0.6 | Patch input `gate` into `gate`; out to Velocity `in` |
| Velocity | `loom.level.amplifier` | gain 1 | Patch input `velocity` into `level`; out to Amp `level` |
| Amp | `loom.level.amplifier` | gain 1 | out to Shaper `in` |
| Shaper | Shaper slot | Drive, Warm, drive 0.2, low cut 20 Hz | out to Filter `in` |
| Filter | Filter slot | SVF, cutoff 8 kHz, resonance 0 | out to Level `in` |
| Level | `loom.level.amplifier` | gain 0.5 | out to Patch output `out` |

- **Surface, in order:** `tune` (the Phase's tune, −24 to 24 st), `sweep` (Sweep span's factor, 0 to 0.5), `sweep time` (the Sweep envelope's decay, 1 ms to 0.5 s), `noise` (Noise level's gain, 0 to 1), `drive` (the Shaper slot's drive), `cutoff` and `res` (the Filter slot's cutoff and resonance), `decay` (the Amp envelope slot's decay, 1 ms to 2 s), and `level` (Level's gain, 0 to 1). Tune, sweep, sweep time, and noise have their own hover text. The slot parameters are role parameters, so their controls follow the slot across swaps ([slots](sub-patches.md#slots)).
- **Panel** (designed, 29 by 9 units): knobs Tune, Sweep, Sweep time, Noise, and Drive in the first row, the body of the hit; Cutoff, Resonance, Decay, and Level in the second, its colour and length.

Rules:

1. **The defaults are a kick:** a sine two octaves below the note (middle C plays C2, about 65 Hz), starting three octaves higher at the hit and falling to its pitch over about 50 ms, then dying away over 0.4 s.
2. **The sweep is linear in pitch,** so the frequency falls exponentially, the usual shape of a synthesized kick's pitch drop. At the hit the body sits `10 × sweep` octaves above its pitch.
3. **Every strike starts the same.** The gate resets the Phase, so the body's wave starts at 0 on each hit and every kick has the same attack. *Why:* a free-running oscillator starts each hit at a different point in its wave, so hits would differ in their first cycle, the part that makes a drum's click. The body follows a phase that the strike restarts, the phase-driven way of building ([ADR-0012](../adr/0012-arrangement-from-phase-driven-primitives.md)). Noise ignores the phase, as it should.
4. **The envelope shapes the hit before the shaper and filter,** so the drive follows the hit's level, dirtier at the hit and cleaner as it dies, and nothing rings in the filter between hits.
5. **Noise is a layer of its own,** beside the exciter, because the usual snare is a tonal body plus noise. With one exciter a snare would be noise alone.
6. **Tune moves nothing when the Exciter holds Noise:** Noise has no pitch. Tune keeps its value for when a pitched part comes back.

Recipes, from the defaults:

- **Snare:** tune 17 (about 175 Hz), sweep 0.1, sweep time 20 ms, noise 0.6, cutoff 6 kHz, decay 0.15 s.
- **Hat:** swap the Exciter to Noise and the Filter to Slope, response High-pass, cutoff 7 kHz; sweep 0, decay 50 ms.
- **Tom:** tune up by 7 to 12, sweep 0.15, decay 0.3 s.

The example patch, `drum-voice.ron`, plays a kick, the snare recipe, and the hat recipe on Euclidean gates: the kick on beats 1 and 3, the snare on 2 and 4, and the hat on each eighth. Each voice holds its own copy of the definition; the hat's copy has its slots swapped.

### Acceptance criteria

- [x] Nothing sounds before the first strike (`it_is_silent_before_the_first_strike`).
- [x] The pitch falls from the hit to the body, two octaves below the note, within 4 Hz (`the_pitch_falls_from_the_hit_to_the_body`).
- [x] By 0.45 s the default kick is 60 dB down (`it_dies_away_after_its_decay`).
- [x] Two strikes are the same wave within 0.001; without the phase reset they differ by more than 0.5 (`every_strike_starts_the_same`).
- [x] Noise at 0 adds nothing, and at 0.6 it adds noise (`the_noise_layer_adds_noise`).
- [x] The example patch matches its reference render, and the built-in file matches the example (`loom-app` built-in tests).

## Out of scope

- A bowed string with friction (Smith, *Physical Audio Signal Processing*, "Bowed strings"): no module models the bow's stick and slip.
- A tube in place of the string, which the catalogue marks proposed.
- Decay as a time (rule 2).
- Fine tuning by an all-pass in the loop: the Comb Filter's fractional delay already tunes the loop exactly.
- A stereo string.
- An index floor: Chowning's instrument moves the index between two values, `I1` and `I2`, and his woodwind tones start high and fall. The operator's index runs from 0 at the envelope's foot to its Level at the peak. A player who wants a floor adds an offset to the modulator's output.
- An operator at a fixed frequency, not following the note.
- A feedback knob (rule 5).
- Drum voice: a choice of drum by name (kick, snare, hat) on one control. The recipes are settings and slot swaps.
- Drum voice: a sample as the exciter. A sample reader fills the Sound source role, but no built-in ships audio.

## Sources

- A. Farnell, *Designing Sound*, MIT Press, 2010, and M. Russ, *Sound Synthesis and Sampling*, 3rd ed., Focal Press, 2009: general texts on synthesizing percussion from oscillators, noise, filters, and envelopes. The Drum voice is our own derivation from the modules LoomDSP has, as #1002 asks; it follows no one recipe from either book.

- J. M. Chowning, "The Synthesis of Complex Audio Spectra by Means of Frequency Modulation", *Journal of the Audio Engineering Society* 21(7), 1973, pp. 526–534: the spectrum as Bessel functions of the index (eq. 1, Fig. 2), the dynamic index (Fig. 10), and the brass, bell, drum, and wood drum parameters (pp. 532–533).

- K. Karplus and A. Strong, "Digital Synthesis of Plucked-String Timbres", *Computer Music Journal* 7(2), 1983: noise into a delay loop of one period with an averaging low-pass.
- D. A. Jaffe and J. O. Smith, "Extensions of the Karplus-Strong Plucked-String Algorithm", *Computer Music Journal* 7(2), 1983: the pick-position comb, the dynamics filter, and how decay changes with pitch.
- J. O. Smith, *Physical Audio Signal Processing*, W3K, 2010, "The Karplus-Strong Algorithm" and "Bowed strings" (the latter only to say what is out of scope).
