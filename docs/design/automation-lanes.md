# Automation Lanes Specification

Curves drawn over the whole length of a piece, many of them seen together in a dock along the bottom of the window. A lane moves a control, or it is an output of an Automation module.

- **Kind:** living specification.
- **Status:** Agreed. Not built. The five choices marked "Brylie, 2026-12-27" are decided one by one.
- **Decisions behind it:** [ADR-0116](../adr/0116-a-lane-may-belong-to-a-control.md) (a lane may belong to a control), [ADR-0077](../adr/0077-a-modules-lanes-over-song-time-edited-in-a-bottom-dock.md) (a module's lanes over song time, edited in a dock along the bottom). Builds on [ADR-0011](../adr/0011-everything-is-a-module.md) (everything is a module), [ADR-0014](../adr/0014-modulation-without-cables.md) (assignments), [ADR-0015](../adr/0015-one-transport-per-patch.md) (one transport), [ADR-0032](../adr/0032-module-data-in-typed-slots.md) (module data), and [ADR-0053](../adr/0053-module-anatomy-and-face-archetypes.md) (faces and the dock).
- **Use case and requirements:** UC12. FR-LIB-16, FR-LIB-19, FR-LIB-31, NFR-UX-01, NFR-UX-02, NFR-UX-03.
- **Background:** [Automation over song time](../learn/automation-over-song-time.md) explains song position, why a lane holds its value before and after its points, and the two kinds of lane. [Phase and cycles](../learn/phase-and-cycles.md) explains the phase a Curve module reads instead.
- **Prior art:** the conventions this spec keeps or leaves are in the [research snapshot](../research/2026-12-08-automation-lane-conventions.md). Everything below is in our own words and names (ADR-0018).
- **Builds on:** [panel widgets](panel-widgets.md) (the Curve's segment rule, the composite widget's inside, the editor host), [module data](module-data.md#lanes) (the Lanes kind), [clock](clock.md) (position, jumps, Locate), [modulation](modulation.md) (base value and assignments), [MIDI learn](midi-learn.md) (the engine sets a base value), [UI layer](ui-layer.md) (regions, keys, the accessibility tree), [module faces](module-faces.md) (the transfer curve face), [note editor](note-editor.md) (the dock's other content).
- **Issues:** none yet. Related: [#952](https://github.com/brylie/Kudelma/issues/952) (the Curve module), [#281](https://github.com/brylie/Kudelma/issues/281) (the curve editor), [#52](https://github.com/brylie/Kudelma/issues/52) to [#55](https://github.com/brylie/Kudelma/issues/55) (arrangement modules).
- **Code:** none yet.

## Goal

> I am finishing a six-minute track for an album. The pad comes in at bar 9 and goes out at bar 57, so I ask its level for a lane and draw two ramps, in decibels. Over the whole piece I want the filter to open slowly, and the delay to swell in the bridge. I keep the lane I am working on large while the others stay small. Later I have 40 of them, and I still find the one that moves a given knob.

## Words

| Word | Meaning |
|---|---|
| **Song position** | The transport's position, in quarter-note beats since bar 1, in double precision ([clock](clock.md#position)). |
| **Lane** | One curve over song position. It belongs to a control, or to an Automation module. |
| **To wait** | A control's lane waits while the player's hand has the control. |
| **To resume** | The lane gets the control back. |
| **Group** | The lanes of one Automation module: up to 8. |
| **Dock** | The region along the bottom of the window that shows every lane. |
| **Locate** | Moving the transport's position to a chosen place, from the dock's ruler. |

## A control's lane

**Status:** Agreed. Not built.

### What it does

1. **It sets the control's base value,** the one that a hand on the control sets. Assignments and inputs still add on top ([modulation](modulation.md#rules), rule 2). *Why:* the knob then shows what is heard, and the curve has the knob's own units.
2. **A control has at most one lane.**
3. **What may have a lane** is what [MIDI learn](midi-learn.md) can map, and the Transport's tempo. A held button and a control that changes how the patch is built, such as a source's Mode, may not. *Why:* a value set in the engine cannot change the graph.
4. **The curve's height is the control's own travel,** so the line is as high as the control's handle would be. On the Mixer's level, 0 dB is at three quarters. *Why:* a straight line is then what a steady hand on the control does. For a cutoff it is even in octaves.
5. **A switch or a list of choices has steps only,** one row for each choice, and no bends. Each point sets its value from its place on. A whole number has a curve, and rounds.
6. **A lane with no points sets nothing.** Its line is level at the control's value, and a turn of the control moves the line. *Why:* making a lane never changes the sound.
7. **The control moves with the lane,** on its tile and on a panel, and so does the picture on a face. With [reduced motion](../learn/reduced-motion.md) it steps at most every 250 ms.
8. **What a lane does is not an edit.** It adds no undo step and does not mark the patch unsaved. The file keeps the value that the control had before its lane moved it.

### The mark on the control

- **The mark** is a line between two points, at the control's upper left. Its shape tells it apart from the marks of modulation, not its colour. A press goes to the lane: the dock opens, and the lane is large.
- **On a button** the mark stands inside it and is only a sign, because a press is the button's. The way to the lane is then the control's menu.
- **While the lane waits,** the mark is an orange arrow back, and a press on it resumes the lane.
- **Its press area** is at least 24 px at 100% zoom (WCAG 2.2, SC 2.5.8), and does not cover the control's own handle, its modulation arc, or its corner square on a panel.
- **Screen reader:** the control reads "Level 1, −10.0 dB, has a lane", and "lane waits" while it does. The mark is a button, "Go to lane of Level 1" or "Resume lane of Level 1".

### The control's menu

| When | Items |
|---|---|
| The control has no lane | **Automate Level 1**, the first item. It makes the lane, opens the dock, and puts the focus on the lane. |
| It has one | **Go to lane of Level 1**, **Add point here**, **Delete lane** |
| Its lane waits | **Resume lane** too |
| It may not have one | **Automate** is dimmed, and says why |

- The menu opens as every [canvas menu](panels.md#canvas-context-menu) does: a right-click, or Alt+Enter. *Why no shortcut of its own:* Alt+Enter and then Enter is short, and works on a compact keyboard.
- **Add point here** puts the control's value into the lane at the song position, and resumes the lane. *Why:* a player can then set a lane by ear, with no drawing.

### Your hand wins

1. **When a hand turns a control that has points in its lane,** the control takes the hand's value at once, and the lane waits. It is the same on screen, on a panel, by a typed value, and by a MIDI control, and while the transport is stopped.
2. **It waits until the player resumes it** (Brylie, 2026-12-27). Starting, stopping, and a Locate do not end the wait. *Why:* on stage you often need the hand free for the next knob, and nothing may take the first one back.
3. **To resume,** press the orange arrow, Resume on the lane, or Resume lane in the menu. **Resume 2 lanes** in the dock's title bar resumes all that wait. The control goes back to the lane with a glide of 50 ms. The build sets the time by ear.
4. **The curve does not change.** The turn adds no undo step and does not mark the patch unsaved. *Why:* it is playing, not writing. Add point here is the edit.
5. **Waiting is not saved.** A patch opens with every lane playing.
6. **With [Pickup](midi-learn.md#mapping-modes-fr-midi-09),** a MIDI control must first meet the value that the lane plays. Until then the lane goes on.
7. **An assignment's arc is not the control.** Dragging it changes the depth, and the lane goes on.

### What happens when

| Case | The lane |
|---|---|
| The module is deleted | Goes too, in the same undo step. The status line says "Deleted Mixer and 3 lanes". |
| Its lane is deleted | The control stays at the value it has, in the same undo step, so the sound does not jump. |
| The module is copied, cut, pasted, or duplicated | Goes with it: the copy has a lane of its own (Brylie, 2026-12-27). *Why:* a copy should sound the same. A MIDI mapping is dropped, because one hardware control has one target. |
| The module goes into a sub-patch, or the sub-patch is dissolved | Goes with it. Its shown path changes. |
| The control is exposed on the sub-patch's tile | Moves out to the exposed control, since the two are one value. Unexpose moves it back in. |
| It is saved to the library, as a sub-patch or a group | Is left out, at every level, and the status line says so. *Why:* a voice from the library should not begin to move by itself at bar 17 of another song. |
| A patch file is inserted as a sub-patch | Is left out, for the same reason. |
| A stack plays copies of a sub-patch | Moves copy 0, and the others follow, as for a [MIDI mapping](midi-learn.md#rules) (rule 8). |
| The control's shown [range](control-ranges.md) changes | Keeps its values and its sound. Only the scale at its side changes. A point outside the shown range stands at the edge. An [exposed range](sub-patches.md#exposing) is a limit: the lane sets no value outside it. |
| The module is not known to this build | Is kept in the file, and plays nothing. |

### In the engine

1. **The engine sets the value,** from a list that the control thread builds, on the 32-frame grid that a mapped MIDI control uses ([MIDI learn](midi-learn.md#rules), rule 4). *Why:* the output is then the same at any buffer size (AGENTS.md rules 2 and 3), and it works with no screen.
2. **The value at a grid point** is the curve at the song position of that frame, by the rules of [Reading a lane](#reading-a-lane). The parameter's own smoothing follows, as for a knob.
3. **Every writer of a base value shares one order,** so a late report never replaces a newer value.
4. **The value comes back to the screen** through a latest-value table, not a queue that may drop. *Why:* if the last value is lost, the knob on screen is wrong.
5. **The engine knows which lanes wait,** so a MIDI control takes its parameter at the same frame at any buffer size. A swap of the schedule keeps it.
6. **Real time:** nothing here allocates, locks, or waits (AGENTS.md rule 1).

## The Automation module

**Status:** Agreed. Not built.

For a curve that is a signal: into an input, or to several controls by different amounts. To move one control, its own lane is simpler.

- **ID:** `core.mod.automation`, name **Automation**, category Modulation source ([module IDs](port-and-parameter-text.md#module-ids-and-categories)). Catalogue: [MT-MOD-14](../product/module-catalogue.md).
- **Inputs:** none. The module reads the song position from the transport in its context, for each frame ([clock](clock.md#position)). *Why no position input:* the lanes are drawn against the song's ruler, and a cable that moved them off it would make the dock show the wrong place. A position input is listed in [Out of scope](#out-of-scope).
- **Outputs:** `lane1` to `lane8`, labelled "Lane 1" to "Lane 8". Each gives its lane's value, from 0 to 1. An output whose lane is not in use gives 0. The module runs once: its outputs carry one voice.
- **Eight lanes, an exception to one job per module.** Decided by Brylie on 2026-12-13: "Now automation lanes are a different story, and so I think having multiple lanes for drawing automation as well as separate outputs, it makes sense for that one." *Why:* the lanes of a group are drawn together on one timeline in the dock, so they belong together, the case [ADR-0081](../adr/0081-a-module-does-its-job-once.md) allows for copies that work together.
- **Parameters:** none.
- **Data:** one slot, `lanes`, of the [Lanes kind](module-data.md#lanes), saved with the patch.
- **Face:** the [transfer curve](module-faces.md#the-archetypes) archetype, as the Curve module's is ([module faces](module-faces.md), the archetype table: Curve's face is "the value over the whole phase span ... with a white playhead"), with song position as its input. It draws the lanes in use, stacked, each a thin line from the first point of any lane in the group to the last, with the playhead in white. It redraws on change, and the playhead while playing. Under reduced motion the playhead moves once a beat. An **Edit** button on the face opens the dock and moves focus to the group's first lane. The header stays the module's select-and-move handle.
- **Screen reader, on the tile:** "Automation, 3 lanes: Filter sweep, Delay mix, Drum thin. Bar 17." The values are read while the face has focus, at most every 250 ms (ADR-0053).

### Reading a lane

These rules hold for both kinds of lane, except where one says otherwise.

1. **A lane's value at a position** is its curve at that position. Each segment between two points follows the curve's segment rule, the one `Curve::value_at` gives ([panel widgets, Curve](panel-widgets.md#curve)), with the segment's own bend. *Why one rule:* a bend means the same on a lane, a curve, and an envelope drawn alike.
2. **Before the first point** the lane gives the first point's value. **After the last point** it gives the last one's. A module's lane with no points gives 0. *Why hold:* a piece that starts or ends past the drawn part keeps the value the player left, as a fader does.
3. **Two points at one position are a jump.** At that position the lane gives the right point's value, as a curve does.
4. **The position is read for each frame,** or for each grid point by a control's lane, never by adding a step ([clock](clock.md#position)). While the transport is stopped, the position does not move, so each lane holds its value.
5. **A jump of the position** (a reset, a time signature change, a Locate, or a host jump) moves each lane straight to its value at the new place, with no glide of its own. *Why:* the value belongs to the place, and a glide would make the same place sound different after a jump.
6. **A change of the data** is heard from the next buffer, as any data change ([module data](module-data.md#reaching-the-audio-thread)).
7. **Real time.** Each lane keeps the number of the segment it read last and walks from it, so a running song costs O(1) per frame. After a jump it searches by halves: at most 12 compares for 4,096 points. The kept number changes only how fast the value is found, never the value, so the output is the same at any block size (AGENTS.md rule 2). The module allocates nothing and locks nothing (AGENTS.md rule 1).
8. **A lane that drives the tempo.** A lane of the Transport's tempo, or assigned to it, changes how fast the position moves, which the lane reads. The transport's anchor moves on each tempo change ([clock](clock.md#position)), so the position stays computed, not summed. The tempo follows the lane with one buffer of delay, as any Transport parameter does. *Why allowed:* a piece that speeds up over its length is a real use.
9. **Plugins.** In a plugin, the host's transport is the song position (ADR-0015), so the lanes follow the host's song.
10. **Sections chosen by logic do not move song time.** In a song whose parts follow each other by rule ([arrangement](arrangement.md)), a lane still follows the transport's position, not the part. *Why:* a part has no fixed place in the song; a lane that should follow a part belongs on a phase, in a Curve module.

### A port label from module data

**Status:** Agreed. Not built. This is a new rule for every module, and Automation is the first to use it.

1. **A module may declare that an output's shown label comes from its data.** Automation declares it for `lane1` to `lane8`, from the label of the lane with the same number.
2. **One function gives the shown label** of a port: the player's label when the module declares one and it is not empty, otherwise the descriptor's label. The canvas, the inspector, hover text, the modulation matrix, the source badge, the status line, the dock, and the accessibility tree all call it. Nothing else reads a lane's label to name a port. *Why one place:* a label that differs between the tile and the screen reader is a bug a sighted tester never sees.
3. **What a screen reader hears** is the shown label, then the descriptor's label: "Filter sweep, Lane 1". The visible text is the start of the accessible name (WCAG 2.2, SC 2.5.3). Hover text gives both, and the port's description.
4. **The port's ID never changes.** A cable or an assignment names `lane1`, not "Filter sweep", so renaming a lane moves nothing.
5. **The label is cleaned** as a name in a message is ([module data](module-data.md#names)): control characters are removed, and it is cut to 64 characters.
6. **Renaming a lane is an undo step,** because the label is module data: "rename Lane 1 of Drums".

## The dock

**Status:** Agreed. The dock itself is built, with the [note editor](note-editor.md) in it. What lanes add is not built.

The dock is the bottom placement of the editor host ([panel widgets](panel-widgets.md), section "The editor host"; [ADR-0079](../adr/0079-data-editors-live-in-an-editor-host-with-two-placements.md)). The first editor that needs the dock builds it: the lanes, or the [note editor](note-editor.md). The dock shows one of the two at a time, chosen by the list at the left end of its title bar ([where the note editor opens](note-editor.md#where-it-opens)). What lanes add:

### Opening, and the title bar

- **Opening:** Automate or Go to lane on a control, the mark on a control, or **Automation**, a check box item of the toolbar's View menu (APG [Menu](https://www.w3.org/WAI/ARIA/apg/patterns/menubar/) pattern, `menuitemcheckbox`), checked while the dock shows the lanes, as View › Panel is while it is open ([Toolbar](visual-system.md#toolbar)). The Edit button on an Automation module's face opens it at that module's first lane. While the dock shows notes, each of these changes it to the lanes.
- **The title bar** holds, beside the host's own controls:
  - **Add lane** (Secondary).
  - **Resume 1 lane** (Primary), only while a lane waits.
  - **Snap** (a [select list](panel-widgets.md#select-list)).
  - **Show**, a [two-way box](panel-widgets.md#two-way-box): **All lanes**, or **Selected tile**. It is All lanes at first.
  - **Follow**, a [switch](visual-system.md#switches), as in the [note editor](note-editor.md#what-it-shows).

  It is one Tab stop, the APG [Toolbar](https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/) pattern.
- **Selecting another tile changes the dock only with Show on Selected tile.** *Why:* otherwise you lose your place.
- **Tab stops inside the dock,** in order: the title bar, the ruler, the lane list, and the number boxes. The first time the region cycle reaches the dock with the lanes in it, focus goes to the lane list.
- **Inside a lane, Escape steps out one level:** from a grab, from a lane's inside, from a label being typed, then to the lane list. From the lane list it does what the host says. *Why:* Escape already means "step out" inside a composite widget ([panel widgets](panel-widgets.md#shared-rules), rule 4).
- **With no lanes,** the dock says "No lanes yet", "A lane moves one knob while the song plays.", and "Right-click a knob on the canvas and choose Automate, or choose it from a list here." Under it is **Add lane**, with the Primary role.
- **The dock's name** for its region and landmark is "Automation" while it shows the lanes.

### The time axis

- **One ruler** across the top, in bars and beats from the transport's time signature, shared by every lane. A time signature change moves the bar lines, not the points, as for notes ([module data](module-data.md#notes)).
- **A strip over the ruler** shows the whole song, with a window that you drag to move the view. It has the line of the large lane, in grey. *Why one line:* all of them in so little height cannot be read.
- **Zoom and scroll move every lane together.**

  | Input | What it does |
  |---|---|
  | Wheel | Scrolls the lanes up and down |
  | Shift+wheel, or a sideways wheel | Scrolls time |
  | Ctrl+wheel (Cmd on macOS) | Zooms time around the pointer |
  | Ctrl+= and Ctrl+- (Cmd on macOS), while the dock has focus | Zooms time around the focused point, else the playhead |
  | Ctrl+0 (Cmd on macOS), while the dock has focus | Fits the song: from beat 0 to the last point of any lane, and at least 8 bars. With no points it is 64 bars |

  Lanes zoom in time only and scroll up and down on their own (the host's axes per editor). The canvas's own wheel rule does not reach the dock. None of these keys needs fn ([ui-layer.md](ui-layer.md), section 6, rule 13).
- **Zoom limits:** from one beat to the whole song across the dock's width.

### The playhead and Follow

- **The playhead** is a white line at the song position across every lane ("now", ADR-0052), with a dot where it meets each lane in view.
- **Follow** is on whenever a patch opens. While on, the view pages to the playhead when it leaves the view: the playhead goes to the left quarter. A scroll or a zoom by the player turns Follow off. The **Follow** switch in the title bar turns it back on. Follow is a live view mode: it is not saved, and turning it on or off does not mark the patch unsaved. *Why:* where the player is looking now is not part of the piece.
- **Reduced motion:** the playhead moves once a beat, and the view pages with no animation ([reduced motion](../learn/reduced-motion.md)).

### Locate

1. **Clicking the ruler** locates the transport there. With the ruler focused, the arrow keys move a cursor on it and **Enter** locates to the cursor.
2. **Locate is a jump** of the transport, beside a reset and a time signature change ([clock](clock.md#jumps)). The control thread asks for it with `Controller::locate(beats)`, a sibling of `set_tempo`. At the first frame of the next buffer, the transport's anchor moves to that frame and that position, so every later position is computed from the anchor, never summed (ADR-0015). The jump trigger fires once and no skipped bar or beat triggers fire ([clock](clock.md#rules), rule 8). A Note player treats it as a jump ([module data](module-data.md#notes)).
3. **While stopped,** Locate sets the position, and the transport stays stopped. The lanes give their values at the new place.
4. **The place snaps** to the dock's Snap value, as a point does (below). Before beat 0 is beat 0.
5. **With a host or MIDI clock source,** Locate does nothing and the status line says "The host sets the position". *Why:* the host owns the song's position (ADR-0015).
6. **Locate is not an edit:** it is not an undo step, does not mark the patch unsaved, and is not saved, as starting and stopping are not ([files](files.md#what-counts-as-an-unsaved-change)).

### Lanes in the dock

- **The list holds the lanes of controls first,** then a group for each Automation module. It holds every level of the patch.
- **Lanes of one tile stand together.** A new lane goes after the last one of its tile, or at the end. **Move up** and **Move down** in a lane's menu change the order, in one undo step. Moving a tile on the canvas never does. *Why no drag:* on a module's lane, a drag of the header makes an assignment.
- **A control's lane shows two lines:** the control's name, and its tile's name under it. Inside a sub-patch the path stands in front: "Bass voice / Filter".
- **The player can name it:** double-click the name, or press Enter on it. Then "Level 3, Mixer" moves to the second line, and never goes away. *Why:* a name such as "Pad" does not say which control moves.
- **From the lane to its control:** pointing at a lane's name, or focusing it, puts a ring round the control. **Show control** in the lane's menu moves the canvas to it, and opens its sub-patch if needed.
- **A group's name** is its module's tile name, with the path in front. It shows only the lanes in use. A lane is in use when the data holds it ([Lanes](module-data.md#lanes)). Groups stand in the order of the patch file, depth first.
- **A module's lane** is named by its output's shown label, from the one function of [A port label from module data](#a-port-label-from-module-data). Its header shows its **targets**: "→ Multimode Filter Cutoff, Delay Mix". Hovering it shows those links on the canvas, as hovering a source badge does.
- **Dragging from a module's lane header** onto a control makes an assignment, as dragging from the output port does ([modulation](modulation.md#making-an-assignment)), with the same refusals. Escape cancels the drag. A control's lane has no such drag.
- **Stack copies** share one definition's data ([module data](module-data.md#copies)), so they show once.
- **Identity:** a control's lane has the UI ID `dock/automation/`, its module's flat ID, and its parameter's name. A group's is `dock/automation/` and the flat ID; its lane adds `lane/` and its place, 0 to 7; a point adds `point/` and its index ([UI layer](ui-layer.md), section 4). Never the place in the list, so focus and the accessibility tree keep a lane when the order changes.

### Which lane is orange

- **The large lane** has an orange line and orange points, as a value one can change has.
- **A small lane** has a thin grey line and no points. While it is pointed at or focused, it has its orange line and its points.
- **A lane that waits** has a grey dashed line, and an orange level line at the hand's value.
- *Why:* orange says what one changes. Forty orange squares say nothing.

### Add lane and Delete lane

1. **Add lane** opens a list of the controls that may have a lane, by tile, with a search field. Those that have one say so, and choosing one goes to its lane. *Why:* it needs no pointer on the canvas.
2. **A new lane has the focus,** and its line is level at the control's value. Making it is one undo step: "add lane to Level 1".
3. **A group's menu has Add lane too.** It adds a lane to that Automation module, in its lowest free place, with its label field open and empty. When the module is full, the item is dimmed and says so. *Why the lowest free place:* lane `n` always drives output `lane{n}`.
4. **Delete lane** is in the lane's menu and in the control's. On a module's lane it also removes the cables and assignments from its output, in one undo step, and the status line says what went: "Deleted Filter sweep of Drums and 2 assignments". Its group stays, even when it is empty. *Why remove the links:* an output that gives 0 while still wired looks like a bug.

### Lane heights

A lane's height is flexible, with steps for quick changes (Brylie: "flexible height and some stepped collapsing where one can be big and the others smaller").

- **Drag a lane's bottom edge** to any height from 24 px (collapsed, the header only) to 480 px, or the dock's height if that is less. The pointer shows the row-resize shape over the edge.
- **Three steps:** **Large** (160 px), **Small** (40 px), and **Collapsed** (24 px), as style tokens (ADR-0054). **A new lane is Large, and every other lane taller than Small becomes Small** (Brylie, 2026-12-27). Going to a lane from its control does the same.
- **The height button** on a lane header (the single-pointer alternative to the drag, WCAG 2.2 SC 2.5.7), and **Shift+Up** and **Shift+Down** on a focused lane, step to the next step above or below the lane's height, from any dragged height. **The keyboard route for the edge is the step keys.** *Why not the separator pattern:* a focusable edge on every lane would add one more stop to each of up to 64 lanes, which a keyboard or screen reader user must pass, and the three steps cover what a player needs from keys.
- **Focus lane** makes one lane Large and every other lane in the dock taller than Small become Small. Collapsed lanes stay collapsed. It is in the lane's menu.
- **A group collapses** to its header with its disclosure mark, or Left on the group in the lane list (Tree View, below). Right opens it again.
- **Heights and group collapse are view state:** saved with the patch's view, as a module's position is, never in the data slot, and never undo steps. A height is saved in pixels at 100% UI scale. A change marks the patch unsaved, because a save would change the file ([files](files.md#what-counts-as-an-unsaved-change)). *Why no undo step:* heights do not change the sound, and stepping through them while working must not fill the undo history.

### Drawing

| Gesture | What it does |
|---|---|
| Drag from an empty place | A straight ramp from the press to the release (Brylie, 2026-12-27). Points between are replaced. *Why not a line that follows the hand:* over 64 bars a ramp is what one means, and it leaves two points and not fifty. |
| Drag from a level line | A ramp that starts on the line. *Why:* a level line has nothing to bend, and "take the voice out from here" is the most common wish. |
| Click on an empty place | One point |
| Drag a point | Moves it in time and value. It cannot pass its neighbours. |
| Drag a sloping line up or down | Changes its bend |
| Double-click a sloping line | Makes it straight |
| Drag straight up or down | A jump: two points at one place |
| Double-click a point | Removes it |
| Shift and a drag from an empty place | Marks bars, over one lane or several. All points in them are selected, and move together. |
| Shift and a drag of a point or a line | 10 times finer |
| Ctrl held (Cmd on macOS) | Turns snapping the other way |

- **In a lane of steps,** a drag along a row sets that choice from the press to the release. After it, the old value is back.
- **No end points are fixed:** any point can move in time, including the first and the last. *Why:* a lane starts and ends where the player draws.
- **The number boxes** under the lanes are **Bar**, **Value**, and **Bend** for the selected point, and **From** and **To** for marked bars. *Why:* every drag needs another way (WCAG 2.2, SC 2.5.7).
- **The scale** at the side of a large lane has the control's units, or the names of its choices. A module's lane has 0 to 1. A small lane has no scale: its value shows while it is pointed at or dragged.
- **Snap** holds Off, Bar, Beat, and the note lengths 1/2 to 1/16 of the shared note-length list. At first it is Bar, and the app keeps the last choice in its [preferences](preferences.md#format). It snaps time. Values do not snap. The grid is drawn faintly while snapping applies.
- **Past the limit:** a 4,097th point is refused, and the status line says "Filter sweep holds 4,096 points, the most a lane holds".
- **Undo:** one step per gesture or key press, named after the lane: "change lane of Level 1".

### Copy and paste of bars

1. **Ctrl+C, Ctrl+X, Ctrl+V, and Ctrl+D** (Cmd on macOS) copy, cut, paste, and repeat the marked bars, while the dock has the focus.
2. **Paste goes right after the marked bars,** as in the note editor. Mark another place first, and it starts there.
3. **It replaces what is there** (Brylie, 2026-12-27). *Why not push the later bars along:* that would move one lane away from the others.
4. **It goes into the lanes it came from.**
5. **The copy keeps its value at both ends,** so the line outside it does not change. Where the values differ, there is a jump.
6. **Cut leaves a level line** at the value before the marked bars.

### Keyboard and screen reader

- **The lane list is one Tab stop and follows the APG [Tree View](https://www.w3.org/WAI/ARIA/apg/patterns/treeview/) pattern.** The lanes of controls are at its first level. Groups are parent nodes, and their lanes are children. Focus moves inside it, not by Tab.

  | Key | Does |
  |---|---|
  | Up, Down | The previous or next visible group or lane |
  | Right | On a closed group, opens it; on an open group, moves to its first lane |
  | Left | On a group's lane, moves to its group; on an open group, closes it |
  | Home, End; or Cmd+Up, Cmd+Down on macOS and Ctrl+Up, Ctrl+Down elsewhere | The first or the last visible item |
  | Ctrl+Enter (Cmd+Enter on macOS) | Goes inside the lane's curve |
  | Enter | On a lane or a group, opens its name field ([ui-layer.md](ui-layer.md), section 6, rule 13: Enter edits a cell) |
  | Space | Plays and stops |
  | Shift+Up, Shift+Down | The lane's height, to the next step above or below |
  | Alt+Enter (Option+Return on a Mac), Shift+F10, the menu key | The menu: Rename, Focus lane, Height, Add point at playhead, Move up, Move down, Show control, Resume lane, Delete lane; on a group, Add lane and Show module |
  | Escape | Moves focus to the canvas |

- **Departures from the Tree View pattern,** with the reason. Enter renames instead of acting, because a lane has no default action, and renaming is what the matrix's Enter does. Type-ahead is left out, as in our menus, because a letter could later be a command. Space plays and stops, as in the note editor, because a player presses it all the time while writing.
- **Inside a lane's curve:**

  | Key | Does |
  |---|---|
  | Left, Right | The point or line before or after |
  | Enter | Takes hold of it, or lets go |
  | Left, Right, while held | One Snap step. With Shift, 10 times finer |
  | Up, Down, while held | The value by one step of the control, or the bend. With Shift, 10 times finer |
  | `+` or `=` | Adds a point at the middle of the selected line, or after the selected point, and takes hold of it |
  | Delete | Removes the selected points |
  | Shift+Left, Shift+Right, not held | Marks one bar more or fewer |
  | Space | Plays and stops |
  | Escape | Lets go, then returns to the lane in the list |

- **The ruler** follows the APG [Slider](https://www.w3.org/WAI/ARIA/apg/patterns/slider/) keys for its cursor: Left and Right by the snap step, Up and Down by a bar, Home and End (or Cmd or Ctrl with Left and Right) to the song's ends. Its value text is "Bar 17, beat 3". **Departure:** moving the cursor does not locate; Enter does. *Why:* an arrow press must not make the music jump.
- **What a screen reader hears:**
  - A control's lane: "Pad, lane of Level 3, Mixer, 3 of 8, Large, −10.0 dB at bar 49". With "waits" when it does.
  - A group: "Drums, Automation, 3 lanes, expanded".
  - A module's lane: "Filter sweep, Lane 1, Drums, 9 of 16, Small, 0.42 at bar 17, drives Multimode Filter Cutoff".
  - A point: "point 5 of 120, bar 17 beat 3, 0.0 dB".
  - The value at the playhead is read while the lane has focus, at most every 250 ms, and never pushed to a live region (ADR-0053).
- **Collapsed lanes stay in the tree.** A closed group has `aria-expanded` false. Nothing is removed from the tree to hide it.

### Drawing and cost

- **Lanes build their GPU data** when their points, the zoom, or the scroll change, never per frame. Only the playhead and its dots move while playing ([panel widgets](panel-widgets.md#shared-rules), rule 7).
- **Only points in view are drawn.** A lane finds its first point in view by halves. 64 lanes of 4,096 points cost what the points on screen cost.
- **Controls that move** cost a redraw of their tile. The build measures it with many lanes playing.
- **Faces behind the dock** redraw only on change (ADR-0053).

## Rules

1. **A lane moves one control, or it is an output.** The control or the output shows it. *Why:* the patch must show every link.
2. **The value belongs to the place.** A lane's value is a function of the song position and its data only. The one exception is a lane that waits: the hand has the control. *Why:* the same bar sounds the same after a jump, a stop, or a reload (AGENTS.md rule 3).
3. **The hand wins,** and the lane never takes a control back by itself. *Why:* on stage nothing may take a knob out of your hand.
4. **Making a lane, or deleting one, never changes the sound at that moment.** *Why:* a player tries it while the song plays.
5. **Lane `n` of a module always drives output `lane{n}`.** Adding or deleting a lane never moves another one. *Why:* a cable or an assignment never silently changes what it reads.
6. **Lane heights, group collapse, and Show are saved with the patch's view. The dock's height and Snap are kept in the app's [preferences](preferences.md#format).** Follow and waiting are live, and are not saved. *Why:* the first ones belong to the lanes of the piece, and the next two are how the player likes to work ([ADR-0118](../adr/0118-the-note-editors-height-and-snap-are-app-settings.md)). A patch opens with the dock closed.
7. **The dock arranges nothing.** It holds no sections, clips, or tracks. *Why:* ADR-0011: what plays when is patched.

## In the patch file

A list `lanes` stands beside the MIDI mappings on each level, so a lane inside a sub-patch is a part of its definition. A module's lanes are module data, written as [module data](module-data.md#in-the-patch-file) says. The dock's Show is saved beside the module positions. This is a sketch: the editor host's field names decide, and the build matches them.

```ron
Patch(
    version: 1,
    lanes: [
        (target: (3, "level3"), label: "Pad", height: 160.0,
            points: [(0.0, 0.1), (96.0, 1.0), (192.0, 0.32, -0.4), (224.0, 0.0)]),
    ],
    modules: [
        PatchModule(id: 9, kind: "core.mod.automation@1", position: Some((0.0, 600.0)),
            lane_heights: {0: 160.0, 2: 24.0}, lanes_collapsed: true,
            data: { /* the Lanes value, as module data says */ }),
    ],
)
```

- **A point is a beat, a value, and a bend.** The bend is left out at 0. The value is written as the file writes that parameter: a number, as a gain for a level, or a choice's name ([ADR-0092](../adr/0092-a-patch-file-names-a-choice.md)). *Why not 0 to 1:* a value then still means the same when a parameter's range or its list of choices grows.
- **Between two points** the curve is drawn in the control's travel, not in the file's numbers: each value goes to its place from 0 to 1 over the parameter's whole range, by the parameter's own mapping ([modulation](modulation.md#rules), rule 3), bends there, and goes back.
- **The order of the list** is the order in the dock. An empty list is left out, and a file without one loads as before.
- `label` is cleaned as [a name in a message](module-data.md#names) is, and left out when empty.
- `height` and `lane_heights` are left out for a Small lane. `lane_heights` is keyed by the lane's place in its module, 0 to 7. `lanes_collapsed` is left out when the group is open.
- **A lane whose control is gone** is left out, with a message. A second lane of one control is left out too.

## Acceptance criteria

The automated ones are tests; the others are manual checks listed in the pull request.

A control's lane:

- [ ] A lane sets the base value, and an assignment on the same control adds on top (engine test).
- [ ] A render of a patch with lanes on a level, a cutoff, a switch, and the tempo is bit-identical at block sizes 1, 77, and 512, with a Locate and with a MIDI control that takes one of them (engine test).
- [ ] Nothing in it allocates on the audio thread, also after a jump and at a swap (`no_alloc` test).
- [ ] Making a lane changes no sample of the output, and neither does deleting one while the transport is stopped (engine test).
- [ ] A turn on screen, on a panel, by a typed value, and by a MIDI control makes the lane wait, while playing and while stopped. A Pickup takes it only when it meets the value (tests).
- [ ] A waiting lane goes on waiting after a stop, a start, a Locate, and a swap, and plays again after each way to resume (tests).
- [ ] Playing a song, turning a control that has a lane, and resuming add no undo step and do not mark the patch unsaved. The saved file is the same before and after (test).
- [ ] Each row of [What happens when](#what-happens-when) has a test.
- [ ] A control that may not have a lane has Automate dimmed, with a reason (headless `Ui` test).
- [ ] The mark opens the lane, its press area is at least 24 px at 100% zoom, and it covers no handle, arc, or corner square, on every kind of control (canvas test, and a look at the module sheets).
- [ ] The control's name for a screen reader says that it has a lane, and that the lane waits (headless `Ui` test).

The dock:

- [ ] Each row of the [Drawing](#drawing) table has a headless test, and each gesture is one undo step. Every value a drag can set can also be set with the keyboard and with a number box (tests).
- [ ] Copy, cut, paste, and repeat follow the six rules, over one lane and over several (tests).
- [ ] From an empty patch with one Mixer, Add lane makes a lane with no pointer on the canvas (headless `Ui` test).
- [ ] A new lane is Large, and every other lane taller than Small becomes Small. Going to a lane from its control does the same (headless `Ui` test).
- [ ] Only the large lane, and a small one that is pointed at or focused, has orange and points (canvas test).
- [ ] Show on Selected tile shows only that tile's lanes, and All lanes keeps the place in the list when another tile is selected (headless `Ui` test).
- [ ] Moving a tile changes no lane's place in the list. Move up and Move down do, and a lane keeps its UI ID (headless `Ui` test).
- [ ] The dock's list changes between the lanes, a Note Cycle, and a Phrase Sequencer, and the focus stays in the dock (headless `Ui` test).
- [ ] While the dock has the focus, none of its keys reaches the canvas: Delete never deletes the tile (test).
- [ ] Deleting a module's lane removes its points, label, cables, and assignments in one undo step, and the status line says how many links went (test).
- [ ] A module's lane header lists its targets; dragging from it onto a control makes the same assignment as a drag from the port, and onto a control at another level makes none (headless `Ui` tests).
- [ ] Snap: a drag and a ruler click snap to the chosen value; Ctrl or Cmd turns snapping the other way (headless `Ui` test).
- [ ] Focus lane, by the menu, makes the lane Large and every lane taller than Small become Small, and leaves collapsed lanes collapsed (headless `Ui` test).
- [ ] Heights, group collapse, and Show survive a save and reopen; changing them makes no undo step and marks the patch unsaved. Follow is on after every open, and turning it off marks nothing unsaved (test with a temporary file).
- [ ] With 64 lanes of 4,096 points playing and the dock open, `kudelma-app --measure --bench-seconds 10` reports a frame rate within 10% of the same patch with no lanes ([commands](../dev/commands.md)) (manual check, numbers in the pull request).

Both kinds, and the Automation module:

- [ ] The registry has `core.mod.automation` with outputs `lane1` to `lane8` and one Lanes slot, and its module text passes the text checks (registry test).
- [ ] A lane's value at points, between points at bends of -1, 0, and 1, before the first point, after the last, and at a jump equals `Curve::value_at`'s segment rule and the hold rule (kudelma-core tests).
- [ ] Reading with the kept segment number equals reading by halves at every position, for rising positions and for seeded random jumps (kudelma-core test).
- [ ] Reference renders of three lanes, with a tempo change and a Locate given to the harness as transport changes, are bit-identical at block sizes 1, 77, and 512; the changes land on the same frame at each size ([module test harness](module-test-harness.md), rule 4).
- [ ] The module allocates nothing in `process`, also after a jump (`no_alloc` test).
- [ ] A Locate moves the anchor at the next buffer's first frame; the position after it is computed from the anchor; the jump trigger fires once and no skipped bar trigger fires (engine tests, with a stopped and a running transport).
- [ ] With a host source, Locate changes nothing and the status line says why (test).
- [ ] The shown label of a lane's output is the player's label on the tile, in the inspector, in the matrix, in hover text, and in the accessibility tree, all from one function, and the descriptor's label when the label is empty (headless `Ui` tests).
- [ ] Undoing a Delete lane brings back the lane, its label and points, and every cable and assignment of its output, at the same depths; redo removes them again (test).
- [ ] A Lanes value past its limits is cut to fit as [module data](module-data.md#lanes) says, with a message; a 4,097th point is refused with the status line above (tests).
- [ ] Renaming a lane keeps its cables and assignments and changes its name on the tile, in the dock, and in the matrix (headless `Ui` test).
- [ ] A time signature change moves the ruler's bar lines and no point (test).
- [ ] Follow pages to the playhead, a scroll or zoom turns it off, and the toggle turns it on (headless `Ui` test).
- [ ] The ruler's keys move its cursor without locating, and Enter locates (headless `Ui` test).
- [ ] With the Automation dock open, the region cycle reaches it as the editor host's section says, and lands on the lane list the first time (headless `Ui` test).
- [ ] Escape steps out of a grab, a label being typed, and a lane's inside in turn, back to the lane list (headless `Ui` test).
- [ ] The lane list's keys of the table above, including the no-fn routes for Home and End (headless `Ui` test).
- [ ] Each lane and point has the name and value text above in the accessibility tree; collapsed lanes stay in it (headless `Ui` test).
- [ ] Dragging a lane's bottom edge sets any height from 24 px to the maximum; the height button and Shift+Up and Shift+Down step to the next step above or below from a dragged height (headless `Ui` test). The height button, a single click, is the pointer alternative to the drag that WCAG 2.2 SC 2.5.7 asks for.
- [ ] A group collapses and opens by its mark and by Left and Right; its lanes stay in the accessibility tree with the group's `aria-expanded` false (headless `Ui` test).
- [ ] A collapsed lane shows only its header and still takes focus and the lane list's keys (headless `Ui` test).
- [ ] Double-clicking a label and pressing Enter on a lane open the same field; typing and Enter rename in one undo step; Escape keeps the old name (headless `Ui` test).
- [ ] A lane's GPU data is not rebuilt while only the playhead moves (canvas test).
- [ ] Under reduced motion the playhead moves once a beat (test).
- [ ] With VoiceOver and with NVDA, the dock is announced as the Automation region, and a lane, a point, and the ruler read as above (manual check).
- [ ] The Automation module's sheet is drawn and looked at ([module view](../dev/module-view.md)) (manual check).

## Limits and sizes

- **A control's lane** holds up to 4,096 points, as a module's does.
- **A Lanes slot** holds 8 lanes of up to 4,096 points ([module data](module-data.md#lanes)).
- **Each lane is stored on its own,** so a gesture's undo step and its swap copy only the lane it changed: at most 64 KB. The 200 steps of the history ([undo](undo.md#memory)) then hold at most about 26 MB of lanes, each step's before and after counted.
- **In memory,** a point is 16 bytes (an `f64` position, an `f32` value, an `f32` bend). A full module is 8 × 4,096 × 16 = 524,288 bytes, 512 KB, plus its labels. 64 full lanes are 4 MB.
- **In the patch file,** a point takes up to about 50 bytes written in full precision, and a snapped point such as `(256.0, 0.9, 0.4), ` about 20. A full module is at most about 1.6 MB of text, and about 650 KB when snapped. The 64 MB patch limit ([files](files.md#when-something-fails)) holds about 40 full modules in the worst case.
- **The 64 MB patch limit is the only limit** on how many lanes a patch holds.
- *Why 4,096:* at 120 BPM it is about seven points a beat over five minutes, or one a beat over 34 minutes.

## Out of scope

Named so they are not built by accident.

- Writing a lane by moving a control while the song plays. It would fit here later: the hand already has the control, and the moves would go into the same lane.
- A line that follows the hand while drawing.
- Pasting bars into another lane, and stretching them.
- Resuming a lane from a MIDI control.
- A module that sets the controls of others, such as Scene in the [catalogue](../product/module-catalogue/structure-arrangement-and-state.md). What a Scene does to a control that has a lane is decided before lanes are built.
- Lanes on the depth of an assignment.
- Markers and named sections on the ruler.
- A `position` input, to drive the lanes from another time than the song's.
- A loop range on the transport.
- Moving a module's lane to another group.
- Lane values for each voice.
- An arranger of clips, tracks, or sections. ADR-0011 rules it out.

## Decisions

| Question | Decision | Where |
|---|---|---|
| When you turn a control that has a lane (Brylie, 2026-12-27) | The lane waits until you resume it. Rejected: it takes the control back when you let go | [Your hand wins](#your-hand-wins) |
| A drag on a lane (Brylie, 2026-12-27) | A straight ramp. Rejected for now: a line that follows the hand | [Drawing](#drawing) |
| Copying a module (Brylie, 2026-12-27) | The copy has copies of its lanes | [What happens when](#what-happens-when) |
| A new lane's height (Brylie, 2026-12-27) | It opens large, and the others go small | [Lane heights](#lane-heights) |
| Paste over bars that have a line (Brylie, 2026-12-27) | It replaces them. Rejected: it pushes the later bars along | [Copy and paste of bars](#copy-and-paste-of-bars) |
| A module's lanes and ports | 8 lanes for each Automation module, each its own output. Rejected: a bundle, hidden ports | [The Automation module](#the-automation-module), ADR-0077 |
| Eight lanes under ADR-0081 (Brylie, 2026-12-13) | Kept as an exception: the lanes are drawn together on one timeline | [The Automation module](#the-automation-module) |
| A port's label from data | A rule of its own, one function for every view | [A port label from module data](#a-port-label-from-module-data) |
| Escape in the dock | Steps out; the dock is non-modal and does not close on Escape | [Opening](#opening-and-the-title-bar) |
| Follow | A live view mode: on at every open, not saved, no unsaved mark | [The playhead and Follow](#the-playhead-and-follow) |
| The Curve module and the dock (Brylie, 2026-12-08) | The Curve module edits in the larger view, not in the dock | ADR-0079 (the editor host) |
| What the dock shows | The lanes, or the notes of a Note Cycle or a Phrase Sequencer, one thing at a time | [ADR-0111](../adr/0111-a-note-cycle-plays-one-phrase.md) |

## Open points

None.
