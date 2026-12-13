# Built-in copies in the module library

A dated research snapshot. It is evidence, not a decision. It lists the modules that hold their job more than once, for [ADR-0081](../adr/0081-a-module-does-its-job-once.md) (a module does its job once; more come from copies or a sub-patch). Brylie decides which modules change, and where.

- **Commit audited:** `8e0f09e38` on `main` (2026-12-12, "Euclidean Rhythm and Euclidean rings: gate Length as a share of a step (#1146)").
- **Date:** 2026-12-12.
- **Scope:** the 120 help pages in `docs/modules` (every built-in module and slot role), their descriptors and `process` code in `crates/loom-modules/src`, and the catalogue entries and Agreed specs for modules not yet built.
- **Rules followed:** read only; clean room (ADR-0018). No module was changed.

## Method

1. Every help page in `docs/modules` was flattened by a script into one line per module: its input, output, and parameter names.
2. A search of `crates/loom-modules/src` found every port or parameter name with a number in it (`trigger1`, `gate2`, `out90`).
3. A search of the descriptors found every description that says "lane", "channel", "four", or "eight".
4. The module catalogue was searched for planned entries with several lanes, outputs, or copies.
5. For each module found, the spec and the code were read to see whether its parts act on one another.

Each module was then put through the test in ADR-0081, rule 2: would N copies of a one-copy version, fed the same inputs, give the same outputs?

## Summary

