# Scene Specification

A Scene stores the values of chosen controls, and goes from one set of values to another (MT-STATE-01). This is its engine and file part.

- **Kind:** living specification.
- **Status:** Agreed, M3. The engine and the file part are built. Not built yet: the module `core.control.scene`, its tile, and all that a player sees or does with it. So no patch can use a Scene yet, and they are not described here.
- **Decision behind it:** [ADR-0113](../adr/0113-a-module-may-set-the-controls-of-other-modules.md). Builds on [ADR-0014](../adr/0014-modulation-without-cables.md) and [ADR-0022](../adr/0022-copies-take-state-from-the-running-instance.md).
- **Use case and requirements:** UC3 (perform live), FR-LIB-23 without patterns and active groups.
- **Related specs:** [MIDI learn](midi-learn.md), [clock](clock.md), [patch upgrades](patch-upgrades.md).
- **Issues:** [#1004](https://github.com/brylie/Kudelma/issues/1004).
- **Code:** `scene.rs`, `engine/scenes.rs`, `compile/scenes.rs`, and `controller/scenes.rs` in `kudelma-core`, and `scene.rs` in `kudelma-patch`.

## What a Scene is to the engine

- **A module with the role Scene.** It decides when a change starts and how much of it is done, and it holds the scene that is there in one parameter. The engine sets the values of the controls.
- **Up to 8 scenes and 64 controls.** The controls are one list for all scenes of the module. A new Scene has one scene and no controls.
- **A scene stores the values of controls and nothing else.** *Why:* a value is small, and the engine can set it without a new schedule.
- **The module has one voice and one side.** *Why:* a knob has one value for all voices.

## Choosing the controls

1. **A control can be in a Scene when MIDI learn can map it.** That leaves out held buttons, and controls that change the patch's structure, such as a voice count. The controls of a Scene cannot be in one. *Why:* two scenes that start each other have no clear end. Those of the Transport cannot be in one either: see [Out of scope](#out-of-scope).
2. **Only controls on the same level can be in it.** To reach inside a sub-patch, expose the control, as for modulation.
3. **A list that breaks a limit, or has a value that its control cannot have, is refused.** So is one that has a control twice.

## Changing scene

1. **Each control starts where it is,** not where its scene stored it. *Why:* nothing jumps.
2. **It moves in a straight line of the knob's travel,** and ends on the stored value exactly. *Why:* a cutoff then moves evenly in pitch, and a level evenly in decibels, as modulation does.
3. **Choices, switches, and whole numbers change at the end.**
4. **A control moved by hand or by MIDI during a change leaves it,** and stays there until the next scene. The other controls go on.
   - **A control with a MIDI mapping and a place in a Scene has one value, and the last change wins.**
   - **After a scene has moved it,** an Absolute mapping jumps to the hardware at its next move, as after an edit on screen. A Pickup waits until the hardware passes the value that the scene set, and then follows, with no jump. A Relative mapping steps from the value that the scene set.
5. **Modulation and cables go on,** on top of the moving value.
6. **Two Scenes with one control:** the one that started last has it. The other lets it go.
7. **A MIDI control on the parameter of a Scene** sweeps the scenes that exist, and asks for one when the scene changes.
8. **An edit of that parameter ends a change.** The controls stay where they are.

## In the engine

1. **The control thread builds a fixed list for each Scene:** the controls, where each one is in the schedule, and a value for each scene. The engine allocates nothing.
2. **The module asks for a scene on a grid of 32 frames,** as the Transport module asks for a start or a stop. The engine sets the base values.
3. **The new values come back in a latest-value table,** one cell for each control. *Why not a queue that drops:* if the last value of a change is lost, the knob on screen is wrong, and so is the saved file. Scenes, edits, and MIDI controls share one order, so the later one wins.
4. **A swap of the schedule during a change keeps the change,** and the values it has reached.
5. **The same patch and input give the same output** at any buffer size.
6. **In a stacked sub-patch, all copies follow copy 0,** as for a MIDI mapping. Only the Scene of copy 0 reads its inputs and requests.
7. **The engine splits its blocks at the grid** only where a Scene has work. A patch with no Scene, and a Scene at rest with no cable in its inputs, split none. *Why:* each split costs time in every module.
8. **A Scene runs with no cable from its outputs.** The compiler leaves out a module that nothing listens to, and a Scene is heard through the controls it sets.

## In the file

- **The file has a list beside the MIDI mappings,** `scenes`, on each level. For each Scene it has the names of its scenes, and for each control the module, the parameter's name, and a value for each scene. A choice is saved by its name, as in a module. An empty list is left out, and a file without one loads as before.
- **A control whose module is missing in this build** keeps its place in the file and takes no part.
- **A deleted module takes its controls out of the list.**
- **A library item keeps its Scenes.**

## Acceptance criteria

Each is a test: those of the engine are in `kudelma-core/tests/scenes.rs`, with a stand-in for the module, and those of the file in `kudelma-patch/src/scene/tests.rs`.

- [x] Half way through a change each control is half way in its travel, and at the end it has the stored value to the bit. A choice changes at the end and not before (`a_change_goes_in_a_straight_line_and_ends_exactly`).
- [x] The output is the same to the bit at block sizes 1, 77, and 512 (`the_block_size_changes_nothing`).
- [x] A control turned during a change, on screen and by MIDI, stays, and the others arrive (`a_turned_control_leaves_the_change`).
- [x] Of two Scenes with one control, the one that started last has it, and the other moves the rest of its controls (`the_scene_that_started_last_has_the_control`).
- [x] The knob and the engine have the same value after a change, also when the screen is slow (`a_slow_screen_loses_no_value`).
- [x] An edit of the patch during a change swaps the schedule, and the output is the same to the bit as without it (`an_edit_of_the_patch_keeps_the_change`).
- [x] In a stacked sub-patch, the controls of every copy follow copy 0 (`the_copies_of_a_stack_follow_the_first`).
- [x] A control with a MIDI mapping follows the last change, and a Pickup waits after the scene (`a_mapped_control_follows_the_last_change`).
- [x] The engine splits no block for a patch with no Scene, nor for a Scene at rest (`only_a_change_splits_a_block`).
- [x] A change allocates nothing on the audio thread (`a_scene_never_allocates_on_the_audio_thread`).
- [x] A deleted module takes its controls out (`the_controller_checks_the_list`).
- [x] A patch with a Scene saves and loads with the same list, inside a sub-patch too, and one with no Scene has no `scenes` list (`a_scene_round_trips`, `a_stack_saves_one_list_and_its_copies_follow`, `a_patch_without_a_scene_has_no_list`).

## Out of scope

- **Patterns, notes, curves, and audio in a scene.**
- **Modulation depths and cables.**
- **Tempo, and the other controls of the Transport.** *Why:* the transport stays out of the history ([undo](undo.md#what-is-not-undoable)), and undo of a scene would put its values back.
- **Blending by position.** That is Scene Morph (MT-STATE-02).
