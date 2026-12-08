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
| Inputs | `in` (audio, default 0). `step` (gate), `select` (modulation, range 0 to 1), and `reset` (gate), each default 0, each downmixed |
| Outputs | `out1` to `out8` |
| Parameters | `mode`, `count`, `fade`, `repeats`, and `seed`, with Selector's ranges, defaults, and choices: Step, Select, Random; 2 to 8, default 4; 0 to 1 s, default 0.005 s, on the time mapping; Avoid, Allow |
| Panel | As Selector's: one row with a select list for `mode`, a number for `count`, and a knob for `fade`. `repeats` and `seed` in the inspector only |

- **Picking is Selector's, rule for rule.** Step waits on output 1 after a start or a `reset`. Select picks `floor(select × count)`, clamped, and holds on a value that is not finite. Random avoids the current output unless `repeats` is Allow. A `reset` comes before a `step` on the same frame. A modulated `seed` restarts the sequence. Lowering `count` moves to the last output in use. A change of `mode` keeps the output and the wait. The two modules share one picker in code. *Why:* a player who learns one knows the other, and one picker cannot drift into two behaviours.
- **Fade.** Each output has a gain that moves in a linear ramp toward 1 (the chosen output) or 0 (the others) over `fade` seconds. Output `k` is `in × gain_k / Σ gain`. At `fade` 0 the switch is instant. *Why divide by the sum:* the outputs then always add up to the input, also when switches come faster than the fade, so a Distributor that feeds a Mixer changes nothing.
- **An output that is not chosen gives 0,** not the last value it had. An output at gain 0 is exactly 0, even for an infinite input. *Why:* an output that holds would keep a gate open on a voice the Distributor has left. A Sample and Hold after an output gives a held value where one is wanted.
- **Stereo.** The Distributor is the second seeded route of ADR-0036. Its channel stays out of its seed, and a new right side copies the left side's random stream, so both sides of a stereo signal go to the same output ([stereo](stereo.md), rules 15 and 27). `step`, `select`, and `reset` downmix, so a stereo cable on them cannot part the sides.
- **Face:** event lanes, a lamp per output, when that archetype is built ([module faces](module-faces.md), [#951](https://github.com/brylie/LoomDSP/issues/951)).

## Mute (MT-ROUTE-03)

`loom.route.mute`: silences a signal on a button, or on a gate while one is connected, with a short fade so it never clicks.

| | |
|---|---|
| Inputs | `in` (audio, default 0). `gate` (gate, downmixed), labelled "Mute gate": a switched input. While a cable is in it, high mutes and low plays |
| Output | `out` |
| Parameters | `mute`: Off (default), On. `fade`: 0 to 1 s, default 0.005 s, on the time mapping |
| Panel | A toggle for `mute`, captioned "Mute", on the knob's row and level with its caption, as on Audio In. A knob for `fade` |

- **While a cable is in the gate, the gate decides; when it is pulled, `mute` decides.** High mutes and low plays, whatever the button says. The gate is a switched input ([ADR-0043](../adr/0043-unpatched-means-normalled.md), decision 3), as Transport's `run` is: a gate jack on a switch decides over the switch while it is connected. A voice past the end of a narrower gate cable reads the default, so for that voice the gate counts as pulled and the button decides ([ADR-0043](../adr/0043-unpatched-means-normalled.md), decision 1). When a cable goes in, the gate decides from its first frame. *Why:* every module reads "a gate jack on a switch" one way, so a player who knows Transport's Run knows Mute.
- **The fade** is a linear ramp of the gain between 1 and 0 over `fade` seconds, and `out = in × gain`. A mute that ends before its fade does turns back from where the gain is; it never jumps. At `fade` 0 the change is instant. On its first frame, after it is added, loaded, or reset, the gain takes its target at once, so a Mute that starts muted, by its button or by a gate high from the start, is silent from the first frame ([live patching](live-patching.md), rule 7). *Why linear:* it never overshoots, and over a few milliseconds it is the usual way to remove a click. Selector and the Distributor use the same ramp, from one helper in code (`route/ramp.rs`).
- **While the gain is exactly 0, the output is exactly 0,** so an infinite input does not leak as NaN.
- **Face:** levels, which shows the mute state, when that archetype is built.

## Acceptance criteria

- [x] Distributor: every picking rule of Selector holds, through one shared picker, and Selector's reference renders are bit-identical after the picker moved out. Tests: `route::distributor_tests`; references `selector_step`, `selector_random`, `distributor_step`, `distributor_random`.
- [x] Distributor: the outputs add up to the input during switches faster than the fade, and an output that is not chosen is exactly 0, even for an infinite input. Tests: `parts_always_sum_to_the_input_during_fast_switches`, `an_unchosen_output_is_exactly_zero_even_for_infinite_input`.
- [x] Distributor: both sides of a stereo signal go to the same output (strict state-copy check). Tests: `a_stereo_distributor_sends_both_sides_to_the_same_output`, the seeded-sides list in the copy-state check.
- [x] Mute: a connected gate decides over the toggle, and a pulled gate gives the toggle back; the fade is linear, turns back without a jump, and a muted output is exactly 0. Tests: `route::mute_tests`; reference `mute`.

## Out of scope

- The Matrix (MT-ROUTE-04) and Send and receive (MT-ROUTE-05). Their sections come with their own pull requests.
- Faces: each module names its archetype here, and the face is drawn with [#951](https://github.com/brylie/LoomDSP/issues/951).
