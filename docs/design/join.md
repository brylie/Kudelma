# Join Specification

Connect two modules with one click: the canvas shows the cables they could have, and Join makes them.

- **Kind:** living specification.
- **Status:** Agreed and Implemented. The magnet's range, its fade, and its button's place were settled with a trial build (Brylie, 2026-12-27).
- **Decision behind it:** None. The marks follow [ADR-0013](../adr/0013-modules-carry-their-own-panel.md): the code of a module says how the module is used, and the canvas only reads it.
- **Use case and requirements:** FR-CANVAS-02 (connect ports) and FR-CANVAS-06 (keyboard) in the [requirements](../product/requirements.md).
- **Issues:** None.
- **Code:** the marks and the choice of cables are `join.rs` in `kudelma-core`, with no UI types. The gap, the button, and the keys are `input/join.rs` in `kudelma-canvas`, and the magnet is `input/join/magnet.rs`. `join.rs` in `kudelma-app` reads the jacks of sub-patches, makes the cables, and says the words.

## Goal

> "I put an Arpeggiator beside a Chord Sequencer and point between them. I see the cables I could have, and one click makes them."

**The suggestion** is the same however it is opened: the cables that would be made, dashed and in their own colours, and one button, **Join**. Nothing is wired without the button or Enter. It makes all the cables as one undo step and one swap of the graph, and moves no tile. It joins two modules, or one module with a neighbour on each side.

## What opens it

