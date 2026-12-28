# ADR-0115: A number may hide a control that it leaves with no effect

- **Status:** Accepted
- **Date:** 2026-12-27
- **Related requirements:** FR-PANEL-01, FR-PANEL-09, NFR-UX-01
- **Related decisions:** [ADR-0030](0030-panels-hide-controls-a-mode-does-not-use.md) (panels hide the controls a mode does not use). This ADR refines one point of it, below.
- **Specification:** [Panels, Voice-count choice filtering](../design/panels.md#voice-count-choice-filtering)

## Context

ADR-0030 hides a control that does nothing in the current mode. It says that only a choice parameter can hide controls, "so the layout changes only when a mode is picked, never while a knob turns".

Some controls do nothing because of a number. Mode on the Chord Sequencer picks how one voice plays notes that overlap. With two voices or more it offers one choice, so it sets nothing. A list with one choice looks live and does nothing when a player clicks it.

## Options considered

1. **Only a choice may hide.** The list stays, with one choice in it. The tile never moves. The control does nothing.
2. **Any number may hide any control,** at any limit. The tile could then change at many points of one drag.
3. **A number may hide a control when one value of that number is the border.** The tile changes at one point only, and that point has a meaning: one voice or several.

## Decision

Option 3.

- **A number may hide a control when one value of the number decides whether the control has an effect.** Examples are Voices at 1 and Unison at 1. A number with a range of settings, such as a rate or a level, hides nothing.
- **The set value decides, not the modulated one.** *Why:* a control must not come and go while a signal moves it.
- **The number that the player turns stays in its place** when the control goes. *Why:* it is under the pointer.
- **The stored value of a hidden control stays.** It is back when the control is back.
- **The inspector lists the hidden control** and says when it is used, as ADR-0030 asks.

The rest of ADR-0030 stands: how a tile closes up, and that nothing becomes unreachable.

## Consequences

- A tile can change its height while a player drags Voices past 1. It changes once each way.
- A number that hides a control must be in another row, or in a place that does not move.
