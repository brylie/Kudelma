# Zoom to Icons Specification

Zoom out, and each module becomes its icon while the player's own layout closes up, so the whole patch is on screen and can be read. A screen reader goes through the same levels.

- **Kind:** living specification.
- **Status:** Draft. Do not build from it yet.
- **Decision behind it:** None (builds on [ADR-0088](../adr/0088-each-module-has-an-icon-in-a-file-of-its-own.md), an icon for each module).
- **Use case and requirements:** FR-CANVAS-11, FR-CANVAS-13, NFR-UX-07. With this spec, the farthest step of FR-CANVAS-11 changes.
- **Prior art:** semantic zoom, from information visualisation research: zooming out changes what is drawn, and not only its size. Online maps do it. The order-keeping layout is the one-dimensional compaction used in graph drawing and circuit layout, one axis at a time.
- **Issues:** None yet.
- **Code:** None yet. The level of detail steps are `detail` and `Steps` in `loom-canvas/src/input.rs`.

<!-- Spec first: agree on this before building. Keep it true as the code is
     built. See README.md in this folder. -->

## Goal

"I have 37 modules on the canvas. I want to step back and see how the sound flows, without the knobs. Then I want to go back in to the one module I was thinking about."

"I use a screen reader. I want to hear the patch in large steps first, and the ports and knobs only when I need them. When I talk with the person beside me, who sees the canvas, I want us to mean the same thing."

**Everyone works at the same levels of abstraction, by sight or by ear.** This is the main goal, and it decides between two designs when the rest is equal (Brylie, 2026-12-16).

A canvas that only drops detail does not give this. Its tiles keep their full size, so they become large empty boxes, and most of the patch is still off screen.

## Words

| Word | Meaning |
|---|---|
| **Tiles view** | The canvas at 68% zoom and closer: modules as tiles |
| **Icons view** | The canvas farther out: modules as icons, in the tightened layout |
| **Tightened layout** | The player's layout with its empty room taken out (rules 1 to 4) |
| **Anchor** | The module that stays where it is on screen while the view changes |

## Behaviour

### The levels

| Level | What is seen | What is said, for example |
|---|---|---|
| Patch | The whole patch in icons view | "Drifting Bed. 37 modules, 43 cables." |
| Modules | One icon | "Arpeggiator. From Chord. To Sine, Envelope 18." |
| Connections | A tile in the Reduced step | "Pitch from Chord. Gate from Chord. Pitch to Sine Pitch." |
| Controls | A tile in the Full step | The control's own name, role, and value |