1. **The magnet.** A tile that is dragged reaches for its neighbours, and Join shows when it is let go. A click that selects a tile does the same ([The magnet](#the-magnet)).
2. **The gap.** The pointer rests for 500 ms, the hover text's delay, between a tile and the next tile to its right. The two are at most 6 grid units apart, and the pointer is at a height that both share. No tile stands between them.
3. **J,** with a tile selected: both sides at once, if the magnet finds a neighbour on each. Then the nearest module that fits, at any distance and on either side. Right goes to the next nearest and Left to the one before, and they go round at the ends. Enter joins. Escape leaves, with the tile still selected. Any other key closes the suggestion and does what it always does. If the other tile is out of view, the view pans the least distance that shows it. With two tiles selected, it is the cables between those two. With more than two, or with nothing that fits, the status line says "Nothing to join". *Why J:* it is free, it is the first letter of the word, and it needs no fn.
4. **"Join…"** in a tile's context menu does what J does, for that tile, or for the selected tiles when it is one of them.

**The signal goes from left to right,** whatever opened the suggestion: the tile more to the left sends, and of two at the same place the higher one. *Why:* a patch reads from left to right, and the gap and J then never offer two different things for one pair.

## When it is offered

5. **One set at a time:**
   - **Notes:** Pitch, Gate, and Velocity, and Pressure and Timbre where both sides use them. Only the parts that both sides have: a Chord Sequencer sends no Velocity. An Envelope takes Gate, and an Oscillator takes Pitch.
   - **Sound:** the main audio output into the main audio input. A Mixer takes it in its first free input.
6. **Only into free inputs.** If one input of the set has a cable, nothing is offered, and no cable is ever replaced. *Why all or nothing:* half a set is Pitch from one module and Gate from another.
7. **An output may have cables already.** The new ones are added.
8. **Notes come before sound.** Sound is offered only where the two tiles share no part of a note. Where they share one and an input of the set is taken, nothing is offered, and not sound instead.
9. **Not** for a join that would close a loop, also when only the two sides together would. Then the nearer side is offered alone. Not where a port's name is smaller than 7.5 px on screen, which is 54% zoom. There the gap offers nothing, and J says "Zoom in to join modules". The size is a token of its own, `canvas.join.names`. *Why:* nobody should make cables that they cannot see named.

## The magnet

> "I bring a module near two others and see the cables on both sides. I let go, and the button is right above my pointer."

10. **While one tile is dragged,** the dashed cables show by themselves, with no wait, to the nearest neighbour that fits on each side. There is no button yet. A drag of several tiles shows none.
11. **The range** is 200 units between the tiles, which is five squares of the canvas's dots, and 200 units up or down between the ports that would be joined, for the pair of them that is most level. It is measured in canvas units, so it is the same number of squares at every zoom. The numbers are tokens, `canvas.join.magnet` and, for point 13, `canvas.join.magnet_near` and `canvas.join.faint`. *Why so wide:* a patch needs room to breathe, and a player should not have to aim.
12. **The nearest that fits wins** on each side. A tile between the two ports blocks the offer, also one that MIDI makes larger during the drag. The tile that is dragged counts as standing where it will land ([free places](free-places.md#dragging)).
13. **The cables are faint at the edge of the range** and full from 100 units on, so the player feels a neighbour come near. With reduced motion they show in full or not at all.
14. **On letting go,** Join shows at once. One press makes the cables of both sides.
15. **The button stands just above the tile,** centred on the pointer, so the hand hardly moves. With no free room there it goes under the header, clear of ports and controls, and else under the tile. At the edge of the view it moves inside, and looks for free room there. It is never under the pointer. *Why:* a double-click would join by accident.
16. **It goes away** on Escape, on a press or a key that is not its own, and when the wheel scrolls a step grid. A wheel that pans or zooms the canvas leaves it, down to 54% zoom. It does not come back until the tile is moved or clicked again. *Why:* a selected tile must not carry a button all the time. Enter alone does what it always does on a tile, and does not join. J opens the same offer for the keys.
17. **A click on a control** offers nothing, and neither does a pointer that only passes over a tile.

## In the gap

18. **No sign at rest,** and none in the gap while a button is held, while the view pans or zooms, or while the wheel turns. The delay starts again after each. So nothing flashes when the pointer crosses a gap.
19. **Presses do not change.** Only a press on Join joins, so cables and jacks in the gap are taken as without this feature. For the pointer at rest, a cable, a jack's own shape, and a port's row inside its tile come first. Everywhere else between the tiles, the suggestion shows and not a port's hover text. *Why:* a jack takes presses 14 units round its middle, so in a gap of 20 units every point at the height of a port belongs to a port. Without this rule the player who points between two jacks sees a port's name and no suggestion. The row inside the tile still shows the name.
20. **Two tiles on one side:** the height of the pointer chooses.
21. **The gap is at least 24 px wide on screen** for the pointer at rest. Where it is narrower, it reaches over the edges of both tiles by the same amount, but never over a port's row or a control. *Why:* one grid step is 16 px at the opening zoom.
22. **The button** is 26 px high and 58 px wide on screen at every zoom. It is centred on the gap, under the lowest dashed cable. In a gap narrower than the button it stands one row lower, so it covers no jack of the row just below the cables. It stays where it first showed. The suggestion stays until the pointer is more than 20 px outside the gap and the button, so a hand that drifts on its way does not lose it. Escape closes it. No hover text shows while the suggestion does, since it would cover the cables.

## Words

23. **The button's name** is "Join Chord Sequencer to Arpeggiator: Pitch, Gate". Its text is "Join". A screen reader finds the button on the canvas while it shows, and its press joins.
24. **Spoken on J and each arrow:** "Arpeggiator, 1 of 2: Pitch, Gate". For both sides it is "Both sides, 1 of 3:" and then the words of each side, with "; " between them. **After a drop or a click:** "Press J to join Chord Sequencer to Arpeggiator: Pitch, Gate", said once and not during the drag. **After joining:** "Joined Chord Sequencer to Arpeggiator: Pitch, Gate".

## How ports are matched

A module says what its ports are for: note pitch, note gate, note velocity, note pressure, note timbre, or main sound. Only modules with such ports do, each in one line of a list beside the descriptors (`crates/kudelma-modules/src/joins.rs`). The registry reads the list once and refuses a mark on a port that is not there, or on a port with the wrong signal. Names are not compared, with one exception for sub-patches, below.

- A module with one audio output, or one audio input, needs no mark: that port is the main one.
- Two more marks, main control and main phase, say how a module passes one signal on. Join does not read them: they are for [inserting on a cable](insert-on-cable.md#which-ports).
- Several inputs can carry the same mark. They are filled in order, as on Mixer and Note Join.
- A jack of a sub-patch means what the port behind it means.
- Where that port has no mark, the Voice role's names count, on each side by itself. A sub-patch with both a `pitch` and a `gate` input takes notes, and one with both as outputs sends them, as Scale melody does. On that side its `pitch`, `gate`, and `velocity` jacks mean those parts. This is the one place where a name is compared. The name counts only when the jack's signal fits it. A jack shown as modulation can carry any number, so it fits. *Why:* inside a Synth voice, Pitch goes to an Add and Velocity to an Amplifier, and nothing else says what the jacks are for. *Why both names:* an effect with a `pitch` input alone uses it to follow a note, and does not play one.

## Acceptance criteria

- [x] Chord Sequencer, Arpeggiator, Voice Assigner in a row: two clicks on Join make five cables, and each click is one undo step (`two_clicks_wire_three_modules_in_a_row`).
- [x] The dashed cables are the cables made, and nothing is made without Join or Enter (`two_clicks_wire_three_modules_in_a_row`, `only_a_press_on_join_joins`).
- [x] The gap, J, and the menu offer the same cables for the same two tiles (`every_way_in_offers_the_same_cables`).
- [x] No suggestion shows at 7 units apart, with a tile between, with a cable in one input of the set, during a drag, or during a pan (`a_far_or_filled_gap_offers_nothing`, `a_tile_between_hides_the_gap`, `a_taken_input_offers_nothing`, `a_drag_or_a_pan_shows_nothing`).
- [x] A cable in the gap and a jack beside it come before the suggestion, and a jack still starts a cable (`a_cable_in_the_gap_comes_first`, `only_a_press_on_join_joins`).
- [x] Zoomed out so far that the names cannot be read, nothing is offered, and J says so (`zoomed_out_nothing_is_offered`).
- [x] With two tiles at the right, the pointer's height chooses (`the_pointers_height_chooses_the_tile`).
- [x] A third Oscillator goes into In 3 of a Mixer (`a_mixer_takes_the_next_free_channel`).
- [x] By keys alone: J, Right, Enter joins the second choice, and Escape leaves the patch and its history as they were. A reader hears each choice (`keys_choose_and_join`).
- [x] A tile dropped between two others joins both with one press, in one undo step, and nothing is offered while it is held (`a_drop_between_two_joins_both`).
- [x] A click that selects a tile offers the same. Escape, a key, and a press elsewhere take it away with nothing wired, and it does not come back by itself. The button is centred on the pointer and never under it (`a_click_that_selects_offers_and_escape_leaves`, `a_press_elsewhere_takes_the_button_away`).
- [x] The magnet's range, and a tile between that blocks it (`the_magnet_has_a_range`, `a_tile_between_blocks_the_magnet`, `a_drop_far_from_all_offers_nothing`).
- [x] The cables fade with the distance, and with reduced motion they do not (`the_cables_fade_with_the_distance`).
- [x] The button finds free room beside the tile (`the_button_goes_where_there_is_room`), and goes away when the wheel scrolls a step grid (`a_wheel_that_scrolls_a_grid_takes_the_button_away`).
- [x] Zoomed out below 54%, a tile still moves and the magnet is off (`zoomed_out_the_magnet_is_off`).
- [x] A tile that MIDI makes larger during a drag still offers its join, and one that grows into the way takes the offer away (`a_tile_that_grew_in_the_drag_still_offers`, `a_tile_that_grows_between_takes_the_offer_away`).
- [x] At the edge of the view the button covers no other tile (`a_button_pushed_into_the_view_covers_no_tile`).
- [x] J offers both sides first (`j_offers_both_sides_first`), and two sides that close a loop only together are not made together, also through a sub-patch that passes a note straight on (`two_sides_close_no_loop_together`, `a_loop_through_a_plain_sub_patch_is_seen`).
- [x] Every module with several audio inputs or outputs marks its main ones, or is listed with the reason it has none. So does every module with a pitch and a gate on one side (`crates/kudelma-modules/tests/join.rs`).
- [x] A sub-patch that sends or takes a pitch and a gate joins as a note, and one with a pitch alone does not (`a_sub_patch_takes_a_note`, `a_melody_sub_patch_plays_a_voice`, `a_pitch_alone_is_not_a_note`).

## Out of scope

- Touch, until the window reads it. A tap in the gap then shows the suggestion, a tap on Join joins, and a tap elsewhere closes it.
- Joining on a drop itself, with no click.
- An offer for the tile that the pointer is over, with no press.
- A mark in the gap at rest.
- Saving the marks in a patch. They belong to the module, and a patch holds only the cables.
