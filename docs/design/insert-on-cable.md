# Insert on a Cable Specification

Drop a module on a cable, and it is wired into the signal path.

- **Kind:** living specification.
- **Status:** Implemented ([#835](https://github.com/brylie/Kudelma/issues/835)).
- **Code:** which ports fit is `through_ports` in `join.rs` of `kudelma-core`, with no UI types. The cable under the tile, the preview, and the keys are `input/join/insert.rs` in `kudelma-canvas`. `join/insert.rs` in `kudelma-app` checks the fit, makes the cables as one edit, and says the words.
- **Decision behind it:** None. It uses the port marks of [Join](join.md#how-ports-are-matched).
- **Use case and requirements:** FR-CANVAS-08 (insert onto a cable), FR-CANVAS-06 (keyboard) in the [requirements](../product/requirements.md).
- **Issue:** [#835](https://github.com/brylie/Kudelma/issues/835).

## Goal

> "I drag a filter onto the cable between my oscillator and my amplifier. I see what I will get, I let go, and the sound goes through the filter."

The source goes into the module, and the module goes into the old destination. The source's other cables stay as they are.

## While a tile is dragged

1. **A tile is on a cable** when the cable runs under any part of it, its title bar and its edges too. Only a part of the cable that can be seen counts, so a cable behind another tile does not. Of several cables that fit, the one nearest to the pointer wins. *Why the tile and not the pointer:* the player puts the module on the cable, and should not have to aim with one point of it. *Why the title bar too:* that is where the player holds the tile, so it is what they aim at the cable.
2. **The preview shows the result:** dashed cables from the source to the module and from the module to the destination, in the cable's own colour, as Join draws them. The cable that goes is faint. A round dashed ring is round each port that gets a new cable. The dashed cables and the rings are drawn over the pictures and controls of the tiles. *Why:* the held tile often covers the cable and both of its ends, and the player must still see the path. Nothing changes in the sound until the tile is let go.
3. **Only a tile with free ports.** The ports that would be used, on both sides, have no cable, and the output drives no control. Cables in its other ports do not matter. *Why:* a player who tidies a patch moves tiles that are wired, often across cables. Such a move must never change the sound.
4. **The cable wins over the magnet.** While a tile is on a cable that fits, Join's cables do not show, and no Join button comes after. Off the cable, the magnet is as before. *Why:* one drag offers one thing, and the cable under the tile is the nearer one.
5. **A drag of several tiles** offers nothing, as with the magnet.
6. **Where nothing fits, nothing shows and nothing is said.** The drop is a plain move.
7. **At every zoom that shows tiles with their ports,** down to the edge of the far steps, 34% ([zoom](zoom.md)). Shift+J has the same limit. *Why this differs from Join,* which stops at 54%, where the names of the ports cannot be read: here the player has already chosen the cable, the preview shows the path, and the words of Shift+J name the ports.

## Letting go

8. **It is wired at once,** with no button. *Why this differs from Join:* Join offers cables because two tiles are near, and near is not yet a wish. A cable is a target that the player puts the tile on, and the preview has shown the result.
9. **The tile lands by the rule of every drop:** where it is, or on the nearest free place ([free places](free-places.md#dragging)). No other tile moves, so where the cable is short the tile may land above or below it. The preview's cables go to the landing.
10. **One undo step** holds the move and the cables. Undo puts the tile back where the drag began and the old cable in its place.
11. **Escape during the drag** puts the tile back, as for every drag. The cable and the history are as they were.
12. **One swap of the graph.** The engine goes from the old graph to the finished one, and never plays one with the path open. The changed inputs fade over 5 ms, and gates and phases switch ([changing a running patch](live-patching.md#rules), rule 9).
13. The cable is looked at again at the release. If it has changed or gone, the drop is a plain move.

## Which ports

The ends of the cable stay what they are: a cable from Band-pass stays on Band-pass, and one into In 3 of a Mixer stays on In 3. So the marks choose only the ports of the module that goes between. The marks are Join's.

14. **Sound:** the main sound input and the main sound output. A Multimode Filter uses In and Low-pass. A Mixer uses its first free input. A module with no main port on one side, such as a Crossover, is not offered.
15. **Notes:** the parts of the note that run between the same two tiles go through the module together, where it both takes and sends them. All of them show in the preview. An Arpeggiator on any one of them takes Pitch, Gate, and Velocity, and a Glide takes only Pitch. Parts that the module does not pass stay direct. A module that passes both a pitch and a gate needs both there. *Why:* Pitch through an Arpeggiator and Gate past it would play wrong notes.
16. **Control signals and phases:** two new marks, main control and main phase, in the same list as Join's. They go on the modules that shape one signal: Slew, Clamp, Remap, Depth and Offset, Convert, and Sample and Hold, and Phase Shift, Phase Mirror, Phase Warp, and Phase Ratio. Join does not read them. *Why a list and not "the only port of its type":* an Envelope has one gate input and one gate output, End, and a gate that went through it would come out late.
17. **The module must take and send the kind of signal the cable's source sends.** A single gate cable that is no part of a note offers nothing.
18. **Loops.** Nothing is offered where a new cable would close a loop that is not there yet. A cable that is already in a feedback loop takes a module like any other. *Why:* a filter in a delay's feedback is a common wish.
19. **Stereo and voices** are as if the player had wired the module by hand. The tile adds no rule of its own.
20. **Sub-patches:** a sub-patch can be dropped on a cable, and a cable can end at one. A jack means what the port behind it means, as for Join.

## A new module

21. **Insert module…** is the first item in a cable's menu, and is in the list of a connected input that C opens. It opens the module browser for that cable.
22. The browser then lists only modules that fit the cable. Built-ins, slots, and library items are not listed. Its name is "Insert between Oscillator Out and Amplifier In". The cable stays lit.
23. Picking a module adds and wires it at once, in one undo step. It goes to the free place nearest to the point that was clicked, or to the middle of the cable when opened by keys.
24. Adding with A, a double-click, or the toolbar wires nothing, also over a cable. *Why:* the browser would hide the preview.

## By keys

25. **Shift+J,** with one tile selected, offers the cables it can go on, nearest first, with the preview of point 2. Right and Left choose, Enter inserts, and Escape leaves, as for J. A button, "Insert", stands beside the tile, for the pointer and a screen reader. The view pans the least that shows the choice. **"Insert on cable…"** in the tile's menu does the same. *Why:* J with Shift is the same idea, and needs no fn.
26. The tile stays where it is. The arrow keys move it, and moving it by arrows across a cable wires nothing.

## Words

27. **On Shift+J and each arrow:** "Oscillator Out to Amplifier In, 1 of 3: through In and Low-pass".
28. **After inserting,** by pointer or keys, once: "Inserted Multimode Filter between Oscillator Out and Amplifier In". Nothing is said during a drag, as for the magnet.
29. **Shift+J with no cable that fits:** "No cable to insert on". In the far steps: "Zoom in to insert on a cable".

## Out of scope

- Dragging a row out of the module browser. It has no drag today.
- Built-ins, slots, and library items in the browser for a cable. They can be added first and then dropped on the cable.
- Inserting several tiles at once.
- Taking a module out of a path and closing the gap.
- Moving a module that is wired from one cable to another in one drag.
- Touch, until the window reads it.

## Acceptance criteria

The tests are in `crates/kudelma-app/src/join/insert/tests.rs`, unless a line says otherwise. They run through the headless window.

- [x] A filter dropped on the cable from an Oscillator to an Amplifier goes into it. The Oscillator's other cable stays. Both sides show before the drop, no Join button follows, and one undo takes back the move and the cables (`a_drop_on_a_cable_goes_into_it`).
- [x] The engine swaps its schedule once for the drop. The sound has no jump larger than the tone's own steps, and no gap (`a_drop_is_one_swap_with_no_jump`).
- [x] Escape during the drag leaves the cable, the tile, and the history as they were (`escape_leaves_the_cable_and_the_history`).
- [x] A module that does not fit only moves, with nothing shown or said (`a_module_that_does_not_fit_only_moves`). Several tiles go into nothing (`two_tiles_go_into_nothing`).
- [x] A module with a cable in the input or from the output that would be used is not rewired (`a_wired_module_is_left_alone`, and `a_wired_port_is_never_used` in `kudelma-core`).
- [x] A cable that changed during the drag stays as it is (`a_cable_that_went_is_not_made_again`).
- [x] A tile held by its title bar, with the pointer on the cable, goes into it: a long cable (`a_title_bar_on_a_long_cable_is_enough`), a short one (`a_title_bar_on_a_short_cable_is_enough`), and one between tiles that stand nearer than the held tile is wide (`a_tile_wider_than_the_gap_goes_in_by_its_title`).
- [x] Just above the edge of the far steps, a drag and Shift+J are offered (`a_drag_is_offered_at_every_zoom_that_shows_tiles`, `the_keys_are_offered_at_every_zoom_that_shows_tiles`). Below it nothing is offered, and Shift+J says so (`zoomed_out_nothing_goes_in`).
- [x] The parts of a note go through an Arpeggiator together, as one choice (`the_parts_of_a_note_go_through_together`).
- [x] The marks fit the modules that shape one signal, and no others (`a_cable_takes_the_modules_that_pass_its_signal`, `a_module_that_plays_notes_needs_the_pitch_and_the_gate` in `kudelma-modules`).
- [x] By keys alone: Shift+J, Right, Enter. Each choice has its words, the tile stays, and Escape leaves no step (`keys_choose_a_cable_and_insert`). The tile's menu does the same (`the_tile_menu_asks_too_and_nothing_is_said_plainly`).
- [x] The browser for a cable lists what fits, has the cable in its name, and adds and wires in one undo step, over no other tile (`the_browser_for_a_cable_adds_and_wires_in_one_step`). A cable that went gets no module (`a_cable_that_went_gets_no_module`).
- [x] The same by keys alone, from the list of the connected input (`keys_alone_add_a_module_into_a_cable`).
- [x] Of two cables under the tile, the one nearest to the pointer shows and takes it (`of_two_cables_the_nearest_to_the_pointer_wins`). A cable behind another tile takes nothing (`a_covered_cable_takes_nothing`), and nor does one that the tile has left when it is let go (`a_flick_past_the_cable_goes_into_nothing`).
- [x] A cable in a feedback loop takes a module, and no new loop is made (`only_a_new_loop_is_refused`).
- [x] The cable's menu has **Insert module…** first, and an output's menu does not have it (`a_cables_menu_has_the_item_first`).
- [x] Inside a sub-patch, a cable from a port takes a module, and undo brings it back (`a_cable_from_a_sub_patch_port_takes_a_module`).