| Module | What repeats | Finding | Brylie to decide |
|---|---|---|---|
| Chance (`loom.gate.chance`) | 4 lanes: `trigger1..4`, `chance1..4`, `a1..4`, `b1..4` | Done: one lane in the practitioner-review pull request (#1149) | No |
| Clock (`loom.clock.clock`) | Gates 2 to 4, each with `ratio` and `swing` | Rule applies | Decided: one gate, no Ratio (2026-12-13) |
| Random (`loom.mod.random`) | `out` and `out2` | Rule applies | Decided: `out2` removed (2026-12-13) |
| Multi-lane sequencer (MT-SEQ-01, not built) | 4 lanes, each with its outputs | Rule applies | Decided: one lane first; a multi-lane sequencer may be added later (ADR-0081, rule 4) |
| Automation (MT-MOD-14, not built) | 8 lanes per module | Rule applies | Decided: kept as an exception (2026-12-13) |
| Curve reader (MT-MOD-02, not built) | "Several lanes, each its own output" | Rule applies | Decided: one curve, one output (2026-12-13) |
| Mixer, Stereo Mixer | 4 inputs, each with level and mute (and pan) | Not copies: the sum is the job | Count and strips only |
| LFO (`loom.mod.lfo`) | `out90`, `out180`, `out270` | Exception: one phase, fixed offsets | No: confirmed in ADR-0081 |
| Coupled Phases (`loom.phase.coupled`) | 4 phases, 4 fire outputs | Exception: the phases pull one another | No |
| Selector (`loom.route.selector`), Distributor (not on `main`) | 8 inputs; several outputs | In progress in the Routing batch | No |
| Logic, State Machine | Numbered inputs | Not copies: many inputs to one result | No |
| Step Select, Phase Split, Shift Register, Voice Split, Note Values, Scale | Numbered outputs or stored scales | Not copies: one state read out on many ports | No |
| Filter Bank, Delay taps, Crossover, Multimode, One Pole, EQ | Bands, taps, responses | Not copies: one input, one rule, or one state | No |
| Biquad | `forward0..2`, `back1..2` | Not copies: coefficients of one filter | No |
| Sum, Spread Sum, Member, Select (hidden) | Numbered inputs | Not copies: the flattener's own modules for sub-patch modes | No |

## In progress

These are being changed on branches not yet merged into `main`, so this audit does not judge them as candidates.

### Chance (`loom.gate.chance`)

Four lanes, each a trigger input, a chance knob, and outputs A and B (`crates/loom-modules/src/rand.rs:497` to `:616`, `CHANCE_LANES = 4`). A lane with no cable follows the lane above (ADR-0043, the "Chance lanes" normal). The lanes share only the seed and the reset. Four Chance modules with one lane each, on the same trigger, with their own seeds, give the same kind of output. So the lanes are built-in copies.

The practitioner-review pull request reduces Chance to one input and two outputs, at Brylie's request (2026-12-12). It is not changed here. When it lands, the "Chance lanes" entry in ADR-0043 no longer applies, and the [normals explainer](../learn/normals.md) (line 47) and the [Chance spec](../design/p2-modules.md#chance-mt-rand-03) change with it.

### Selector and Distributor

The Routing batch has Selector changes and a new Distributor (one input to one of several outputs), not yet pushed. Both are a choice across inputs or outputs, which is one job, so they look like "many inputs to one result" below. They are left to that batch.

## Rule applies

### Clock (`loom.clock.clock`)

Gates 2 to 4 (`gate2..4`), each with its own `ratio` and `swing`, all sharing `width` ([clock](../design/clock.md), "Gates 2 to 4"). Each gate counts from position 0 on the transport, so all meet the main cycle at bar 1.

Every Clock reads the same transport and counts from bar 1, so a second Clock is already locked to the first. A Clock with one gate and a Ratio parameter, placed four times, gives the same gates. So gates 2 to 4 are built-in copies.

Reducing it costs something: a Clock with a ratio of "Same" is the plain Clock, so one-gate Clock would gain a Ratio knob, and the shared `width` would become one per copy. The spec's reason for gates only ("a phase, a trigger, and a gate for each would put twelve outputs on one tile") is about tile size, which ADR-0081 rule 3 does not accept as a reason.

**Question for Brylie:** reduce Clock to one gate with a Ratio, and ship four locked gates as an abstraction if wanted, or keep gates 2 to 4 as a stated exception?

**Decided** by Brylie on 2026-12-13: "I believe the clock gates 2 to 4 can be split out, and we have a clock divider. And since we have a multi-out, we don't need multiple outputs. Like I can run multiple wires from one output of the clock, I think." Gates 2 to 4 and their ratios and swings are removed, and no Ratio knob is added: other rates come from Clock Divide, a second Clock, or Phase Scale and Phase Trigger ([clock](../design/clock.md#one-gate)).

### Random (`loom.mod.random`)

`out` and `out2`, two independent values that both move on each trigger (`rand.rs:117` to `:130`, `:378`). The spec gives the reason: "one clock often needs two unrelated random values, such as a pitch and a velocity" ([p2-modules](../design/p2-modules.md#random-mt-rand-01), line 39). The two outputs do not act on each other: the spec says a cable on one must not change the other.

Two Random modules on the same trigger with different seeds give the same. So `out2` is a built-in copy. The cost of removing it is one more tile where a pair is wanted.

**Question for Brylie:** drop `out2`, or keep it as an exception? The spec's reason is convenience, which rule 3 does not accept on its own.

**Decided** by Brylie on 2026-12-13: "Similarly with random out 2, we can just use 2 random modules." `out2` is removed; `out` plays as before, bit for bit ([p2-modules](../design/p2-modules.md#random-mt-rand-01)).

### Multi-lane sequencer (MT-SEQ-01, Agreed, not built)

Four fixed lanes of stored steps, each with its own length, type, and outputs ([p2-modules](../design/p2-modules.md#multi-lane-sequencer-mt-seq-01)). The spec says: "Why four: ports are static in a descriptor." The lanes share `read`, `division`, `clock`, `phase`, `select`, and `reset`. The catalogue adds that the face shows after how many bars the lanes line up again. FR-LIB-14 asks for "several lanes of different lengths, rates, and directions in one module".

Four one-lane sequencers on the same phase give the same outputs, as four Euclidean Rhythm modules do in Euclidean rings. Only the line-up readout looks across lanes, and an abstraction could show it on its own panel. So the lanes are built-in copies. This is the largest case, and it is not built yet, so changing it now costs no patches.

**Decided** when Brylie accepted ADR-0081 (2026-12-12): the sequencer is built with one lane first, and FR-LIB-14 now says so. A multi-lane sequencer, with lanes that work together, may return later as an addition beside it (rule 4).

### Automation (MT-MOD-14, Agreed, not built)

Eight lanes per module, each with its own output; "more lanes are more Automation modules" ([automation lanes](../design/automation-lanes.md), ADR-0077). The spec's decisions table chose groups of 8 (navigator, 2026-12-08). Every lane of every Automation module is edited together in one dock, so the dock, not the module, is what joins the lanes.

Eight one-lane Automation modules give the same outputs. So the lanes are built-in copies. ADR-0077 is accepted and frozen; changing the group size to 1 is a spec change, and would need a new ADR only if it changes ADR-0077's decision.

**Question for Brylie:** one lane per Automation module, or keep groups of eight as an exception (for example, to keep the canvas small in a long piece)?

**Decided** by Brylie on 2026-12-13: "Now automation lanes are a different story, and so I think having multiple lanes for drawing automation as well as separate outputs, it makes sense for that one." Groups of eight stay, as an exception: the lanes are drawn together on one timeline ([automation lanes](../design/automation-lanes.md#the-automation-module)).

### Curve reader (MT-MOD-02, Planned)

The catalogue says "Several lanes, each its own output". No spec yet. The rule applies from the start: one lane per module unless the spec finds the lanes interact.

**Decided** by Brylie on 2026-12-13: "Curve reader, I don't know. I guess we could use multiple curve readers. So we could split." One curve and one output per module; more curves are more copies ([module faces](../design/module-faces.md#the-curve-modules-docked-editor)).

## Exceptions

### LFO (`loom.mod.lfo`)

`out90`, `out180`, and `out270` are the same wave a quarter, a half, and three quarters of a cycle ahead ([p1-modules](../design/p1-modules.md), line 284). They read one phase, and their fixed offsets are the point: with `out` they draw a circle on an XY scope and give four evenly spaced sources. A copy could do it through Phase Shift, but only by patching the first LFO's phase into it. This fits rule 3's shared phase. Brylie confirmed it as an exception when accepting ADR-0081 (2026-12-12).

### Coupled Phases (`loom.phase.coupled`)

Four phases that pull one another forward each time one wraps (`crates/loom-modules/src/phase/coupled.rs:1`, `:65`). Copies could not pull one another. Shared state is the job. Confirmed as an exception in ADR-0081.

## Not copies

### Many inputs to one result

- **Mixer** and **Stereo Mixer** (`loom.mix.mixer`, `loom.mix.stereo`): four inputs, summed. The sum is the job, so copies would not do it. Each input's level, mute, and pan repeat, as a mixer's channel strips do. Two smaller points stay open: the fixed count of four (a second Mixer into the first covers more), and whether the strips should be separate modules. The Routing batch plan mentions a strip refactor with a Pan module; that work is not on `main`.
- **Logic** (`loom.logic.logic`): four inputs to one vote.
- **State Machine** (`loom.logic.state-machine`): four events move one state.

### One state read out on many ports

- **Step Select** (`gate1..8`), **Phase Split** (`phase1..8`), **Shift Register** (`out1..8`), **State Machine** (`gate1..8`): each output reads one shared phase or state. A copy would have its own state, so it could not give the same outputs.
- **Voice Split** (`out1..8`): the voices of one polyphonic cable, by number ([polyphony](../design/polyphony.md), line 311). It is the way out of a bundle, as ADR-0081 rule 4 expects.
- **Note Values**: twelve outputs, one per pitch class, from one analysis.
- **Scale** (`root1..8`): eight stored scales, one active at a time. The stored scales are data, chosen by one shared state.
- **Multimode** and **One Pole**: several responses of one filter state.
- **Hilbert**: one transform with three outputs.

### Repeats inside the sound

- **Filter Bank**: bands set by one spacing rule from one frequency, summed into one output.
- **Delay taps**: taps on one buffer.
- **Crossover**: bands that add back to the input.
- **EQ**: fixed bands in series on one signal.
- **Biquad**: the five coefficients of one filter.

### Hidden modules

Sum, Spread Sum, Member, and Select (`crates/loom-modules/src/structure/modes.rs`) are added by the flattener for sub-patch modes, and players do not place them.

## Not checked

- Panels and tiles on screen: the audit read descriptors and help pages, not sheets.
- Modules on branches not merged into `main`, apart from the notes above on Chance, Selector, and Distributor.
- Whether any planned catalogue entry beyond those named has copies hidden in its words. The search covered "lanes", "channels", "outputs", "inputs", "copies", and number words.
