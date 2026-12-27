# Join Specification

Connect two modules with one click: the canvas shows the cables they could have, and Join makes them.

- **Kind:** living specification.
- **Status:** Agreed and Implemented.
- **Decision behind it:** None. The marks follow [ADR-0013](../adr/0013-modules-carry-their-own-panel.md): the code of a module says how the module is used, and the canvas only reads it.
- **Use case and requirements:** FR-CANVAS-02 (connect ports) and FR-CANVAS-06 (keyboard) in the [requirements](../product/requirements.md).
- **Issues:** None.
- **Code:** the marks and the choice of cables are `join.rs` in `kudelma-core`, with no UI types. The gap, the button, and the keys are `input/join.rs` in `kudelma-canvas`. `join.rs` in `kudelma-app` reads the jacks of sub-patches, makes the cables, and says the words.

## Goal

> "I put an Arpeggiator beside a Chord Sequencer and point between them. I see the cables I could have, and one click makes them."

**The suggestion** is the same however it is opened: the cables that would be made, dashed and in their own colours, and one button, **Join**. Nothing is wired without the button or Enter. It makes all the cables as one undo step and one swap of the graph, and moves no tile.

## What opens it

1. **The gap.** The pointer rests for 500 ms, the hover text's delay, between a tile and the next tile to its right. The two are at most 6 grid units apart, and the pointer is at a height that both share. No tile stands between them.
2. **J,** with a tile selected: the nearest module that fits, at any distance and on either side. Right goes to the next nearest and Left to the one before, and they go round at the ends. Enter joins. Escape leaves, with the tile still selected. Any other key closes the suggestion and does what it always does. If the other tile is out of view, the view pans the least distance that shows it. With two tiles selected, it is the cables between those two. With more than two, or with nothing that fits, the status line says "Nothing to join". *Why J:* it is free, it is the first letter of the word, and it needs no fn.
3. **"Join…"** in a tile's context menu does what J does, for that tile, or for the selected tiles when it is one of them.

**The signal goes from left to right,** whatever opened the suggestion: the tile more to the left sends, and of two at the same place the higher one. *Why:* a patch reads from left to right, and the gap and J then never offer two different things for one pair.

## When it is offered

4. **One set at a time:**
   - **Notes:** Pitch, Gate, and Velocity, and Pressure and Timbre where both sides use them. Only the parts that both sides have. An Envelope takes Gate, and an Oscillator takes Pitch.
   - **Sound:** the main audio output into the main audio input. A Mixer takes it in its first free input.
5. **Only into free inputs.** If one input of the set has a cable, nothing is offered, and no cable is ever replaced. *Why all or nothing:* half a set is Pitch from one module and Gate from another.
6. **An output may have cables already.** The new ones are added.
7. **Notes come before sound.** Sound is offered only where the two tiles share no part of a note. Where they share one and an input of the set is taken, nothing is offered, and not sound instead.
8. **Not** for a join that would close a loop, and not where a port's name is smaller than 7.5 px on screen, which is 54% zoom. There the gap offers nothing, and J says "Zoom in to join modules". The size is a token of its own, `canvas.join.names`. *Why:* nobody should make cables that they cannot see named.

## In the gap

9. **No sign at rest,** and none while a button is held, while the view pans or zooms, or while the wheel turns. The delay starts again after each. So nothing flashes when the pointer crosses a gap.
10. **Presses do not change.** Only a press on Join joins, so cables and jacks in the gap are taken as without this feature. For the pointer at rest, a cable, a jack's own shape, and a port's row inside its tile come first. Everywhere else between the tiles, the suggestion shows and not a port's hover text. *Why:* a jack takes presses 14 units round its middle, so in a gap of 20 units every point at the height of a port belongs to a port. Without this rule the player who points between two jacks sees a port's name and no suggestion. The row inside the tile still shows the name.
11. **Two tiles on one side:** the height of the pointer chooses.
12. **The gap is at least 24 px wide on screen** for the pointer at rest. Where it is narrower, it reaches over the edges of both tiles by the same amount, but never over a port's row or a control. *Why:* one grid step is 16 px at the opening zoom.
13. **The button** is 26 px high and 58 px wide on screen at every zoom. It is centred on the gap, under the lowest dashed cable. In a gap narrower than the button it stands one row lower, so it covers no jack of the row just below the cables. It stays where it first showed. The suggestion stays until the pointer is more than 20 px outside the gap and the button, so a hand that drifts on its way does not lose it. Escape closes it. No hover text shows while the suggestion does, since it would cover the cables.

