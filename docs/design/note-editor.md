# Note Editor Specification

The piano roll: where a player draws and changes the notes of a Note Cycle or a Phrase Sequencer.

- **Kind:** living specification.
- **Status:** Agreed. Built in part: the dock with its list, Snap, the ruler, the keys and the notes, and drawing, moving, resizing and removing notes by the pointer and by the keyboard, Hear, the velocity bars, the number fields, the end line, chances, the strip of the whole loop, Follow, Rows, copy, paste and repeat, the letters of a Phrase Sequencer, and the mark on the tiles. A part that is not built says so.
- **Decisions behind it:** [ADR-0111](../adr/0111-a-note-cycle-plays-one-phrase.md) (the modules, and the editor in the dock), [ADR-0079](../adr/0079-data-editors-live-in-an-editor-host-with-two-placements.md) (the editor host).
- **Issue:** [#681](https://github.com/brylie/Kudelma/issues/681).
- **Related:** [Note Cycle](note-cycle.md), [Phrase Sequencer](phrase-sequencer.md), [stored notes](module-data.md#notes), [Automation lanes](automation-lanes.md#the-dock).

## Where it opens

- **In the dock along the bottom** ([ADR-0079](../adr/0079-data-editors-live-in-an-editor-host-with-two-placements.md), placement 2). *Why not the larger view:* it covers the patch and blocks it, so you could not turn a filter knob while the notes loop.
- **Double-click the tile's face,** click its mark, or press Ctrl+Enter (Cmd+Return on a Mac) on it, as for the larger view of a curve. The same keys inside the dock close it, so one key opens and closes.
- **The mark** is the two arrows of a curve's [expand mark](panel-widgets.md#larger-view), the same size and always shown. On the Note Cycle it stands outside the well, at the right end of the row of captions, its right edge in line with the well's. *Why there:* it covers no note, and a curve has its mark in the same place. On the Phrase Sequencer the letters are right under the well, so the mark stands just over it, at the right, where the last port rows are empty.
  - It opens the notes on release, and a drag from it moves the tile. Where its press area reaches into the box of a control, the box takes the press.
  - While the dock shows this tile already, a click moves the focus there. It never closes the dock.
  - A screen reader finds it as a button, "Edit notes", in the group of the picture. Its hover text adds the keys. *Why not "Larger view":* the dock covers nothing, and shows more than the picture does.
- **How high it opens:** 436 pixels, or less in a low window, so that at least 200 pixels of the canvas stay in view over it. Its least height, 160 pixels, comes first. A height that the player sets stays.
- **There is one dock, and it shows one thing at a time.** A list at the left end of its title bar chooses it: each Note Cycle and Phrase Sequencer by its name, and Automation, for the [lanes](automation-lanes.md). *Why one:* two docks would leave no room for the patch.
- **Selecting another tile does not change what the dock shows,** so you keep your place.
- **The dock's height and Snap are kept in the app's [preferences](preferences.md#format),** not in the patch, so they are the same in every patch and after a restart. A patch opens with the dock closed. *Why ([ADR-0118](../adr/0118-the-note-editors-height-and-snap-are-app-settings.md)):* they are how a player likes to work, not a part of the music. So a shared patch carries only the music, and a new height never marks a patch as changed.
  - The height is kept as a drag of the edge ends, or as a key sets it. In a low window the dock is lower, and the kept height stays.
- **The first time the region cycle reaches it,** focus goes to the first note, or to the empty note area.
- **When the tile it shows is deleted,** the dock closes, and the focus goes to the canvas. Undo brings the tile back, and not the dock.
- **The dock's name** for its region is the tile's: "Notes of Phrase Sequencer".
- **One editor for both modules.** For a Phrase Sequencer it shows the letters too. The one you edit has a white line under it, and need not be the one that plays.

## What it shows

- **The title row:** the tile, the letters, Length, Snap, Rows, Below, Hear, and Follow. Snap and Follow mean what they mean for the lanes. Length is a number field in bars. In the boxes Rows and Below, Up and Down pick a choice, and Left and Right go along the title row as everywhere in it. **Open:** this is a proposal, since in a tile Left and Right pick a choice too. The letters show for a tile with two phrases or more, with a white line under the one that is edited. A press on one only edits it ([Phrase Sequencer](phrase-sequencer.md#the-tile)).
- **When it opens,** the phrase starts at the left edge, after a little room where the ring of a first note shows, and at most 8 bars show. The rows are 20 pixels high, or as low as 10 where the phrase needs more of them, so its notes are in view. They grow again as the dock gets taller. A row is whole pixels high, so its edges are sharp. A row under 14 pixels has no room for the notes' names.
- **A selected note** has a ring outside it, with a dark gap between, so the ring reads against any colour of the note. The note that the keys are on has a wider ring in the colour of the focus, and one whole row stays in view on each side of it. While the keys hold it, it has an arrowhead at each end, and the status line says "Holding C4. Arrows move it, Enter lets go". A screen reader hears what each key did.
- **A note above or below the rows in view** has a small triangle at that edge, at its start, green while it sounds. So has a note with less than half of its height in view, in place of the note. Triangles that would touch are one.
- **Beside the keys,** where the rows are too low for names, is the name of the row under the pointer, or else of the note that the keys are on.
- **A strip of the whole loop,** over the ruler, with a window you drag to move the view. It looks as the [patch map](canvas-accessibility.md) does: a sunk well, and a line round what is in view. A sounding note is green in it too, and the "now" line goes over its full height, so you can see where the phrase plays while that is out of view. The window stops at the ends of the loop. **Open:** a click beside the window brings the middle of the view there and takes hold of it, as a click on the patch map does.
- **Follow** is on at first, and works as [for the lanes](automation-lanes.md#the-playhead-and-follow): when the "now" line leaves the view, the view goes on so that the line is at its left quarter. The view never goes on during a drag, which would lose its place. A scroll through time, a zoom, and a drag of the strip turn it off. A scroll of the rows does not. **Open:** a key that goes to a note out of view turns it off too, or the next page would take that note away.
- **In a low dock,** the velocity bars go first, then the strip, then the number fields. *Why this order:* the keys and the number fields set a velocity too, and the wheel and the keys move the view. The number fields are the one way to change a note's place without a drag or a keyboard, so they stay the longest. **Open:** this order is a proposal.
- **A ruler** in bars and beats, a column of keys, and the notes. The "now" line is white. A sounding note is green, and so is its key.
- **Rows:** a [two-way box](panel-widgets.md#two-way-box), All or Scale. Scale shows only the scale's rows. A row with a note always stays, darker, so no note is ever hidden. Rows follow the patch's tuning. Each note of the tuning has a row, from C−1 to G9, and a note between two rows is drawn between them.
  - **With a scale that leaves notes out,** the light keys and rows are in the scale, and the root has a white edge on its key, its name, and the line that counts the octaves. With only the scale's rows, a line stands between all of them, since no darker rows tell them apart, and the line that counts the octaves is stronger. With every note in, the black keys' rows are the dark ones, and the root has its name and its line: C, in a patch without a Scale and Tuning module. A name beside the keys shows only where it fits whole.
  - **With every note in,** as in a patch without a Scale and Tuning module, All and Scale show the same rows.
  - **Notes move by rows.** A drag and the arrows move each selected note by as many rows, so a chord stays in the scale: C, E, and G go to D, F, and A. No row comes or goes until the move ends, so the rest does not jump, and a note goes back to the pitch it had. The Note field goes by semitones, and reaches every pitch. **Open:** this rule is a proposal.
  - **A change of Rows** makes the rows as high as lets the phrase fit, and puts it in the middle where all of it does.
- **Below the notes:** a bar for each velocity, or for each chance. Below, a two-way box, chooses which. A note is also filled up to its chance. The bars of notes that start together stand side by side, the lowest note first. They stand closer where the next note starts soon, or the loop ends, so none passes its start or the end line. In a low dock the notes take the bars' room. A note that does not always play is an outline, filled from below up to its chance, and has no name on it. *Why:* the name would stand half on the fill and half beside it, and the key at the left has it.
- **Number fields** for the selected notes: note, start, length, velocity, and chance. *Why:* every drag needs another way (WCAG 2.2, SC 2.5.7). They stand in a row under the bars, where the dock is high enough for it, and show the note that the keys are on. A change moves all the selected notes by the same amount, as a drag does. No note is drawn or moved past 10,000 quarter notes, by any way, and none is made longer than that. A start is a bar, a beat, and a sixteenth, "2.2.3", with hundredths of a sixteenth after that where there are some. A length is in beats, "1.5 beats", and under a beat a share of a whole note, "1/8". The box takes both, at any length. With several notes selected, "2 notes selected" stands after the last field. *Why:* the fields show one note and change them all.
- **After the end of the loop,** notes stay, dim and silent, on the plain ground of the dock. Drag the end line, or its grip in the ruler, to change the length in whole bars. The drag is one undo step, and Escape puts the length back.

## With a pointer

| Gesture | What it does |
|---|---|
| Drag on an empty place | Draws a note as long as the drag. A click gives one Snap step, or one beat while Snap is Off. The second click of a double-click there keeps the note: the first click drew it, and two quick clicks should not undo what one does. |
| Drag a note, or its end | Moves it, or changes its length. All selected notes change by the same amount. |
| Ctrl held (Cmd on a Mac) | Turns snapping the other way, as in the lanes |
| Shift and a drag on an empty place | Selects with a box: every note it touches, along with those selected before, as Shift and a click add one. Escape puts the selection back. |
| Shift and a click on a note | Adds it to the selection, or takes it away |
| Double-click a note | Removes it |
| Drag a bar under the notes | Sets its velocity, or its chance. All selected notes change by the same amount. With Alt, a drag across draws a ramp. |
| Drag the window on the strip, or click beside it | Moves the view through time |
| The wheel, Shift and the wheel, Ctrl and the wheel | Scrolls the rows, scrolls time, zooms time |

- **A drag is one undo step.**
- **Hear** plays a note as you press, draw, or move it, also while the transport is stopped. It is a switch in the title row, and on at first. *Why:* a player can click through a melody, or walk through it with the arrows, without moving a note.
  - **What plays:** a press on a note, also on a selected one; a note that a drag or a key takes to another pitch; and the note that Left, Right, Up, or Down comes to. Shift and a click plays the note it adds.
  - **What does not:** a note that Shift and a click takes away, a box, Select all, and a press or a key on the velocity bars. A note that moves in time only is not played again, as it would be struck at each step.
  - The note plays at its own velocity, through the tile's own cables, for 0.3 seconds, and ends by itself. It is played beside the phrase, and takes a voice as any note does. **Open:** the 0.3 seconds, and no sound for a move in time, are proposals.
- **Escape** during a drag puts the notes back.
- **A change of Snap moves no notes.**

## With the keyboard

The focus goes from note to note, not from cell to cell, because a long loop has thousands of empty cells. Cmd replaces Ctrl on a Mac. No key needs fn.

| Key | What it does |
|---|---|
| Left, Right | The note before or after, in time. It becomes the selected one. |
| Up, Down | The next higher or lower note that sounds at the same time |
| Shift+Left, Shift+Right | Adds the next note to the selection |
| Ctrl+Left, Ctrl+Right (or Home, End) | The first or the last note |
| `+` or `=` | Adds a note after this one and takes hold of it |
| Enter | Takes hold of the note, or lets go |
| Arrows, while held | One Snap step or one row. With Shift, time steps are 10 times finer. A time step is a sixteenth note while Snap is Off, so with Shift a tenth of that. |
| Alt+Left, Alt+Right, while held | Shorter, longer |
| Delete | Removes the selected notes |
| Ctrl+A, C, X, V, D | Selects all, copies, cuts, pastes, and repeats the selection after itself. |
| Tab | To the bars under the notes, then to each number field |
| Up, Down, on the bars | 1% more or less velocity, or chance. With Shift a tenth of that, and with Ctrl 10%, as on every number box. |
| Space | Plays and stops |
| Ctrl+`=` (or `+`), Ctrl+`-` | While the focus is on the notes or the velocity bars: shows less time, or more, as the wheel with Ctrl does: around the note that the keys are on, or around the middle of the view with none. They are the canvas's zoom keys, and the canvas stays as it is. **Open:** what Ctrl+`0` does here. |
| Escape | Lets go of a note, then goes back to the patch. The dock stays open. In [MIDI learn mode](midi-learn.md#making-a-mapping) and in [Pick mode](scene.md#picking-on-the-canvas), where the editor changes no note, it ends the mode. |

- **Pattern:** the [APG listbox](https://www.w3.org/WAI/ARIA/apg/patterns/listbox/) for choosing several items. *One departure:* there, a key with Space selects. Here Space plays and stops, because a player presses it all the time while writing.
- **The selection stays on its notes** when the phrase changes in another way: by an undo or a redo, or from outside the editor. When one of the selected notes is gone, nothing is selected, and the next arrow goes to the first note. A focus that was in the number fields goes to the notes with it, and a value that was being typed there is dropped with a warning. Escape during a drag gives back the selection that the drag found. *Why:* the next Delete must never remove a note that the player did not choose.
- **A value that is typed in a number field** is set when a press or a key goes on to the notes, as when Tab leaves the field, or when Ctrl+Enter closes the dock.
- **Copy and paste here move notes.** Copy phrase, in the tile's menu, takes the length too.
- **Where copies go.** Pasted and repeated notes come after the selected ones. They move by whole Snap steps, to the first place where they start at or after the end of the selection. With Snap Off they follow at once. *Why whole steps:* a phrase whose last note ends before the line still repeats in time. With nothing selected, as in an empty phrase, pasted notes keep the places they were copied from. The new notes are then the selected ones, so the next Ctrl+D goes on from them. Where a copy would start past 10,000 quarter notes, nothing is added, and the status line says "There is no room after the selected notes". **Open:** this rule is a proposal.
- **The clipboard** holds the notes as a patch writes them, so they go between tiles, windows, and text files. As for [modules](clipboard.md), a cut takes the notes out once the clipboard took them. When the phrase changed before that, they are copied and stay, and the status line says so. With nothing selected nothing happens.
- **Each of cut, paste, and repeat is one undo step.** The status line says what was done: "3 notes pasted."

## What a screen reader says

| Where | Words |
|---|---|
| On entering | "Notes of phrase B, 4 bars, 18 notes." |
| On a note | "A4, bar 2 beat 2 and a half, one eighth long, velocity 50%." |
| With a chance | "B4, bar 2 beat 3, 2 beats long, velocity 70%, chance 60%." |
| In a chord | "C4, bar 1, 4 beats long, velocity 60%. Starts with E4 and C5." |
| After a move | "B4, bar 2 beat 3." |

## When the scale changes

**Drawn notes stay as they are.** To make them follow, put a Pitch Quantiser after the tile. *Why:* a stored pitch is what the player drew, and a change that rewrites it could not be heard before it is done.

## Acceptance criteria

- [x] Each row of the two gesture tables has a headless test, and each drag is one undo step.
- [x] Every value a drag can set can also be set with the keyboard and with a number field (test).
- [x] With Rows on Scale, every note of the phrase has a row (test).
- [x] A change of Snap or of the scale changes no stored note (test).
- [x] The editor of B stays on B while A plays, and while another tile is selected (test).
- [x] With reduced motion, the "now" line moves once a beat, as in the lanes (test).
- [x] While the dock has the focus, none of its keys reaches the canvas: Delete never deletes the tile (test).
- [x] The list changes between a Note Cycle and a Phrase Sequencer, and the focus stays in the dock (`the_list_changes_between_the_two_kinds`). The change to Automation is a criterion of the [lanes](automation-lanes.md#acceptance-criteria).
- [x] With 1,024 notes, the picture stays right while the phrase plays and the view scrolls, zooms and turns its pages (test). It keeps the frame rate ([measurements](../benchmarks/2026-12-28-note-editor-full-phrase.md)).
- [x] By hand: open a phrase of 1,024 notes, and scroll and zoom while it plays.

## Out of scope

- Recording from a keyboard (OQ-15).
- Bends and pressure inside a note.
- Several phrases on top of each other.
