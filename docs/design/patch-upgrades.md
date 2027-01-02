# Patch Upgrades Specification

How a patch that an older Kudelma saved gets the present form of its modules, what the player is told, and what happens to the older file.

- **Kind:** living specification.
- **Status:** Implemented
- **Decision behind it:** [ADR-0112](../adr/0112-a-patch-counts-its-upgrades.md).
- **Use case and requirements:** FR-FILE-02, FR-FILE-01.
- **Background:** none.
- **Code:** `crates/kudelma-patch/src/upgrade.rs` (the list of steps), `upgrade/old_module.rs` (what a step can do), `crates/kudelma-host-desktop/src/older_copy.rs` (the older file).

## Goal

> I open a patch that I saved with 0.1.0. It sounds as it did. The status line says that it was updated. I save it, and my old file is still there beside it.

## Behaviour

### Steps

A **step** changes the modules of one kind from their old form to the present one. The steps are one list, oldest first. The file's `upgrades` says how many it has had:

```ron
Patch(
    version: 1,
    upgrades: 21,
    ...
)
```

- A file without the field has had none.
- The [steps so far](#the-steps) are below.
- When a patch is read, the steps it has not had run in order. When it is written, the field is the number of steps in the list.
- A patch with more steps than the list is from a newer Kudelma. No step runs, and it opens when this build knows everything in it.
- A step reads no module description of this build. It holds the defaults of the old form itself, as the present ones may differ. *Why:* a file leaves out a value that is at its default.
- A module whose kind is gone, and that no step knows, opens as an [unknown module](unknown-modules.md), which keeps its settings.

Steps run where a patch's text is read. So they work for a file, a library item, a recovery copy, pasted text, the command line, and the web player.

### What a step reaches

A step sees one module, and names a setting by the module's own name. That covers every place of the setting:

- its value on the module, on each sub-patch around it that [exposes](sub-patches.md) it, and on a slot that holds the module or such a sub-patch. The outermost value is the one that plays, held to the range of each entry that it comes in through;
- its ranges, its assignments, its MIDI mappings, its place in a [Scene](scene.md), the spread of a stack, and its widget on a panel, on each of those levels.

When a step gives a setting a new value, what moves it stays. A range that does not hold the new value goes. When a step takes a setting out, all that moved it or showed it goes too. When a step gives a setting another name, all that moves it or shows it follows.

A step can also take a **port** out, with its cables, and with the assignments from it. What a cable led to then plays as with no cable. So the step asks whether the port sent the value that the input reads on its own: 0 into most inputs, and 1 into a `velocity` input. The way there goes through the ports of sub-patches and through slots. A port of a sub-patch that loses its inner cable stays, with nothing behind it, and its outer cables stay too. *Why:* the player made that port.

A sub-patch can be used more than once, and its copies share the data of the modules in it. When copies play a setting with different values, a step can ask for that. It then leaves each copy's value as it is, and the player is told. A module whose default is another now gets the old default written where the file had none.

### The steps

| Step | What changes | What the player is told |
|---|---|---|
| 1, Phase Warp | A drawn curve takes the place of Shape ([Phase Warp](p2-modules.md#phase-warp-patches-from-010)). | An Amount that something moves, and copies that differ |
| 2, Chord Sequencer | It loses the inputs Velocity and Level and the outputs Velocity, Pressure, and Timbre. Quietest becomes Oldest. | A Velocity that was in use; Quietest with a Level cable and more than one voice |
| 3, Arpeggiator | It loses the input Level and the outputs Pressure and Timbre. Quietest becomes Oldest. | Quietest with a Level cable and more than one voice |
| 4, Keyboard | The same as the Arpeggiator. | The same |
| 5, Note Hold | It loses the input Level. Quietest becomes Oldest. | The same |
| 6, Strum | The same as Note Hold. | The same |
| 7, Note Repeat | The same as Note Hold. | The same |
| 8, Chord Sequencer | It gets Hold shared notes, On, unless the file has a value for it. A new module has it Off. | Nothing: it plays as before |
| 9, Wandering Particle | Glide is called Momentum, with its value, its range, and all that moves it or shows it. A name that a player gave it on a sub-patch stays. | Nothing: it plays as before |
| 10, Escape-Time Fractal | It gets X 0 and Y 0, unless the file has a value for them. A new module starts at the set's edge ([living systems](living-systems.md)). | Nothing: it plays as before |
| 11, Drum | The saved Instrument becomes a named [drum](drum.md), Tom if omitted. Pitch drop becomes Sweep. An omitted Tom Sweep gets 1 and Frame Drum keeps 177 Hz. Level gets +3 dB for centre pan. Only Snare keeps the wire controls as Noise and Tension. | Stereo, a fresh random stream and a one-shot envelope can change the sound. Instrument changes need separate voices. Copies with different choices use the same saved selection. |
| 12 to 21: MIDI Note, Keyboard, Arpeggiator, Voice Assigner, Chord Sequencer, Note Cycle, Phrase Sequencer, Note Hold, Note Repeat, Strum | Each loses Voices. Mode gets the choice that played: with more than one voice Quietest stays and any other is Poly; with one, Retrigger stays and any other is Legato. A file with no count had one voice on the first four and eight on the rest. | More than eight voices, something that moved Mode, and copies with different counts |

- **A Velocity was in use** when it came from a cable and went somewhere, or when its steady 1 went to an input that is no `velocity`, or to an assignment.
- **Pressure and Timbre sent 0,** so they are named only where an input does not read 0 on its own, or an assignment read them as Bipolar.
- **Something that moves Mode** may pick another choice after steps 2 to 7, as the list has one less. The player is told.
- **Fewer or more voices than eight** is no loss of a setting but can be heard: a note rings longer, or gives way sooner. Only the second is told, since the first takes nothing away. Voice Spread sets its values over eight voices, and a Voice Split after a source finds its notes on other voices; [Chord Parts](polyphony.md) gives the notes of a chord by pitch.

### What the player is told

- **A patch that no step changes** says nothing. It opens as saved. *Why:* most patches use none of the modules that changed, and a message about nothing would be noise.
- **A patch that a step changed** says so in the status line: `Opened "Song.ron". This patch is from an older version and was updated. Save to keep the update.` This is plain text and not a warning, and a screen reader speaks it. *Why:* a warning makes the player look for a fault, and here all is well. The patch counts as [changed](files.md#what-counts-as-an-unsaved-change), so the title has its mark.
- **What could not be kept as it was** comes between those two sentences, one sentence for each thing. It names the module, with the player's label and the sub-patch it is in: `Phase Warp "Wobble" in "Lead" has no Shape setting now, so what moved it or showed it was left out.` The message is then a warning, since the player may want to listen. Three are named, and the rest are counted: "2 more things are different."
- **A message longer than the status line** is cut there, as every status message is. Its hover text and its accessible text hold all of it ([status bar](visual-system.md#status-bar)).
- **A library item or pasted text** says only what could not be kept. *Why:* the open patch is not from an older version.
- The command line prints the same as a note, or as a warning when something could not be kept. The web player says nothing.

### The older file

The first save of an updated patch into its own file keeps the older file beside it, as `Song (before update).ron`. The status line says so after the path it saved to: `saved /music/Song.ron. The older file is now "Song (before update).ron".` *Why:* an older Kudelma may not open the new file.

- It is a patch as any other: an older Kudelma opens it, and so does this one.
- A file with that name is never written over. The next is `Song (before update 2).ron`.
- Whether the file is older is read from the file as the save starts. So it is also kept when the patch came back after a crash.
- It has the permissions of the file it keeps.
- When the file is there and cannot be read or kept, the save fails, and the file stays as it was. That includes a file that is larger than a patch can be. *Why:* it may be the only older one.
- When the save itself fails, the copy that it made goes again, unless the file was already replaced. *Why:* each new try would add one more.
- The older file names audio in the same [audio folder](module-data.md#saving). A save deletes no audio that it names.
- Save As, a copy of an example, and a library item keep nothing. *Why:* Save As leaves the older file where it is, and the others have no older file of the patch.

## Rules

1. **A merged step never changes.** *Why:* patches count steps, so one that had it would miss the change ([ADR-0112](../adr/0112-a-patch-counts-its-upgrades.md)).
2. **Opening never writes.** *Why:* the player may want to go back.
3. **Nothing is lost without a word.** A step that leaves something out, or changes the sound, says so.

## Acceptance criteria

- [x] A patch without the field gets every step once, and one with the full count gets none (`upgrade/tests.rs`: `a_patch_gets_the_steps_it_has_not_had`).
- [x] A merged step keeps its number (`every_step_keeps_its_number`).
- [x] A patch that no step changes says nothing (`a_patch_that_no_step_changes_is_not_updated`).
- [x] A step finds a value on a sub-patch and in a slot, and takes a setting out at every level (`the_outermost_value_plays`, `a_setting_goes_with_all_that_named_it`, `a_setting_that_goes_leaves_the_scenes`, `a_part_that_a_slot_holds_is_changed`).
- [x] A renamed setting keeps its value, its range, and all that moves it or shows it, at the top, in a sub-patch, and in a slot (`upgrade/wandering_particle/tests.rs`).
- [x] A step can tell that copies of a sub-patch play a setting with different values, also through nested sub-patches and slots (`copies_that_play_different_values_are_found`).
- [x] An updated patch counts as changed and says why (`file_commands/tests.rs`: `an_updated_patch_is_unsaved_and_says_why`).
- [x] Only an update that lost something is a warning (`file_commands/tests.rs`: `only_an_update_that_lost_something_is_a_warning`, `a_load_says_an_update_that_lost_nothing_as_info`).
- [x] The longest message can be read in full on hover in the smallest window, and a screen reader hears all of it (`stats_bar/tests.rs`: `a_long_update_message_can_be_read_in_full`).
- [x] An older file is kept beside the patch, and a kept one is never written over (`older_copy/tests.rs`).
- [x] A save that fails leaves no new copy, a file that cannot be read stops the save, and a kept file has the same permissions (`a_save_that_fails_leaves_no_new_copy`, `a_file_that_cannot_be_read_stops_the_save`, `a_kept_file_has_the_same_permissions`).
- [x] A patch that a step changes keeps its older file on the first save and not on the second, and the status line names it (`crates/kudelma-app/src/saving/tests.rs`: `the_first_save_of_an_updated_patch_keeps_the_older_file`).
- [x] A patch with a cable on each removed port opens, also through sub-patch ports, and the player is told only what can sound different (`upgrade/note_ports/tests.rs`).
- [x] A clean-up leaves the audio of an older file (`audio_folder/tests/older_file.rs`: `a_clean_up_leaves_the_audio_of_an_older_file`).
- [x] The patches of the library are in the present form (`upgrade/tests.rs`: `the_library_is_in_the_present_form`).

## Out of scope

- Names from before 0.1.0.
- Writing a patch in the form of an older Kudelma.
- A preview of what an update changes.