## Words

14. **The button's name** is "Join Chord Sequencer to Arpeggiator: Pitch, Gate, Velocity". Its text is "Join". A screen reader finds the button on the canvas while it shows, and its press joins.
15. **Spoken on J and each arrow:** "Arpeggiator, 1 of 2: Pitch, Gate, Velocity". **After joining:** "Joined Chord Sequencer to Arpeggiator: Pitch, Gate, Velocity".

## How ports are matched

A module says what its ports are for: note pitch, note gate, note velocity, note pressure, note timbre, or main sound. Only modules with such ports do, each in one line of a list beside the descriptors (`crates/kudelma-modules/src/joins.rs`). The registry reads the list once and refuses a mark on a port that is not there, or on a port with the wrong signal. Names are not compared, with one exception for sub-patches, below.

- A module with one audio output, or one audio input, needs no mark: that port is the main one.
- Several inputs can carry the same mark. They are filled in order, as on Mixer and Note Join.
- An output that always sends 0 has no mark.
- A jack of a sub-patch means what the port behind it means.
- Where that port has no mark, the Voice role's names count, on each side by itself. A sub-patch with both a `pitch` and a `gate` input takes notes, and one with both as outputs sends them, as Scale melody does. On that side its `pitch`, `gate`, and `velocity` jacks mean those parts. This is the one place where a name is compared. The name counts only when the jack's signal fits it. A jack shown as modulation can carry any number, so it fits. *Why:* inside a Synth voice, Pitch goes to an Add and Velocity to an Amplifier, and nothing else says what the jacks are for. *Why both names:* an effect with a `pitch` input alone uses it to follow a note, and does not play one.

## Acceptance criteria

- [x] Chord Sequencer, Arpeggiator, Voice Assigner in a row: two clicks on Join make six cables, and each click is one undo step (`two_clicks_wire_three_modules_in_a_row`).
- [x] The dashed cables are the cables made, and nothing is made without Join or Enter (`two_clicks_wire_three_modules_in_a_row`, `only_a_press_on_join_joins`).
- [x] The gap, J, and the menu offer the same cables for the same two tiles (`every_way_in_offers_the_same_cables`).
- [x] No suggestion shows at 7 units apart, with a tile between, with a cable in one input of the set, during a drag, or during a pan (`a_far_or_filled_gap_offers_nothing`, `a_tile_between_hides_the_gap`, `a_taken_input_offers_nothing`, `a_drag_or_a_pan_shows_nothing`).
- [x] A cable in the gap and a jack beside it come before the suggestion, and a jack still starts a cable (`a_cable_in_the_gap_comes_first`, `only_a_press_on_join_joins`).
- [x] Zoomed out so far that the names cannot be read, nothing is offered, and J says so (`zoomed_out_nothing_is_offered`).
- [x] With two tiles at the right, the pointer's height chooses (`the_pointers_height_chooses_the_tile`).
- [x] A third Oscillator goes into In 3 of a Mixer (`a_mixer_takes_the_next_free_channel`).
- [x] By keys alone: J, Right, Enter joins the second choice, and Escape leaves the patch and its history as they were. A reader hears each choice (`keys_choose_and_join`).
- [x] Every module with several audio inputs or outputs marks its main ones, or is listed with the reason it has none. So does every module with a pitch and a gate on one side (`crates/kudelma-modules/tests/join.rs`).
- [x] A sub-patch that sends or takes a pitch and a gate joins as a note, and one with a pitch alone does not (`a_sub_patch_takes_a_note`, `a_melody_sub_patch_plays_a_voice`, `a_pitch_alone_is_not_a_note`).

## Out of scope

- Touch, until the window reads it. A tap in the gap then shows the suggestion, a tap on Join joins, and a tap elsewhere closes it.
- Joining on a drop itself, with no click.
- A mark in the gap at rest.
- Saving the marks in a patch. They belong to the module, and a patch holds only the cables.
