# ADR-0095: A port's range may follow a choice on its own module

- **Status:** Accepted
- **Date:** 2026-12-18
- **Specification:** [Port ranges, A range that follows a choice](../design/port-ranges.md#a-range-that-follows-a-choice), [Macro](../design/p2-modules.md#macro-mt-ui-02)

## Context

A port declares its nominal range in its descriptor, and its polarity comes from that range ([port ranges](../design/port-ranges.md), Tier 1). No ADR decided this; Tier 1 made the range a fixed fact of the descriptor, and this decision lets it follow a choice. The compiler reads the polarity of a modulation source into each assignment, so a bipolar source on a unipolar assignment is remapped ([modulation](../design/modulation.md), rule 4). Until now, no port fact changed with a parameter: the compiler binds ports when the patch changes, not when a knob moves.

Brylie asked for a Range list on Macro, with two named choices, "0 to 1" and "-1 to 1" (2026-12-18). With "-1 to 1", Macro's output goes from -1 to 1 and is bipolar, its number line is centred on 0, and its knob's arc starts at the top. A fixed range cannot say this: the output would declare 0 to 1 while it sends -1, and every assignment would remap it as unipolar.

## Options considered

1. **Keep port ranges fixed, and give Macro a second output, "Bipolar".** No change in the core. But it is a jack where the player asked for a list, and the knob, the number line and the help page cannot show which output the player means.
2. **Declare Macro's output -1 to 1 always.** Simple, but every saved assignment from a Macro changes its remap, so old patches sound different, and a 0 to 1 Macro reads as bipolar.
3. **Let a port's range follow a named choice on the same module.** The port names the choice parameter and gives one span for each choice. The choice must be graph-shaping, so a change recompiles on the control thread and the compiler reads the new polarity into every assignment.

## Decision

Option 3, Brylie's choice. A port's range may follow a choice of its own module (`PortRange::PerChoice`), and only a choice:

- The parameter it follows is a graph-shaping whole number with named choices, and the port gives one finite, increasing span for each choice. The registry checks it.
- A change of the choice recompiles the patch off the audio thread, as every graph-shaping edit does. A move of any other parameter never does. *Why only a choice:* a list changes rarely and on purpose, so a recompile is cheap. A continuous value would recompile on every step of a drag.
- What reads a port's range reads it at the module's held values: the compiler's polarity, the number line's axis, the port's hover text, and the inspector. The help page names the span for each choice.

A parameter's bounds may follow a choice the same way (`ParamOptions::bounds`), as a parameter's dB span already does (`DbSpan::PerChoice`). Macro uses both: its Value goes from 0 to 1 or from -1 to 1, and its output equals its Value.

## Consequences

- Macro gets a Range list. A saved patch without it loads with "0 to 1" and sounds as before.
- A future module with a range switch, such as an offset or an LFO's unipolar setting, can use the same form.
- A port's polarity is no longer a constant of its descriptor. Code that reads it must pass the module's values. `PortSpec::nominal_range` and `PortSpec::polarity` give the first choice's span, for code that has no module, such as a test of a descriptor.
