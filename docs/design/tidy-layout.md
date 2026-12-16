# Tidy Layout Specification

One command takes the extra space out of a patch and keeps the order the player gave it, so there is less to pan across.

- **Kind:** living specification.
- **Status:** Draft. Do not build from it yet.
- **Decision behind it:** None (builds on [ADR-0010](../adr/0010-own-patch-canvas.md): the canvas is free-form, and places belong to the player).
- **Use case and requirements:** FR-CANVAS-01, FR-CANVAS-04, FR-CANVAS-06, FR-CANVAS-09.
- **Prior art:** one-dimensional compaction, as used in graph drawing and circuit layout: keep the order on one axis, close the gaps, then do the same on the other axis.
- **Issues:** None yet.
- **Code:** None yet.

<!-- Spec first: agree on this before building. Keep it true as the code is
     built. See README.md in this folder. -->

## Goal

Many patches have gaps that are too big, and that makes it hard to pan around in them. The player wants the modules closer together, and still wants to know where everything is (Brylie, 2026-12-16, through the navigator).

## Words

| Word | Meaning |
|---|---|
| **Tighten** | Take out extra space by the rules below. The method |
| **Tidy layout** | The command that tightens the tiles of a patch |
| **Free space** | The space between two modules that are side by side, or one above the other, with no module between them |
| **Stand apart** | Two modules stand apart when the free space between them is at least twice the usual free space of the level, and at least twice the normal gap. The usual one is the middle value when all are sorted by size, taken for each axis on its own |

## Behaviour

| Action | Result |
|---|---|
| **Tidy layout** with two or more modules selected | Tightens the selected modules. The others do not move |
| **Tidy layout** with nothing selected, or one module | Tightens the whole level on screen. Levels inside sub-patches are left as they are |
| Nothing can move | Nothing changes, there is no undo step, and the status line says "The layout is already tidy" |

