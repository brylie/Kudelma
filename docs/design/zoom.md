# Zoom Specification

Zoom changes how large the patch is on screen, and never where a module is. Close up, a tile is a working tile. Far out, it shows its icon and its name, and then its icon alone, in the same place. A screen reader goes through the same levels.

- **Kind:** living specification.
- **Status:** Agreed (Brylie, 2026-12-26).
- **Decision behind it:** None (builds on [ADR-0088](../adr/0088-each-module-has-an-icon-in-a-file-of-its-own.md), an icon for each module, and [ADR-0110](../adr/0110-a-choice-may-pick-a-modules-icon.md), an icon for each choice).
- **Use case and requirements:** FR-CANVAS-11, FR-CANVAS-13, NFR-UX-07.
- **Prior art:** semantic zoom, from information visualisation research: zooming out changes what is drawn, and not only its size. Online maps do it.
- **Issues:** None.
- **Code:** the steps are `Detail` and `Steps` in `kudelma-canvas/src/input.rs`, and `far.rs` there draws a far tile. `kudelma-app`'s `canvas/far.rs` moves the focus and says the change.

## Goal

"I zoom out a little to see more, and I can still work. I zoom in again, and I am back where I was."

"I step back to see how the whole patch flows. Every module is where I put it, and I can still tell which is which."

"I use a screen reader. I want to hear the patch in large steps first, and the ports and knobs only when I need them. When I talk with the person beside me, who sees the canvas, I want us to mean the same thing."

**Everyone works at the same levels of abstraction, by sight or by ear** (Brylie, 2026-12-16).

## Words

| Word | Meaning |
|---|---|
| **Working step** | The zooms at which a tile shows its parts |
| **Icon and name step** | Farther out: a tile shows its icon and its name |
| **Icon step** | Farthest out: a tile shows its icon alone |
| **Far steps** | The icon and name step and the icon step together |

These words are for this document. The app says "Tiles" for the working step and "Icons" for the far steps.

## Behaviour

