# ADR-0079: Data editors live in an editor host with two placements

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related requirements:** FR-PANEL-02, FR-LIB-12, FR-LIB-19, NFR-UX-01
- **Refines:** [ADR-0059](0059-the-panel-pane-hosts-a-second-canvas.md) (the Panel pane hosts a second canvas): the larger view is a third view of the same canvas element
- **Supersedes in part:** [ADR-0053](0053-module-anatomy-and-face-archetypes.md), its sentence on the Curve module: "Its editor docks below the canvas as a region of its own."
- **Related decisions:** [ADR-0077](0077-a-modules-lanes-over-song-time-edited-in-a-bottom-dock.md) (Automation's lanes in a dock along the bottom), [ADR-0041](0041-own-ui-layer.md) (our own UI layer)

## Context

Three data widgets need more room than a tile gives: the curve, the step grid, and the waveform ([panel widgets](../design/panel-widgets.md#larger-view)). The spec settles that each opens a larger view over the canvas, from a corner mark or Ctrl+Enter, with the same data, gestures, keys, and undo as on the tile.

ADR-0053 also gave the Curve module an editor of its own, docked below the canvas as a region. ADR-0077 then put Automation's lanes in a dock along the bottom, and Brylie decided on 2026-12-08 that the Curve module edits in the larger view, not a dock. So one app part has to serve two placements: a modal view over the canvas, and a non-modal dock along the bottom.

What the code has today:

- The curve's and the step grid's pointer gestures, keys, reader nodes, hover text, menus, and edits are written once, in the patch canvas's input layer (`loom-canvas` `CanvasModel` and `CanvasInput`). They find a widget through the tiles of a `Scene`.
- The Panel pane is a second view of the same canvas element, with a scene of its own and a zoom of its own (ADR-0059). Nothing else in the element knows which view it is.
- No dialog hosts a canvas, and no slot holds a dock.

## Options considered

1. **A third view of the canvas element.** The larger view is a dialog whose body is a canvas view with a scene of one tile: the widget alone, at the dialog's size. Every gesture, key, reader node, menu, and edit is the code the tile runs. *Chosen.*
2. **An `Editor` trait now.** Each editor is a value behind a narrow trait (title, extent, paint, events, reader nodes), hosted by its own element. The curve's and the step grid's input would move out of the canvas's input layer first: `curve_input.rs` (471 lines), `curve_keys.rs` (329), `grid_input.rs` (482), and `grid_keys.rs` (410), about 1,700 lines, each with one user. *Rejected for now:* the trait has no second shape to fit until an editor that is not made of tile widgets arrives. Built now, it would be shaped by the curve alone and moved again later. This replaces the navigator's earlier ruling for the trait in this work (2026-12-14).
3. **Each editor its own dialog code.** Every editor repeats Escape, focus return, the press outside, and the reader's dialog. *Rejected:* these drift apart, and the dock would be written once per editor.

## Decision

**An editor host owns where an editor sits and everything around it.** Its placement, its title bar (title and Close; for the dock, a resize edge), focus entry and return, Escape at the host level, the reader's root node, and its size limits. The editor inside owns only its content.

**Placement 1: the larger view (modal).** It follows the APG Dialog (Modal) pattern: a scrim, `role=dialog`, named by its title, the module's name and the widget's caption ("LFO: Shape"), focus to the editor on open and back to the control that opened it on close, Tab wrapping inside. Escape closes it unless the editor uses Escape itself: mid-drag, or with a point grabbed or selected. It opens from the widget's corner mark, from Ctrl+Enter (Cmd+Return) on the focused widget, and from "Open larger view" in the widget's menu, which Alt+Enter opens, so a keyboard with no function keys opens it two ways. Close, or a press outside it, closes it too. The press outside is taken and selects nothing beneath, and a drag that starts inside and ends outside does not close it. Its size is fixed on screen, at least 640 by 360 pixels and up to 80% of the window, whatever the canvas zoom.

**Placement 2: the dock (non-modal).** Full width below the canvas, a region in the region cycle (APG Landmark Regions, `role=region`): the canvas, the dock, the Panel pane, the right column, the toolbar. It is resizable by its top edge, a separator (APG Window Splitter). Its height and open state are saved with the patch's view state, not as undo steps. Escape never closes it; it moves focus to the canvas. Automation's lanes build this placement (ADR-0077).

**The editor inside is a view of the canvas element today.** The larger view of a curve or a step grid is a third view of the canvas element (`View::Larger`; the module and widget it shows are held with the session, as the Panel pane's tile is, since a view is named by its element's UI ID), as the Panel pane is the second (ADR-0059): its scene holds one tile with only that widget, zoomed to the view's size. The tile's code runs it, so there is one edit path, one set of keys, and one reader tree for each widget, and the tile follows every edit at once. Its scene is built from the patch as the canvas's is, never edited on its own.

**The `Editor` trait comes with the first editor that is not made of tile widgets.** That is the piano roll, or Automation's lanes in the dock (ADR-0077), whichever comes first. When it needs the host, the host's contract above stays, and the trait is written then, with two users to shape it. Pan and zoom inside the larger view can come then too; the spec does not ask for them.

**The Curve module has no dock of its own.** Its curve is edited on its tile and in the larger view, as every curve is.

## Consequences

- One place for dialog behaviour: Escape, focus return, Tab wrap, the press outside, and the reader's dialog node are written once in the host, and tested once through the `Ui` harness.
- No second copy of a widget's gestures or keys. A fix to the curve on a tile is a fix in the larger view.
- The canvas element gains a third view. Code that matches on `View` gains an arm, and each arm says what that view does differently.
- The dock placement is specified here but not built. Automation builds it, on this contract.
- A future editor that is not a tile widget needs the `Editor` trait first. This ADR names it so that work starts from a written contract.

## Prior art

Modal dialogs that hold a larger copy of an editor are common in music software, for envelopes, step sequences, and sample editors, and a bottom dock for clip and automation editors is common in timeline-based tools. We use the ideas and our own design: the host's contract follows the WAI-ARIA Authoring Practices Guide (Dialog (Modal), Landmark Regions, Window Splitter).
