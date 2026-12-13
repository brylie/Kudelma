# Routing Modules Specification

Modules that choose where a signal goes: the Distributor and Mute.

- **Kind:** living specification.
- **Status:** Agreed, M3 (navigator, 2026-12-08), for the Distributor and Mute.
- **Decision behind it:** [ADR-0036](../adr/0036-a-seeded-route-keeps-both-sides-together.md) for the Distributor's seed on a stereo cable, and [ADR-0043](../adr/0043-unpatched-means-normalled.md) for Mute's gate, a switched input. It follows [ADR-0007](../adr/0007-polymorphic-signal-model.md) (signals) and [ADR-0018](../adr/0018-clean-room-module-development.md) (clean room).
- **Use case and requirements:** FR-LIB-30, NFR-SND-04. Catalogue: MT-ROUTE-02, MT-ROUTE-03.
- **Background:** [Triggers and gates](../learn/triggers-and-gates.md), [Repeatable randomness](../learn/repeatable-randomness.md), [Stereo cables](../learn/stereo-cables.md).
- **Prior art:** none named. Each module is designed from its purpose.
- **Issues:** [#992](https://github.com/brylie/LoomDSP/issues/992).
- **Code:** `crates/loom-modules/src/route.rs` (Selector), `route/picker.rs` (the picking that Selector and the Distributor share), `route/distributor.rs`, `route/mute.rs`, and `route/ramp.rs` (the fade they share).

## Goal

> One sequencer line plays four synth voices in turn: a Distributor sends each note's gate to the next voice. On stage I mute the drums on the downbeat with a button, and the fade is short enough that nothing clicks.

## Rules for all modules here

The [rules for M1 modules](p1-modules.md#rules-for-all-modules-here) apply: IDs by category, a label and description for every port and parameter, choices with names, the module checklist with reference tests at block sizes 1, 77, and 512, and ADR-0037 for overflows. Gate inputs switch with hysteresis ([ADR-0068](../adr/0068-gate-inputs-switch-with-hysteresis.md)), and triggers are rising edges.

## Distributor (MT-ROUTE-02)

`loom.route.distributor`: sends one input to one of up to eight outputs. It is [Selector](p2-modules.md#selector-mt-route-01) turned around, and it picks in the same three ways.

| | |
|---|---|
| Inputs | `in` (audio, default 0). `clock` (gate), `select` (modulation, range 0 to 1), and `reset` (gate), each default 0, each downmixed |
| Outputs | `out1` to `out8` |
| Parameters | `mode`, `count`, `fade`, `repeats`, and `seed`, with Selector's ranges, defaults, and choices: Step, Select, Random; 2 to 8, default 4; 0 to 1 s, default 0.005 s, on the time mapping; Avoid, Allow |
| Panel | As Selector's: one row with a select list for `mode`, a number for `count`, and a knob for `fade`. `repeats` and `seed` in the inspector only |

- **Picking is Selector's, rule for rule.** Step waits on output 1 after a start or a `reset`. Select picks `floor(select × count)`, clamped, and holds on a value that is not finite. Random avoids the current output unless `repeats` is Allow. A `reset` comes before a `clock` on the same frame. A modulated `seed` restarts the sequence. Lowering `count` moves to the last output in use. A change of `mode` keeps the output and the wait. The two modules share one picker in code. *Why:* a player who learns one knows the other, and one picker cannot drift into two behaviours. Each module draws from its own random streams, keyed by its ID ([p2 modules](p2-modules.md), rule 1), so a Distributor and a Selector on the same seed make different picks.
- **Fade.** Each output has a gain that moves in a linear ramp toward 1 (the chosen output) or 0 (the others) over `fade` seconds. Output `k` is `in × gain_k / Σ gain`. At `fade` 0 the switch is instant. *Why divide by the sum:* the outputs then always add up to the input, also when switches come faster than the fade, so a Distributor that feeds a Mixer changes nothing.
- **An output that is not chosen gives 0,** not the last value it had. An output at gain 0 is exactly 0, even for an infinite input. *Why:* an output that holds would keep a gate open on a voice the Distributor has left. A Sample and Hold after an output gives a held value where one is wanted.
- **Stereo.** The Distributor is the second seeded route of ADR-0036. Its channel stays out of its seed, and a new right side copies the left side's random stream, so both sides of a stereo signal go to the same output ([stereo](stereo.md), rules 15 and 27). `clock`, `select`, and `reset` downmix, so a stereo cable on them cannot part the sides.
- **Face:** event lanes, a lamp per output, when that archetype is built ([module faces](module-faces.md), [#951](https://github.com/brylie/LoomDSP/issues/951)).

## Mute (MT-ROUTE-03)

`loom.route.mute`: silences a signal on a button, or on a gate while one is connected, with a fade out and a fade in so it never clicks.

| | |
|---|---|
| Inputs | `in` (audio, default 0). `gate` (gate, downmixed), labelled "Mute gate": a switched input. While a cable is in it, high mutes and low plays |
| Output | `out` |
| Parameters | `mute`: Off (default), On. `fade_out` ("Fade out") and `fade_in` ("Fade in"): each 0 to 30 s, default 0.005 s, on the time mapping |
| Panel | A toggle for `mute`, captioned "Mute", on the knobs' row and level with their captions, as on Audio In. Knobs for `fade_out` and `fade_in`, in that order |

- **While a cable is in the gate, the gate decides; when it is pulled, `mute` decides.** High mutes and low plays, whatever the button says. The gate is a switched input ([ADR-0043](../adr/0043-unpatched-means-normalled.md), decision 3), as Transport's `run` is: a gate jack on a switch decides over the switch while it is connected. A voice past the end of a narrower gate cable reads the default, so for that voice the gate counts as pulled and the button decides ([ADR-0043](../adr/0043-unpatched-means-normalled.md), decision 1). When a cable goes in, the gate decides from its first frame. *Why:* every module reads "a gate jack on a switch" one way, so a player who knows Transport's Run knows Mute.
- **The fade** has a progress `p` from 0 (muted) to 1 (playing) that moves in a straight line: down over `fade_out` seconds while muted, and up over `fade_in` seconds while playing. The progress moves at one whole fade per fade time, using the linear ramp that Selector and the Distributor use (`route/ramp.rs`). *Why two times:* a performer often wants a quick cut and a slow swell back, or the other way round. *Why the time mapping:* its knob travel is logarithmic from 1 ms, so the few milliseconds that remove a click are as easy to set as a 30 s swell.
- **The gain follows a sine law:** `gain = sin(p × π/2)`, and `out = in × gain`. This is the fade-in weight of the sine and cosine fade pair, used here on one signal ([Fink, Holters, and Zölzer, 2016](#sources)). *Why a sine:* it leaves silence with a slope, so a fade in is heard at once, and it meets full gain with no slope, so the end of a fade has no corner. It is not an equal-power law, which is a crossfade between two signals. A fade's middle is at `sin(π/4)`, about −3 dB.
- **A fade that turns back** starts from the current progress, so the gain never jumps, and takes the time for the distance left, which depends on the way it goes. From progress `p`, a fade down takes `p × fade_out` seconds and a fade up takes `(1 − p) × fade_in` seconds.
- **At a fade time of 0** the change is instant: the ramp takes the whole step in one frame, as Selector's and the Distributor's do. On audio it clicks. *Why allowed:* a hard cut is what a player wants when they chop a signal with a fast gate, and a floor would take that away. Both times default to 5 ms, so a new Mute never clicks.
- **On its first frame**, after it is added, loaded, or reset, the progress takes its target at once, so a Mute that starts muted, by its button or by a gate high from the start, is silent from the first frame ([live patching](live-patching.md), rule 7).
- **While the gain is exactly 0, the output is exactly 0,** so an infinite input does not leak as NaN.
- **Face:** levels, which shows the mute state, when that archetype is built.

## Acceptance criteria

- [x] Distributor: every picking rule of Selector holds, through one shared picker, and Selector's reference renders are bit-identical after the picker moved out. Tests: `route::distributor_tests`; references `selector_step`, `selector_random`, `distributor_step`, `distributor_random`.
- [x] Distributor: the outputs add up to the input during switches faster than the fade, and an output that is not chosen is exactly 0, even for an infinite input. Tests: `parts_always_sum_to_the_input_during_fast_switches`, `an_unchosen_output_is_exactly_zero_even_for_infinite_input`.
- [x] Distributor: both sides of a stereo signal go to the same output (strict state-copy check). Tests: `a_stereo_distributor_sends_both_sides_to_the_same_output`, the seeded-sides list in the copy-state check.
- [x] Mute: a connected gate decides over the toggle, and a pulled gate gives the toggle back; the fade out and the fade in each follow the sine law over their own times, a fade turns back without a jump and takes the time for the distance left, and a muted output is exactly 0. Tests: `mute_fades_out_and_in_along_the_sine_law`, `the_sine_law_meets_its_ends_exactly`, `a_turned_fade_takes_the_time_for_the_distance_left`, and the rest of `route::mute_tests`; reference `mute`.

## Out of scope

- The Matrix (MT-ROUTE-04) and Send and receive (MT-ROUTE-05). Their sections come with their own pull requests.
- Faces: each module names its archetype here, and the face is drawn with [#951](https://github.com/brylie/LoomDSP/issues/951).

## Sources

- M. Fink, M. Holters, and U. Zölzer, "Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing", *Proceedings of the 19th International Conference on Digital Audio Effects (DAFx-16)*, Brno, Czech Republic, 2016. The sine and cosine fade weights. Mute uses the sine weight alone, as a fade curve for one signal.
