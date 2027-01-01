# Insert on a Cable Specification

Drop a module on a cable, and it is wired into the signal path.

- **Kind:** living specification.
- **Status:** Draft. Nothing is built, and the choices marked **Choice** wait for Brylie.
- **Decision behind it:** None. It uses the port marks of [Join](join.md#how-ports-are-matched).
- **Use case and requirements:** FR-CANVAS-08 (insert onto a cable), FR-CANVAS-06 (keyboard) in the [requirements](../product/requirements.md).
- **Issue:** [#835](https://github.com/brylie/Kudelma/issues/835).

## Goal

> "I drag a filter onto the cable between my oscillator and my amplifier. I see what I will get, I let go, and the sound goes through the filter."

The source goes into the module, and the module goes into the old destination. The source's other cables stay as they are.

## While a tile is dragged

1. **A tile is on a cable** when the cable runs under it, at least one grid step inside its edge. Only a part of the cable that can be seen counts, so a cable behind another tile does not. Of several cables that fit, the one nearest to the pointer wins. (**Choice 2**) *Why the tile and not the pointer:* the player puts the module on the cable, and should not have to aim with one point of it. *Why one step:* a tile that only touches a cable is beside it.
2. **The preview shows the result:** dashed cables from the source to the module and from the module to the destination, in the cable's own colour, as Join draws them. The cable that goes is faint. A dashed ring is round each port that gets a new cable. Nothing changes in the sound until the tile is let go.
3. **Only a tile with free ports.** The ports that would be used, on both sides, have no cable. Cables in its other ports do not matter. *Why:* a player who tidies a patch moves tiles that are wired, often across cables. Such a move must never change the sound.
4. **The cable wins over the magnet.** While a tile is on a cable that fits, Join's cables do not show, and no Join button comes after. Off the cable, the magnet is as before. *Why:* one drag offers one thing, and the cable under the tile is the nearer one.
5. **A drag of several tiles** offers nothing, as with the magnet.
6. **Where nothing fits, nothing shows and nothing is said.** The drop is a plain move.
7. **Not below 54% zoom,** where the names of the ports cannot be read, as for Join.

## Letting go

8. **It is wired at once,** with no button. (**Choice 1**) *Why this differs from Join:* Join offers cables because two tiles are near, and near is not yet a wish. A cable is a target that the player puts the tile on, and the preview has shown the result.
9. **The tile lands by the rule of every drop:** where it is, or on the nearest free place ([free places](free-places.md#dragging)). No other tile moves, so where the cable is short the tile may land above or below it. The preview's cables go to the landing.
10. **One undo step** holds the move and the cables. Undo puts the tile back where the drag began and the old cable in its place.
11. **Escape during the drag** puts the tile back, as for every drag. The cable and the history are as they were.
12. **One swap of the graph.** The engine goes from the old graph to the finished one, and never plays one with the path open. The changed inputs fade over 5 ms, and gates and phases switch ([changing a running patch](live-patching.md#rules), rule 9).
13. The cable is looked at again at the release. If it has changed or gone, the drop is a plain move.

## Which ports

The ends of the cable stay what they are: a cable from Band-pass stays on Band-pass, and one into In 3 of a Mixer stays on In 3. So the marks choose only the ports of the module that goes between. The marks are Join's.

14. **Sound:** the main sound input and the main sound output. A Multimode Filter uses In and Low-pass. A Mixer uses its first free input. A module with no main port on one side, such as a Crossover, is not offered.
15. **Notes:** the parts of the note that run between the same two tiles go through the module together, where it both takes and sends them. All of them show in the preview. An Arpeggiator on any one of them takes Pitch, Gate, and Velocity, and a Glide takes only Pitch. Parts that the module does not pass stay direct. A module that passes both a pitch and a gate needs both there. (**Choice 3**) *Why:* Pitch through an Arpeggiator and Gate past it would play wrong notes.
16. **Control signals and phases:** two new marks, main control and main phase, in the same list as Join's. (**Choice 4**) They go on the modules that shape one signal: Slew, Clamp, Remap, Depth and Offset, Convert, and Sample and Hold, and Phase Shift, Phase Mirror, Phase Warp, and Phase Ratio. Join does not read them. *Why a list and not "the only port of its type":* an Envelope has one gate input and one gate output, End, and a gate that went through it would come out late.
17. **The module must take and send the kind of signal the cable's source sends.** A single gate cable that is no part of a note offers nothing.
18. **Loops.** Nothing is offered where a new cable would close a loop that is not there yet. A cable that is already in a feedback loop takes a module like any other. *Why:* a filter in a delay's feedback is a common wish.
19. **Stereo and voices** are as if the player had wired the module by hand. The tile adds no rule of its own.
20. **Sub-patches:** a sub-patch can be dropped on a cable, and a cable can end at one. A jack means what the port behind it means, as for Join.

## A new module

21. **Insert module…** is the first item in a cable's menu, and is in the list of a connected input that C opens. It opens the module browser for that cable. (**Choice 5**)
22. The browser then lists only modules that fit the cable, and its name is "Insert between Oscillator Out and Amplifier In". The cable stays lit.
23. Picking a module adds and wires it at once, in one undo step. It goes to the free place nearest to the point that was clicked, or to the middle of the cable when opened by keys.
24. Adding with A, a double-click, or the toolbar wires nothing, also over a cable. *Why:* the browser would hide the preview.

## By keys

25. **Shift+J,** with one tile selected, offers the cables it can go on, nearest first, with the preview of point 2. Right and Left choose, Enter inserts, and Escape leaves, as for J. The view pans the least that shows the choice. **"Insert on cable…"** in the tile's menu does the same. (**Choice 5**) *Why:* J with Shift is the same idea, and needs no fn.
26. The tile stays where it is. The arrow keys move it, and moving it by arrows across a cable wires nothing.

## Words

27. **On Shift+J and each arrow:** "Oscillator Out to Amplifier In, 1 of 3: through In and Low-pass".
28. **After inserting,** by pointer or keys, once: "Inserted Multimode Filter between Oscillator Out and Amplifier In". Nothing is said during a drag, as for the magnet.
29. **Shift+J with no cable that fits:** "No cable to insert on". Below 54%: "Zoom in to insert on a cable".

## Out of scope

- Dragging a row out of the module browser. It has no drag today.
- Inserting several tiles at once.
- Taking a module out of a path and closing the gap.
- Moving a module that is wired from one cable to another in one drag.
- Touch, until the window reads it.
