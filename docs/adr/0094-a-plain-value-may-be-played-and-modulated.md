# ADR-0094: A plain value may be played and modulated too

- **Status:** Accepted
- **Date:** 2026-12-18
- **Supersedes:** [ADR-0093](0093-controls-share-one-set-of-measures.md) in part: "**A knob or a fader** is for what a player moves while the music plays, or modulates". A plain value may be played and modulated too, and the choice between them follows what reads best. Everything else in it still holds.
- **Specification:** [Visual system, Shared measures](../design/visual-system.md#shared-measures), [Panels, principle 12](../design/panels.md#panel-layout), [Panel widgets, Number](../design/panel-widgets.md#number)

## Context

ADR-0093 says that a knob or a fader is "for what a player moves while the music plays, or modulates", and a value that drags is for a setting whose exact number matters. Read strictly, that sends every control that could be played or modulated to a knob. Every parameter can be modulated, so the rule would leave almost nothing for a plain value.

That was not the intent. Brylie, 2026-12-18: "We can modulate and move the plain value readouts as well. I don't want to prohibit us from using that value UX just because it might be modulated or performed."

A plain value is played as a knob is: it drags, a click types it, and a bar under it shows its modulation. So being played or modulated does not decide between the two.

## Options considered

1. **Keep the rule as written.** Simple to check, but it rules out the plain value wherever a parameter is modulated, which is almost everywhere.
2. **Choose by what reads best.** A knob where its position says something at a glance, as a filter's cutoff among other knobs does. A plain value where the number is what matters, or where a knob only repeats what another part of the tile already shows.

## Decision

Option 2 (Brylie, 2026-12-18). A plain value may be played and modulated, as a knob may. The choice between a knob or a fader and a plain value follows what reads best on that module, not whether the parameter is played or modulated.

The first use: Constant, Level Constant, and Pitch Constant each show one plain value, and no number line or knob. On each, the line and the knob under it set the same value twice. Macro keeps its number line, as a control a player reaches for.

## Consequences

- Visual-system.md, panels.md principle 12, and panel-widgets.md say the rule this way.
- module-faces.md no longer lists the three constants among the number lines.
- A module may move between a knob and a plain value later, when a drawing shows one reads better. That is a layout change, not a new decision.