The command is in the [canvas context menu](panels.md#canvas-context-menu) of a selection of several tiles, and it has a key (open point 1). Empty canvas has no menu, so for a whole level a player uses the key, or selects all with Cmd+A (Ctrl+A) and then opens the menu.

## Rules

### The method

1. **The player's order is kept.** A module whose left edge is left of another's is never right of it afterwards, and one whose top edge is above another's is never below it. Edges that were level stay level. *Why:* a player finds a module by its place among the others.
2. **Columns first, then rows.** Modules are taken by their left edge. Each goes as far left as it can, with a gap to every module before it that shares some height with it, or that has a cable or a modulation to or from it. Rows follow in the same way, by top edge, among modules that now share some width. *Why:* a module and the one it feeds stay side by side, so the flow still reads from left to right.
3. **Gaps are small, and the same everywhere:** 60 units between columns and 30 between rows, `tile::COLUMN_GAP` and `tile::ROW_GAP`. *Why:* [automatic placement](auto-placement.md) uses the same two, so a tidied patch and a new one look alike.
4. **Modules that stand apart keep a gap twice as large.** *Why:* the space is how the player shows where one part ends and the next begins.
5. **A gap never grows.** Where the player's own gap is smaller, it stays. *Why:* a command that takes out space must not make a patch larger.
6. **Every place is on the grid,** and no two modules overlap that did not overlap before. One exception: in a selection, a module whose edge is level with that of a module that does not move keeps that edge, on the grid or not (rules 1 and 12).
7. **It repeats until nothing moves.** *Why:* closing one gap can make another one look like a gap between parts. Using the command a second time then changes nothing.

### The command

8. **It never runs by itself,** not on load, on save, or after a paste. *Why:* places belong to the player.
9. **It is one undo step,** named "tidy layout". A drag or a held arrow key ends first, as for [undo](undo.md#commands).
10. **The player does not lose their place.** The focused module stays where it is on screen. With none focused, it is the selected one nearest the middle, then the one nearest the middle. The zoom does not change. The tiles move there in 280 ms, or at once with reduced motion. *Why:* the eye can follow a tile that moves, and can not follow a picture that jumps.
11. **Selection and focus stay as they were.**
12. **In a selection, the others are fixed.** The selected modules keep their order with them too, and never cover one.
13. **[Icons view](zoom-to-icons.md) does not offer it.** The command is shown dimmed there. *Why:* that view already closes the gaps, so the player would not see what changed in their patch.

### Comments and groups

Neither exists yet (FR-CANVAS-07, [#512](https://github.com/brylie/LoomDSP/issues/512)). When they do:

14. **A group is tightened inside first, and then moves as one tile** with its border and its title. Nothing enters or leaves it.
15. **A comment is a tile with no cables.** It keeps its size, its order, and its place among its neighbours.

### What a screen reader user hears

16. **The result is said once,** politely, and shown in the status line: "Tidied 16 modules. The patch is now 2,355 wide and 1,320 high. It was 4,005 by 2,375." For a selection it says "Tidied 5 selected modules." Undo says "Undo: tidy layout". *Why:* the result of a command is a status message (WCAG 2.2, SC 4.1.3).
17. **The outline does not change,** as it gives the order of the signal and not the place. Reading order on the canvas can change only between modules that now share a row or a column.

## One method for both views

[Icons view](zoom-to-icons.md#the-layout) tightens by the same method. It differs in three ways:

| | Tidy layout | Icons view |
|---|---|---|
| Size of a module | Its tile | A square of 52 px |
| Gap, and gap between parts | 60 and 120 across, 30 and 60 down | 40 and 80 across, 44 and 88 down |
| Result | Saved in the patch, one undo step | Never saved |

Rule 5 does not hold in icons view, where every gap has one of the two sizes. Rule 7 is not needed there.

A player who tidies a patch does not need to learn a new icons view: the order is the same before and after.

## The included patches

They are our own files, so they can be tidied first and on their own, before the command exists. Measured on all 63 patches and their 43 sub-patch levels with the real tile sizes. "Empty" is the part of the smallest box round all the tiles that no tile covers.

| | Now | Tidied |
|---|---|---|
| Empty, the middle patch of 63 | 78% | 65% |
| Patches that fit whole on a canvas of 1,280 by 720 px at 82% zoom, where a patch opens | 8 of 63 | 25 of 63 |
| The same, at 68% zoom | 31 of 63 | 40 of 63 |
| Area of all levels together | 2.0 | 1 |

No patch gets larger, and 4 do not change. The ones with the most to gain:

| Patch, or sub-patch | Empty now | Size now | Size tidied | Smaller by |
|---|---|---|---|---|
| The drum voice sub-patch, in Broken Beat, Drum Voice, and Mandelbrot Kit | 91% | 4,485 x 1,455 | 2,385 x 780 | 3.5 times |
| Shepard Drift | 90% | 3,045 x 1,775 | 1,695 x 1,095 | 2.9 times |
| Polymeter | 89% | 4,005 x 2,375 | 2,355 x 1,320 | 3.1 times |
| Crushed Drums | 89% | 3,525 x 2,375 | 1,920 x 1,755 | 2.5 times |
| Chaos Groove | 89% | 4,965 x 2,255 | 3,105 x 1,755 | 2.1 times |
| Large polysynth | 89% | 6,570 x 5,175 | 4,365 x 3,150 | 2.5 times |
| Mandelbrot Kit | 88% | 3,525 x 1,975 | 2,190 x 1,260 | 2.5 times |
| Drawn Lead | 88% | 4,485 x 1,775 | 2,925 x 1,185 | 2.3 times |
| Lorenz Pad | 88% | 4,965 x 1,775 | 3,150 x 1,410 | 2.0 times |
| Panned Drums | 88% | 3,045 x 2,375 | 1,695 x 1,755 | 2.4 times |
| Euclidean Rings | 87% | 3,045 x 2,755 | 1,890 x 1,575 | 2.8 times |
| Pendulum Bells | 86% | 3,045 x 1,875 | 1,980 x 1,290 | 2.2 times |

Drifting Bed and Listening Voices are close to tight already, at 1.1 and 1.3 times.

In 17 patches, 169 modules are off the grid, because their files were written by hand in steps of 100 units. Tidying puts them on the grid.

**What it costs.** Where modules are closer, a few more cables pass behind a tile: an estimate with a simple curve gives 19% of connected pairs, from 15% now. Cables that leave one tall module for several rows run steeply in a gap of 60 units.

## Re-arranging by the flow

A second command could forget the player's places and place every module by the signal, as [automatic placement](auto-placement.md) does. It is not worth having: on the 63 patches the result is larger than Tidy layout's in 41 and smaller in 5, it makes 5 patches larger than they are now, and the player has to learn their patch again. It does not help the cables either: 18% of connected pairs pass behind a tile, against 19%. It does give a smaller result for Crushed Drums, Panned Drums, and Pendulum Bells, so those three can be placed by the flow when the included patches are tidied.

## Acceptance criteria

- [ ] For every included patch and every level, rules 1, 5, and 6 hold for each pair of modules, and a second use changes nothing.
- [ ] For many random selections in every level, the modules that are not selected do not move, the order with them is kept, and nothing overlaps.
- [ ] Two parts that stand apart have a gap twice as large as the modules inside them.
- [ ] One undo puts every module back where it was, with the same selection.
- [ ] The focused module's place on screen moves by less than 1 px.
- [ ] With reduced motion, the first frame after the command is the final one.
- [ ] The command works with the keyboard alone, with no F-key, Page Up, Page Down, Home, End, or number pad, and its result is said once.
- [ ] A patch with nothing to tighten gets no undo step and is not marked as changed.
- [ ] A player finds a module they know in a tidied patch as fast as before. (manual)

## Out of scope

- Lining up or spreading out modules on the canvas.
- Choosing the size of the gaps.
- Tidying while the player works.
- Changing how cables are drawn.

## Open points

1. **The key.** Leaning: T, a single letter on the canvas, as A, F, O, and M are. The app's code gives it no other use today.
2. **The included patches first?** Leaning: yes, in a change of its own, with a look at each picture.
3. **Room for many cables.** Leaning: keep 60 units, and try a wider gap beside a module that feeds four rows or more.
