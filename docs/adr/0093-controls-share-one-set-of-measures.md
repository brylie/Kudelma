# ADR-0093: Controls share one set of measures, and modules stand on the canvas

- **Status:** Accepted
- **Date:** 2026-12-17
- **Related decisions:** [ADR-0024](0024-widgets-follow-the-kind-of-value.md) (widgets follow the kind of value), [ADR-0025](0025-one-design-language-and-derived-panels.md) (one design language), [ADR-0054](0054-one-style-definition-in-its-own-crate.md) (one style definition), [ADR-0057](0057-tile-geometry-is-fixed-by-the-dark-style.md) (tile geometry)
- **Refines:** [ADR-0057](0057-tile-geometry-is-fixed-by-the-dark-style.md). It still holds: tile geometry stays fixed by the dark style, and this decision only changes the measures that style holds.
- **Specification:** [Visual system, Shared measures](../design/visual-system.md#shared-measures), [Panel widgets](../design/panel-widgets.md)

## Context

Each control was drawn by itself, with sizes of its own. A fader's cap was 15 by 6 px and a range's handle 6 by 8.5 px, so both were hard to take with a mouse. Text was 11 px. The tile, its picture, its lists, and its switches each had an outline of the same strength, so nothing on a module stood out. People who saw the app said that it looked like a toy, and did not give them confidence. An instrument for the stage must look and feel reliable.

The goal behind the look is flow (Brylie, 2026-12-17): the app helps a player get into a state of flow and stay there. A shape, a position, or a link that the eye takes in at once leaves the mind free for the music. A label to read, or a number to match with another, takes it away. So each mark must earn its place, and what can be seen is not also written.

## Options considered

1. **Change tokens one at a time.** Little work at once. Each control gets better by itself, and the set still has no shared proportions.
2. **Draw controls like hardware,** with materials, screws, and highlights. It gives weight, and it also takes room and attention from what a player must read.
3. **One set of measures and one rule for depth.** Every control takes its sizes from the same short list, and depth says what a part is for.

## Decision

Option 3 (Brylie, 2026-12-17, from a working drawing).

- **Shared measures.** A grip is 32 px long and 20 px deep: a knob's body, a fader's cap, a range's handle. A track is 8 px wide. A box is 32 px high. A knob and a fader take the same 56 px column. Every gap is a multiple of 4 px, and a tile's margin is 16 px. Text on a tile is 14 px.
- **The panel grid is 20 px,** not 15. A knob's 3 units are then its column and one gap.
- **Depth says what a part is for.** What a player moves is raised. What a player reads, or fills in, is sunk. Only a set value is orange.
- **A tile stands on the canvas.** It has a light top edge and a soft shadow in place of the grey outline. The selection and the focus keep their outlines.
- **A display shows the shape of what the module does:** a 2.5 px line with a light fill of the same colour, in a sunken well. Each module's picture is thought out for that module.
- **A row's ports are one group** in a sunken band of its own, with one symbol each for gate, value, and accent. A dotted thread leads from the row to its group, so neither needs a number. The full name is in the hover text, at the focus, and in the accessibility tree.
- **Progress shows on the thing that plays,** such as an outline round the playing step, never on a separate sign. A part that only shows never looks like one a player can press.
- **A number is its own control.** A drag changes it, up or right for more, and a still click opens it for typing. It has no minus and plus buttons. A select list still opens, because a player must see the names to choose one.
- **A symbol over a draggable value** is for a setting whose exact number matters, and whose symbol can be a picture of what the value changes, such as an envelope's times. **A knob or a fader** is for what a player moves while the music plays, or modulates: its position reads at a glance, and its ring shows the modulation. Where no clear symbol exists, the word stays. The name shows on hover and at the keyboard focus, and a screen reader always gets it.
- **A two-state button** is for what a player presses while the music plays, such as mute and solo. It stands up when off, and is pressed in and lit when on. A switch is for a setting that is chosen and left.

## Consequences

- Modules grow by about a third. Saved patches keep their positions, so their modules can overlap. The patch library is laid out again in the same change.
- **A tile's edge is fainter.** The tile is 1.23:1 on the canvas, where the outline was over 3:1. The outline helped a player with low vision to see where a tile ends. It comes back when the system asks for more contrast.
- **What identifies a control stays at 3:1 or more** (WCAG 2.2, SC 1.4.11): the pointer line on a knob's body, the value, the rest of a knob's arc and of a fader's or a range's track (`tile_edge`, 3.28:1 on the tile), and a list's down mark and a number's arrows (`text_dim` on the box). The test `what_identifies_a_control_holds_three_to_one` checks each. A body's fill and its shadow may be fainter, because they are never the only sign. An empty step in a step grid is a sunk slot at 1.32:1 on the tile, below 3:1. The row it sits in, the lit steps around it, and the step's own name in the screen reader's tree place it; no mark inside it is the only sign of the step.
- A new control takes its sizes from the shared measures. A size outside them needs a reason in the specification.
