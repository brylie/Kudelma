# Scene Specification

Stores the values of chosen controls, and goes from one set of values to another, at once or over some bars (MT-STATE-01).

- **Kind:** living specification.
- **Status:** Agreed, M3, for the version described here. Built, less [Picking on the canvas](#picking-on-the-canvas), and [On the front panel](#on-the-front-panel). What it leaves out is under [Out of scope](#out-of-scope).
- **Decision behind it:** [ADR-0113](../adr/0113-a-module-may-set-the-controls-of-other-modules.md). Builds on [ADR-0014](../adr/0014-modulation-without-cables.md) and [ADR-0022](../adr/0022-copies-take-state-from-the-running-instance.md).
- **Use case and requirements:** UC3 (perform live), FR-LIB-23 without patterns and active groups.
- **Related specs:** [MIDI learn](midi-learn.md), [undo](undo.md), [clock](clock.md), [arrangement](arrangement.md), [Phrase Sequencer](phrase-sequencer.md).
- **Issues:** [#1004](https://github.com/brylie/Kudelma/issues/1004).
- **Code:** `scene.rs`, `engine/scenes.rs`, `compile/scenes.rs`, and `controller/scenes.rs` in `kudelma-core`, `scene.rs` in `kudelma-patch`, `ui/scene.rs` in `kudelma-modules`, and `scene_lists.rs` in `kudelma-app`.

## Goal

> I have a quiet verse and a loud chorus of the same patch, and I go from one to the other in four bars.

1. The player picks the controls that change between the two.
2. They set the verse and press **Store**. They press **+**, set the chorus, and press **Store**.
3. On stage they press **B**. At the next bar line the controls start to move. Four bars later the chorus is there.

A Scene sets the same values that a hand on the knobs sets. So the knobs move, the modulation goes on, and a save keeps what is heard.

## The module

`core.control.scene`, in Interface.

| | |
|---|---|
| Inputs | `next`, `previous` (triggers), `select` (phase, takes no part with no cable) |
| Outputs | `scene` (phase: which scene is there), `done` (trigger: a scene has arrived) |
| Parameters | `scene`: A to H, saved. `start_at`: Now, Next beat, Next bar (default). `morph`: 0 to 64, default 4. `unit`: Beats, Bars (default), Seconds. `curve`: Even (default), Slow start, Slow end, Slow both ends |

- **Up to 8 scenes and 64 controls.** The controls are one list for all scenes of the module. A new Scene has one scene, A, and no controls.
- **A scene stores the values of controls and nothing else.** No cables, positions, modulation depths, patterns, or notes. *Why:* a value is small, and the engine can set it without a new schedule. Patterns can still follow a scene, through the [Scene output](#scene-output).
- **The module has one voice and one side.** *Why:* a knob has one value for all voices.
- The names Next, Previous, Select, and Done are those of the Phrase Sequencer, for the same jobs. Its "Change at" is **Start at** here. *Why:* a phrase changes at that moment, but a scene only begins to: the controls arrive a whole Morph later.

## The tile

- **The tile has a [Scene list](panel-widgets.md#scene-list). It has one line for each picked control:** its name, a line for the travel of its knob, a mark with a letter for the scene it comes from and for the one it goes to, and a white dot where it is now. At the right stands the value. A choice shows its two names in place of the line during a change, and only its value at rest.
- **At rest,** the marks are those of the scene that is there and of the last one before it. If there was none, only its own mark shows.
- **The lines have no handles.** *Why:* the control itself is on its own tile. A press on a line shows and selects that tile.
- **Five lines show.** More scroll. A list with no controls says how to add the first.
- **Under the lines:** the letters, "+", the name of the scene, and Store. A filled letter is the scene that is there. A dashed ring is the one that comes. The words say when: "Loud chorus in 2 bars".
- **An orange dot on the letter, and the word "changed",** say that a control differs from what is stored.
- **The bottom row:** Start at, Morph as a number box, its unit, and [Curve](#curves-on-the-tile). *Why this order:* it is the order in time, first when the morph begins, then how long it takes, and then how it goes. *Why a number:* the player must see how long the change will take before the press, and "4" beside "Bars" reads as "4 Bars". A whole number has no decimals, and any other has one ([control ranges](control-ranges.md#showing-the-value)). The arrow keys go by 1, and with Shift by 0.1.
- **Names.** A scene is called "Scene A", by its letter, until the player names it, from the letter's menu. The menu also has Copy scene, Paste scene, and Remove scene.
- **Spoken:** "Scene. Quiet verse, A of 2, 5 controls." A change that is asked for is spoken once: "Loud chorus in 4 bars, from the next bar". A cut is "Loud chorus: starts at the next bar". The arrival is silent, so speech does not cover the music.
- **Keys:** Left and Right move between the letters and start nothing. Enter or Space starts the scene. *Why:* moving through the letters must not change the sound.
- **In MIDI learn mode a press on a letter does nothing.** *Why:* in that mode nothing on screen changes a value ([MIDI learn](midi-learn.md)).

### Curves on the tile

- **Curve stands last in the bottom row,** as a select list. The name is Curve and not Shape. *Why:* a line can show "Oscillator Shape", and a second Shape on one tile would confuse. The Envelope calls the bend of its lines Curve too.
- **Every line has an icon of its control's curve,** at the right of the track. *Why on every line:* a player sees how each control moves, and sees that a line can have a curve of its own.
  - **A control that follows the Scene** has the icon dim, with no box.
  - **A control with its own curve** has the icon in the text colour, in a box with an edge. *Why a box:* the difference does not rest on colour.
  - **Choices, switches, and whole numbers have no icon.** They change at the end.
- **A press on the icon opens a list:** "As the Scene" with the Scene's curve beside it, then the four curves. A double click goes back to "As the Scene". A press on the rest of the line shows its tile.
- **The hover text** says "Curve: Even, as the Scene" or "Curve: Slow start, its own". Over a line with no icon it says "changes at the end" after the value.
- **Keys:** Right on a line goes to its icon, and Left goes back. On an icon, Up and Down go to the next icon, and skip lines without one. Enter, Space, or Alt+Down opens the list. In it, Up and Down move, Enter or Space picks, and Escape closes it with no change. This is the select-only combobox of the WAI-ARIA Authoring Practices, less one thing: plain Down does not open the list. *Why:* it already moves along the lines.
- **Spoken:** a combo box beside the line's button, "Filter Cutoff curve", with the value "Even, as the Scene" or "Slow start".
- **A line shows no marks for the time.** *Why:* on a short way they melt together just on the lines that bend most.

## Choosing the controls

1. **What can be picked is what MIDI learn can map.** That leaves out held buttons, and controls that change the patch's structure, such as a voice count. The controls of a Scene cannot be picked. *Why:* two scenes that start each other have no clear end. Those of the Transport cannot be picked either: see [Out of scope](#out-of-scope). Such a control shows no "Add to Scene".
2. **Only controls on the same level can be picked.** To reach inside a sub-patch, expose the control, as for modulation.
3. **A newly picked control has its present value in every scene.** *Why:* picking must not change the sound of any scene.
4. **From the menu of a control on the canvas:** "Add to Scene", or "Remove from Scene" if it is in one. An XY pad and a range add both of their values. With several Scenes on the level, the menu names each.
   - **From the inspector:** a tile whose controls can be picked has a part for each Scene on the level. It has a list to add a control from, and a line with a × for each control that is in the Scene. *Why a list and not a button on every row:* most controls are in no Scene, and a button on each would hide the values. The list also reaches the controls that the tile does not show.
   - **The inspector of a Scene** lists its controls, each with a × that removes it.
5. **A full list takes no more.** The status bar says "A Scene holds 64 controls".

### Picking on the canvas

Not built yet.

6. **Pick starts a mode,** and the status line says so: "Picking for Scene: 5 controls. Escape ends." The button stands in the tile's bottom row.
7. **In the mode, a press on a control picks it, or lets it go.** No press changes a value.
8. **A press on a tile's name picks all the controls that it shows.** If all are picked, it lets them go.
9. **With the keyboard:** Tab to a control, then Enter or Space. Escape, or Pick again, ends the mode. MIDI learn ends it too, and it ends MIDI learn.

## Storing

1. **Store writes the present values into the scene that is there.** During a change it is not available: the button is dim until the scene arrives. *Why:* it would store values that are half way. A control that left the morph by hand is then stored where the hand put it, with the others.
2. **A turned knob does not change the scene by itself.** *Why:* the player can go wild in a chorus, and press its letter to come back.
3. **"+" adds a scene that holds the present values,** and it becomes the scene that is there. Nothing is heard. During a change it is not available, for the same reason as Store.
4. **Remove scene** moves the later ones up a letter. If it was the scene that is there, the one before it takes the letter, the controls keep their values, and the tile says "changed". The last scene cannot be removed. *Why:* removing must not change the sound.
5. **Opening a patch recalls nothing.** The controls have the values that were saved.

## Changing scene

1. **A scene starts at Start at:** now, at the next beat, or at the next bar. A later request before that takes the place of the first. To ask for the scene that is there, while another waits, takes the wait away.
2. **Morph 0 is a cut.** All controls go to their values at once, each with the smoothing it has for a turned knob.
3. **Each control starts where it is,** not where its scene stored it. *Why:* nothing jumps.
4. **It moves along the knob's travel,** and ends on the stored value exactly. *Why:* a cutoff then moves in pitch, and a level in decibels, as modulation does. With the curve Even it has the same speed all the way. See [Curves](#curves).
5. **Beats and bars are read from the transport.** A change of tempo changes the morph with it. When the transport stops during a morph, the morph waits, and goes on with the music. A jump in the song keeps the part that is done.
6. **While the transport is stopped, a scene in beats or bars is a cut, at once.** *Why:* the player sets up a patch in silence, and a press that does nothing looks broken. Seconds run always.
7. **Choices, switches, and whole numbers change at the end.** At the same moment the letter fills, the Scene output moves, and Done fires. *Why:* the end is on a line of the music. The middle of a morph is often not.
8. **Another scene during a morph** starts a new morph from where the controls are now. The scene that is on its way, asked for again, changes nothing. *Why:* a double press must not cut a slow change short.
9. **The letter of the scene that is there** brings the changed controls back to it, over the same time.
10. **A control moved by hand or by MIDI during a morph leaves it,** and stays there until the next scene. The other controls go on. The letter then shows "changed" when the scene arrives. The same control moved again after the scene has arrived is an ordinary turn of the knob.
    - **A control with a MIDI mapping and a place in a Scene has one value, and the last change wins.** During a morph, the first MIDI change that sets the value takes the control out of the morph. The next scene takes it back.
    - **After a scene has moved it,** an Absolute mapping jumps to the hardware at its next move, as after an edit on screen. A Pickup waits until the hardware passes the value that the scene set, and then follows, with no jump. While a Pickup waits, its hardware sets nothing, so the control stays in the morph. A Relative mapping steps from the value that the scene set.
11. **Modulation and cables go on,** on top of the moving value.
12. **Two Scenes with one control:** the one that started last has it. The other lets it go.
13. **Next and Previous** step through the scenes and go round at the ends. They count from the scene that was asked for last. *Why:* two quick presses of a foot switch then go two scenes on.
14. **Select** asks for scene `floor(select × n)` of `n`, when that step changes, as on the Phrase Sequencer. The first value it reads asks for nothing. *Why:* opening a patch recalls nothing (Storing, rule 5). So a cable that already has a value when the patch opens changes nothing, and the patch sounds as it was saved. The help page says so.
15. **A MIDI control on Scene** sweeps the scenes that exist, and asks for one when the letter changes.
16. **An edit of the Scene parameter itself ends a morph.** The controls stay where they are.

### Curves

A curve says how fast a control goes on its way. All controls start together and arrive together, whatever their curves are.

`t` is the part of the time that is gone, from 0 to 1. The rule gives the part of the way that is done.

| Curve | Rule | At half of the time |
|---|---|---|
| Even | `t` | half |
| Slow start | `t²` | a quarter |
| Slow end | `1 - (1 - t)²` | three quarters |
| Slow both ends | `3t² - 2t³` | half |

1. **Curve sets it for all controls of the Scene.** The default is Even.
2. **A control can have a curve of its own,** the same for all scenes. It keeps it when the Scene's Curve changes, also when the two are the same.
3. **A curve starts from the beginning with each change of scene,** from where the control is.
4. **A new curve during a morph counts from the next change of scene.** *Why:* the control would jump.
5. **The bar and the words show the time,** not the way of one control.
6. **There is no curve that waits and jumps at the end.** A second Scene with Morph 0 does that.

### Scene output

It sends `(i + 0.5) / n` for scene `i` of `n`, counted from 0. Any Select with the same number of steps then lands on the same place. So one cable makes a [Phrase Sequencer](phrase-sequencer.md) with two phrases follow two scenes.

### The first note

The engine sets values on a grid of 32 frames, under 0.7 ms at 48 kHz. A bar line falls between two grid points, so a value could come after the first note of the bar has read it. That is a real fault for a value that a note reads once, such as the root of a scale: the whole note would be wrong.

- **For Start at Next beat or Next bar, and for the end of a morph in beats or bars,** the module knows the line before it comes. The engine sets the values at the last grid point at or before the line, so they are there for the first note. A note that is held over the line may hear the change up to 31 frames early. *Why this is accepted:* a change that early in a held note is far less of a fault than a wrong first note.
- **For Now,** the values come at the next grid point, at most 32 frames after the trigger. The help page says so. It also says how to get the first note right: ask for the scene before the line, and Start at does the rest.
- **A request that comes with the line is in time.** A trigger from a clock divider rises on the bar line itself, and the module reads it at the grid point after. A request that is read no more than one grid step after a line starts there, and its morph counts from the line. *Why:* it would otherwise wait for a whole bar, and a trigger on the bar is the usual cable. Its values come after the first note has read the old ones, so a cut to a new root is one line earlier in the patch, or comes from a press.

## In the engine

1. **The control thread builds a fixed list for each Scene:** the controls, where each one is in the schedule, and a value for each scene. The engine allocates nothing.
2. **The module asks for a scene on the grid,** as the Transport module asks for a start or a stop. The engine sets the base values.
3. **The new values come back in a latest-value table,** one cell for each control. *Why not a queue that drops:* if the last value of a morph is lost, the knob on screen is wrong, and so is the saved file. Scenes, edits, and MIDI controls share one order, so the later one wins.
4. **A swap of the schedule during a morph keeps the morph,** and the values it has reached.
5. **The same patch and input give the same output** at any buffer size.
6. **In a stacked sub-patch, all copies follow copy 0,** as for a MIDI mapping. Only the Scene of copy 0 reads its inputs and presses. The outputs of the others say the same as its own.
7. **The engine splits its blocks at the grid** only while a morph runs, or while a cable is in Next, Previous, or Select. A change that waits for its line splits only there. *Why:* each split costs time in every module.
8. **A Scene runs with no cable from its outputs.** The compiler leaves out a module that nothing listens to, and a Scene is heard through the controls it sets.

A control that its module does not smooth moves in steps of one grid point. A morph shorter than about 85 ms at 48 kHz has fewer than 128 steps, so it is then coarser than a MIDI control. It is a cut in all but name.

## Undo, files, and copies

- **A press on a letter, on the tile or a front panel, is one step,** "change scene to Loud chorus". Undo puts back the values and the letter from before the press, and ends the morph. *Why:* a press can take away changes that were not stored. Redo sets the letter and its stored values at once. *Why not the morph again:* undo and redo give a known result, and not a performance.
- **Next, Previous, Select, and MIDI make no step,** and drop no redo steps. *Why:* a sequencer that changes scenes every 8 bars would bury the player's edits.
- **Values that a Scene sets are never part of another step.** An edit during a morph records only what the hand changed.
- **Pick, let go, Store, "+", rename, and remove** are one step each.
- **A deleted module takes its controls out of the list,** in the same step. Undo brings them back with their values.
- **The file has a list beside the MIDI mappings,** `scenes`, on each level. For each Scene it has the names of its scenes, and for each control the module, the parameter's name, a value for each scene, and the name of its own curve if it has one. A choice is saved by its name, as in a module. A control that follows the Scene writes no curve, so a file without one plays as Even. An empty list is left out, and a file without one loads as before.
- **A control whose module is missing in this build** keeps its place in the file, takes no part, and shows dim with "missing".
- **A library item keeps its Scenes.**
- **Copy and paste** follow modulation: controls of tiles that are copied together with the Scene go to the copies. Duplicate keeps the others too.

## On the front panel

Not built yet.

- The letters can be shown on a panel as one item, with the names on the buttons. The words and the bar come with them. There is no Store and no Pick. *Why:* on stage the player changes scenes, and a press on Store by accident would overwrite one.
- The bar fills over the morph. While a scene waits for its line, the bar is empty and the words say "Loud chorus: starts at the next bar".
- With reduced motion, the words and the bar change once a beat.
- Next and Previous are cables or MIDI, so a foot switch can move through the set.

## Acceptance criteria

- [x] In a patch with two scenes and a morph of 4 bars, each control is half way in its travel after 2 bars, and has the stored value to the bit after 4 (test).
- [x] With each curve, a control is where the rule says at each quarter of a morph, and has the stored value to the bit at the end. A curve of its own comes before the Scene's (test).
- [x] A new curve during a morph changes nothing until the next change of scene (test).
- [x] A control with no curve of its own writes none to the file, and a name that is no curve is refused (test).
- [x] The icon on a line opens its list by mouse and by keyboard alone, and each choice is one undo step (test).
- [x] The output is the same to the bit at block sizes 1, 77, and 512 (test).
- [x] A choice changes at the end of the morph and not before (test).
- [x] With Start at on Next bar and Morph 0, the first note of the bar reads the new root of a scale (test).
- [x] A trigger that rises on the bar line, with Start at on Next bar, starts the scene there and not a bar later (test).
- [x] A control turned during a morph, on screen and by MIDI, stays, and the others arrive (test).
- [x] Of two Scenes with one control, the one that started last has it, and the other moves the rest of its controls (test).
- [x] After a morph the knob, the saved file, and the engine have the same value, also when the screen is slow (test).
- [x] A cable added during a morph swaps the schedule, and the output of the morph is the same to the bit as without it (test).
- [x] When the transport stops during a morph in bars, the morph waits, and it goes on when the transport does (test).
- [x] In a stacked sub-patch, the controls of every copy follow copy 0 (test).
- [x] A control with a MIDI mapping, moved during a morph and again after it, follows the last change. A Pickup waits after the scene (test).
- [x] A patch with no Scene saves as before, with no `scenes` list, and the engine splits no block for it. Nor does it for a Scene at rest (test).
- [x] A scene and a morph allocate nothing on the audio thread (test).
- [x] A press on a letter is one step. A trigger is none, and keeps the redo steps. An edit during a morph records only itself (test).
- [x] A deleted module takes its controls out, and undo brings them back with their values (test).
- [x] A patch with a Scene saves and loads with the same list, inside a sub-patch too (test).
- [x] The three steps of the story work with the keyboard alone (test).

## Out of scope

- **Patterns, notes, curves, and audio in a scene.** A phrase for each scene in a Phrase Sequencer, and the Scene output, do this job.
- **Modulation depths and cables.**
- **Tempo, and the other controls of the Transport.** *Why:* the transport stays out of the history ([undo](undo.md#what-is-not-undoable)), and undo of a press would put its values back. A morph in bars that changes its own tempo also needs tests of its own.
- **A time for each scene, or a curve for each scene.** A control has one curve for all scenes. Two Scenes, each with its own controls, give two times and two curves.
- **The exact frame of a trigger.**
- **Blending by position.** That is Scene Morph (MT-STATE-02).
- **Presets and set lists** ([#667](https://github.com/brylie/Kudelma/issues/667)). A preset holds a whole patch's values and is chosen in the app. A Scene is a module that the patch can play.
