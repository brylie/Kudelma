# ADR-0096: An empty step shows a faint dot

- **Status:** Accepted
- **Date:** 2026-12-18
- **Supersedes:** [ADR-0093](0093-controls-share-one-set-of-measures.md) in part: "An empty step in a step grid is a sunk slot at 1.32:1 on the tile, below 3:1. The row it sits in, the lit steps around it, and the step's own name in the screen reader's tree place it; no mark inside it is the only sign of the step." An empty step now has a mark of 3:1 or more inside it. Everything else in it still holds.
- **Specification:** [Panel widgets, Step grid, Cells](../design/panel-widgets.md#step-grid)

## Context

An empty step in a step grid is a sunk slot in `surfaces.slot`, 1.32:1 on the tile. WCAG 2.2, SC 1.4.11 asks 3:1 for the parts of a control a person needs to find it. ADR-0093 accepted the gap: the row, the lit steps round it, and the screen reader's names place an empty step. It left the choice to Brylie, since the usual way to meet 3:1 is an outline round every step, and "fewer borders" is a rule of the calmer controls.

## Options considered

1. **Keep the slot as it is.** No new mark, but a step that holds nothing is below 3:1 on the tile, and a grid that is mostly empty reads as a dark band.
2. **An outline round every empty step.** Meets 3:1, but a line round every step is what the eye meets first, against "fewer borders" (panel-widgets.md, Step grid, Cells).
3. **A faint round dot at the centre of every empty step.** Meets 3:1 with a mark the size of a point, and draws no line.

## Decision

Option 3 (Brylie, 2026-12-18: "Yes, faint dot"). Every empty step draws one round dot at its centre, `canvas.controls.cell_dot` across (4 px at 100%, scaled with the zoom), in `surfaces.control_edge`. That is 5.45:1 on `surfaces.slot`. It is the colour the approved calmer-controls mockup draws the dot in. *Why not the faintest colour over 3:1:* `tile_edge`, at 4.34:1, was measured first, but Brylie set the mockup as the direction, and the mockup uses `control_edge`. It has no outline. A step that holds something has no dot: its own fill or bar shows it. Under increased contrast the dot is the same.

## Consequences

- Every step grid, in rows and on a ring, and in its larger view, draws the dot. A step past its lane's length is not drawn, so it has none.
- A keys grid draws no dot: a key that is off is still drawn as a key, and its own shape marks it as something to press.
- `what_identifies_a_control_holds_three_to_one` checks the dot on the slot.
- One more shape for each empty step. It is built with the grid's picture, only when the grid's data changes.