These are the [outline's levels](canvas-accessibility.md#2-levels-of-detail), in the same words, from the same patch map. A level between Patch and Modules, for a named part of a patch, waits for groups (FR-CANVAS-07).

### Changing the view

| Action | Result |
|---|---|
| Zoom out past 68% (wheel, pinch, or Cmd+-, Ctrl+-) | Icons view |
| Zoom in past 110% in icons view | Tiles view at 75%, with the anchor in place |
| F or Home | Fits the patch, as now. If it does not fit at 68%, it is shown in icons view |
| Cmd+0 (Ctrl+0) | Tiles view at 100%, about the anchor |
| Enter or a double-click on an icon | Tiles view, with that module focused and in view |

### In icons view

| Action | Result |
|---|---|
| Click an icon | Selects the module. The inspector shows it, as for a tile |
| Arrow keys | Move the focus to the nearest module on that side. They stop at the edge |
| Tab, and `[` and `]` | As in tiles view: reading order, and following a cable |
| Drag anywhere | Pans. An icon can not be moved |
| Delete, copy, undo, and redo | As in tiles view |
| Paste, or add a module | Goes to tiles view first, where the new tile is placed |

## Rules

### The layout

1. **It is the player's layout, tightened.** A module whose left edge is left of another's is never right of it in icons view, and one whose top edge is above another's is never below it. They may come to share a column or a row. *Why:* the player placed the modules, and finds them by that place. The [library picture](patch-library.md#the-picture) sorts by signal flow instead, because its reader has never seen the canvas.
2. **Columns first, then rows.** Modules are taken by their left edge. Each goes in the first column that keeps rule 1 and is at least one column right of every module already placed that shares some height with it on the canvas, or that has a cable or a modulation to or from it. Rows follow in the same way, by top edge, among modules in the same column. *Why:* modules that sit side by side stay side by side, and a cable is never hidden between two icons of one column.
3. **Equal places go by module ID.** Two modules at the same place take two rows, the lower ID first. *Why:* the same patch always gives the same picture, and no icon covers another.
4. **It is never saved.** It is worked out from the tiles' places, when one of them, or a cable, changes. *Why:* two sets of places would drift apart.
5. **Sizes are the `picture` tokens** of the library picture: the square, the icon, the radius, the lines, and 11 px names. A column is `picture.square` plus `picture.column_gap`, and a row is `picture.row`. No name is left out at 100%. *Why:* a player who knows the pictures on the site can read this view at once.
6. **One line for each pair of connected modules,** coloured by signal type and thicker for stereo. Modulation is dashed, and dotted when it is off.
7. **Every line is a calm curve,** as a cable makes, from the right edge of the source to the left edge of the target. It leaves and arrives level, has no corners, and stays between the heights of its two ends when nothing is in the way. The library picture draws its lines in the same way. *Why:* this view is for how the sound flows, and a curve is easy to follow with the eye. One that swings out draws the eye to itself (Brylie, 2026-12-16).
8. **A line goes closely round the icons it passes.** It goes through the nearest free places between the icons and their names, by the way that climbs and falls least, in one flowing curve. It leaves the heights between its ends by at most one row, unless a column is shut that far. A line that goes back runs close under the two icons it joins. *Why:* a line that goes behind an icon looks connected to it. A line that goes round also shows a cable that skips over its neighbour, which a straight line hides.
9. **Lines count when a patch is fitted to the screen,** as one can pass above the top row or below the last.

### The change

10. **The change is one move of 280 ms and not a blend tied to the wheel.** The canvas never rests between the two views. *Why:* a half-shrunk tile can be neither read nor used.
11. **The two edges are apart:** 68.2% on the way out, the edge of the Reduced step, and 75% on the way in. *Why:* with one edge, a small movement of the fingers would switch the view back and forth.
12. **The anchor stays in place.** It is the module under the pointer, or the nearest one. From the keyboard, it is the focused module, then the selected one, then the one nearest the middle. If the whole patch fits in icons view, the patch then slides only as far as it must to be in view.
13. **Reduced motion changes the view at once,** with no movement. *Why:* large movement on screen makes some people ill (WCAG 2.2, SC 2.3.3).
14. **It reads the patch and never writes to it.** A change of view is no undo step and does not mark the patch as changed.

### Focus and screen readers

15. **Focus stays on the same module.** When a control or a port has the focus on the way out, the module's icon takes it. On the way back it returns to that control or port, if the focus has not moved. *Why:* focus is never on something that is not drawn.
16. **The change is said once,** politely: the view, then the focused module at its new level. "Icons. Arpeggiator. From Chord. To Sine, Envelope 18." With nothing focused, it says the patch level. *Why:* the arrow keys do different things in the two views, so the player must know which one they are in.
17. **Arrow keys walk between icons, and move tiles in tiles view.** *Why:* an icon has no place of its own that could be moved, and a grid of things is walked with the arrow keys (WAI-ARIA APG, Grid pattern).
18. **The outline stays as it is.** It gives the order of the signal, and icons view gives the place. Both read the patch map, so they never disagree.

### What icons view does not do

19. **No cable is made or removed in icons view.** *Why:* one line stands for every cable between two modules, so the picture can not say which port is meant.
20. **The small map is hidden in icons view when it is set to Auto and the whole patch fits.** *Why:* it would show the same thing twice.

## What was measured

The rules above, run on 28 library patches. The others have a sub-patch or no saved places, which the trial script did not read.

| | Tiles at 68% | Icons at 100% |
|---|---|---|
| Patches that fit whole on a canvas of 1,280 by 720 px | 4 of 28 | 27 of 28 |
| Drifting Bed, 37 modules | 2,015 by 1,564 px | 1,104 by 480 px |

The one that does not fit is the benchmark of 97 modules, at 1,564 by 864 px. It fits at 79%.

## Acceptance criteria

- [ ] For every library patch, the tightened layout keeps rule 1 for each pair of modules, and no two icons are in one place.
- [ ] Every line leaves and arrives level and has no corner. In the library patches, none goes behind an icon or its name, and none goes more than one row outside the heights of its ends, unless a column is shut that far.
- [ ] The same patch gives the same layout each time, and a change of view leaves the patch file and the undo history as they were.
- [ ] Zooming out at 68.2% and in at 75% changes the view once each; moving between them changes nothing.
- [ ] The anchor's centre moves by less than 1 px through the change, when the patch does not need to slide.
- [ ] With reduced motion, the first frame after the change is the final one.
- [ ] A focused knob gives its focus to the icon on the way out, and has it again on the way in.
- [ ] The change is announced once, in the words of rule 16.
- [ ] Every action in the two tables works with the keyboard alone, with no F-key, Page Up, Page Down, Home, End, or number pad.
- [ ] The change holds the canvas's frame budget with the 97-module patch.
- [ ] A player who uses a screen reader can find a named module, say what feeds it, and reach its first knob. (manual)

## Out of scope

- Making, moving, or removing cables in icons view.
- Moving modules in icons view.
- A level for named parts of a patch. It needs groups (FR-CANVAS-07).
- Live marks on icons, such as a light on a module that sounds.

## Open points

1. **Gaps that mean something.** Tightening closes the space a player leaves between two parts of a patch. Leaning: keep half an empty row or column where the gap on the canvas is wider than a tile, and compare the two on real patches.
2. **Comments and groups** need a form at this size. Leaning: a labelled field behind the icons of a group, decided with FR-CANVAS-07.
3. **Very large patches.** At what size do names go? Leaning: at 11 px no more names are drawn, as in the library picture, and an icon's name shows on hover and focus.