| Step | Zoom | What a tile shows |
|---|---|---|
| Working | 34% (`canvas.far.tiles`) and closer | Everything. The face is whole from about 64%, and shows its main mark below ([level of detail](visual-system.md#level-of-detail)) |
| Icon and name | From 22% (`canvas.far.names`) to under 34% | Its icon and its name, its jacks, and its cables |
| Icon | Under 22% | Its icon, its jacks, and its cables. The name shows on hover and on focus |

### Zooming

1. **Zoom only zooms.** The wheel, a pinch, and the zoom keys change the size of the picture about one point: the pointer, or for the keys the point of [Zoom from the keyboard](visual-system.md#default-zoom). No module moves. The layout and the selection stay. *Why:* the player placed the modules, and finds them by that place.
2. **One step out and one step in give the same view,** to less than 1 px, across every edge. A step that would pass the farthest or the closest zoom does nothing. *Why:* a step that is cut short does not come back to the same zoom.
3. **Each edge is one zoom, the same on the way out and in.** The drawing changes at once, with no movement. *Why:* two edges stop flicker when a change is large. Here nothing moves, so there is nothing to stop.
4. **F and Home fit the patch, at any zoom. Pressed again, they go back** to the exact view from before, if the view has not moved since. *Why:* a player looks at the whole patch for a moment, and then wants the place they came from. A fit goes as far out as the patch needs, and never closer than the default zoom.
5. **Cmd+0 (Ctrl+0)** is 100%, at every step.
6. **A patch never opens farther out than the Reduced step's edge,** about 54% ([opening](panels.md#level-of-detail-68)). Only the player zooms farther. *Why:* a patch opens where its port labels can be read.

### What is drawn

7. **The parts of a tile leave together, at 34%.** *Why:* a knob with no name can not be used with trust, and a tile that loses one part at each step surprises the player each time.
8. **A module's name is at least 12 px on screen** (`canvas.far.name`) in the working step and the icon and name step. In a header that is too narrow for that, the header's icon leaves first, and then the name gets as small as it must to fit. In the icon and name step, a name that must stay on a small tile gets smaller too (rule 9). *Why:* the name is what a player looks for.
9. **A far tile keeps its place and its size.** The icon and the name stand together in the middle of the tile. The icon is up to 32 px (`canvas.far.icon`), and as small as it must be to fit in the tile. A name takes up to three lines. A name inside its tile keeps a margin of 3 px (`canvas.far.pad`) on each side. Where a tile is too narrow for its name, or too low for its name and an icon of 12 px (`canvas.far.icon_least`), the name stands under it, on a box in the canvas colour, so a cable behind it still lets it read. Where another tile has that place, the name takes the middle of its own tile: the icon leaves if the two have no room, and the name gets as small as it must to fit, down to 9 px (`canvas.far.name_least`). A name breaks at its spaces and after a hyphen. One that is still too long, or has more lines than its tile has room for, is cut with "…", and always keeps one line. The hover text and the screen reader have it whole. *Why:* a name on another module's tile names the wrong module, and the name is what a player looks for.
10. **All names leave together, at 22%.** *Why:* names left out one at a time look like modules with no name.
11. **A name in the far steps is the name alone, with no number.** It is "Amplifier", not "Amplifier 36". *Why:* the number is the module's ID in the patch, so it looks random to a reader. Two modules of one type are told apart by their place and their cables, which is what a player looks at from far away. The number is there again on working tiles, where a header has room for it, and a screen reader says it where the level has another module of the type (rule 22). The library pictures leave it out too ([patch library](patch-library.md#squares-names-and-lines)).
12. **The icon follows the module's choice,** such as an Oscillator's Shape, at once and however it was changed. It follows what is set, and not modulation of it. A module with no icon, such as an empty slot, shows its name alone.
13. **The focused tile is drawn like the others in the far steps,** with its ring and its name. Where the keys follow a port, its tile is the focused one there, since a port is no target of its own (rule 15). *Why:* a whole tile at 20% has text under 3 px. In the working step it draws in full ([level of detail](visual-system.md#level-of-detail)).

### What the player can do

14. **The gestures are the same at every zoom.** The wheel, a pinch, a right-drag, a left-drag, the menus, copy, paste, delete, undo, and adding a module do what they do on working tiles. A drag on a tile moves it, and a drag on empty canvas selects.
15. **A far tile is one target.** A press on it takes the tile, and not a jack or a control. *Why:* a port row is under 10 px there. The keys C and J still make and follow a cable.
16. **A right-click on a cable opens its menu at every zoom.** A tile wins over a cable under it. The app has no gesture that selects a cable, at any zoom.
17. **Enter or a double-click on a far tile goes to that module:** the working step at the default zoom, with the tile selected and in view. Enter also puts the focus on its first control. A module with no control keeps the focus on its tile.
18. **Tab and the arrows do the same at every zoom.** Tab goes to the next module, and the arrows move the selected ones.

### Focus and screen readers

19. **The levels are the zoom's steps, and both far steps are one level.** On working tiles a screen reader finds ports and controls. In the far steps each module is one item, and says what feeds it and what it feeds: "Arpeggiator. From Chord. To Oscillator, Envelope 18." These are the [outline's levels](canvas-accessibility.md#2-levels-of-detail), in the same words.
20. **The change is said once,** politely, at the 34% edge: "Icons" and the focused module on the way out, and "Tiles" and the focused module on the way in. With nothing focused, it says the patch.
21. **Focus stays on the same module.** When a control or a port has the focus, the tile takes it on the way out. On the way in the control or port has it again, if the focus has not moved. A button held down or a Keys key held on the way out is let go, as when the window loses focus, and a drag or an edit in progress ends. *Why:* focus is never on something that is not drawn, and nothing stays held behind a control that is not drawn.
22. **A screen reader hears the module's whole name,** the one its tile, the outline, and the inspector use, with its number only where the level has another module of its type ([canvas accessibility](canvas-accessibility.md), rule 4). Where a choice picks the icon, the hover text and the screen reader say the choice in brackets after the name: "Oscillator 18 (Saw)". While modulation holds another choice, both say it too: "Oscillator (Saw, now Sine)". The live word is held for at least 250 ms, so it can be read. *Why:* the icon shows the shape, and the name drawn is the start of the name heard (WCAG 2.2, SC 2.5.3, Label in Name).
23. **The outline does not change with the zoom.** It is the way to walk the whole patch without the picture.

### A panel that is edited

24. **An edited panel has no far steps.** Below the Reduced step's edge it shows its header and its jacks ([level of detail](visual-system.md#level-of-detail)). *Why:* it has one tile, so there is no patch to look at from far away.

## Acceptance criteria

- [x] From the default zoom, ten steps out and ten in, which cross both edges, give the same view, to less than 1 px, with the pointer in any place (`ten_steps_out_and_in_give_the_same_view`).
- [x] No zoom changes a module's place in the patch, the undo history, or the file (`zooming_out_says_so_once`).
- [x] The parts change once at 34% and once at 22%, at the same zoom in both directions (`ten_steps_out_and_in_give_the_same_view`, `an_edited_panel_has_no_far_steps`, `a_far_name_stands_in_or_under_its_tile`).
- [x] In the library patches, at most 1 name in 100 meets another name or tile at 22%. The test prints the number (`library_names_keep_clear_of_each_other`).
- [x] F, then F, gives the view from before F (`f_goes_back_to_the_view_before`).
- [x] Every gesture in rule 14 is tested in all three steps, a right-drag included (`gestures_are_the_same_at_every_step`, `edits_are_the_same_at_every_step`).
- [x] A focused knob gets its focus back after a trip out and in (`a_focused_knob_gives_its_focus_to_the_tile`).
- [x] A right-click on a cable opens its menu in the far steps, and a tile over it takes the press (`a_cable_has_its_menu_at_every_step`).
- [x] The change is said once, in the words of rule 20 (`zooming_out_says_so_once`).
- [x] A new Shape changes the icon at once, and the hover text and a screen reader say it (`a_new_shape_swaps_the_icon_alone`, `the_shape_is_said`).
- [x] An edited panel shows its header and jacks at every zoom below the Reduced step (`an_edited_panel_has_no_far_steps`).
- [x] Working tiles at 36% hold the same frame rate as at 54% with the 97-module patch, still and moving (measured, release build). They may use more of the CPU, since more tiles are in view.

## Out of scope

- Selecting and deleting a cable with the pointer. No step has it yet ([a selected cable](visual-system.md#selection-and-focus)), and when it comes it is the same at every zoom.
- Groups and comments at these sizes. They are decided with FR-CANVAS-07.
- Live marks on icons, such as a light on a module that sounds.
- A picture of the patch with a layout of its own.
