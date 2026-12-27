# ADR-0116: A lane may belong to a control

- **Status:** Accepted
- **Date:** 2026-12-27
- **Related requirements:** FR-LIB-16, FR-LIB-31, FR-MIDI-02
- **Related decisions:** [ADR-0014](0014-modulation-without-cables.md) (modulation without cables), [ADR-0015](0015-one-transport-per-patch.md) (one transport), [ADR-0079](0079-data-editors-live-in-an-editor-host-with-two-placements.md) (the dock), ADR-0113 (a module may set the controls of other modules, not on main yet)
- **Supersedes:** [ADR-0011](0011-everything-is-a-module.md) in part: "Every feature of LoomDSP is a module in the graph.", and "drawn curves" in its list of modulators that are modules. A curve that moves one control over the song is a part of that control, as its value and its MIDI mapping are. Everything else in it still holds, also "There is no arranger timeline": the lanes move controls, and hold no clips, tracks, or sections.
- **Supersedes:** [ADR-0077](0077-a-modules-lanes-over-song-time-edited-in-a-bottom-dock.md) in part: "the dock is one module's editor, and the lanes reach the patch only through outputs", and "The dock numbers lanes across all Automation modules, and Add lane makes a new Automation module when the last one is full." Both now hold only for the lanes of an Automation module, and Add lane asks for a control. Everything else in it still holds.
- **Specification:** [Automation lanes](../design/automation-lanes.md)

## Context

The most common wish in a long piece is simple: bring this voice in at bar 9, and take it out at bar 57. In ADR-0077 that takes an Automation module, a lane, an assignment from the lane's output to the Mixer's level, and a depth. The curve is drawn from 0 to 1, and not in decibels. The level's own knob stands still while something else moves the sound.

ADR-0077 turned down lanes without outputs. Its reason was that an assignment's source must be an output, and that a second kind of source makes hidden routing harder to find.

## Options considered

1. **Automation modules only,** with a command that makes the module, the lane, and the assignment in one step. Nothing new in the engine. But the curve still has no units, the knob still stands still, and the canvas fills with modules that only hold curves.
2. **A lane as a second kind of assignment source.** It adds to the knob's value, so what is heard is the sum of two things in two places. It is what ADR-0077 turned down.
3. **A lane that sets the control's own value,** as a mapped MIDI control does. The curve has the control's units, and the control moves with it. The engine needs a list of lanes, and a rule for who has the control when a hand and a lane both want it.
4. **Option 3 in place of the Automation module.** One kind of lane. But a drawn curve could then not be a signal: it could not feed an input, or move several controls by different amounts.

## Decision

Option 3, beside the Automation module.

1. **A lane may belong to a control.** It has no module, no output, and no cable. A control has at most one.
2. **It sets the control's base value,** the one that a hand sets. Modulation still adds on top.
3. **The control shows its lane.** It moves with the lane, and it has a mark that leads there. *Why:* this answers the worry about hidden links. The link shows at the control itself.
4. **The hand wins.** When a hand or a MIDI control turns a control that has a lane, the lane waits until the player gives the control back. *Why:* on stage nothing may take a knob out of your hand.
5. **A lane goes where its module goes:** into a copy, a sub-patch, and the undo history. The library leaves lanes out. *Why:* a copy should sound the same, but a voice from the library should not begin to move at bar 17 of another song.
6. **The Automation module stays,** for a curve that is a signal. Its lanes stand in the same dock.

## Consequences

- **A voice in and out is two drags,** in decibels, with no module and no cable.
- **The engine gains another writer of base values,** beside the hand, a mapped MIDI control, and a module that sets controls (ADR-0113). A hand or a MIDI control makes the lane wait. What such a module does to a control that has a lane is decided before lanes are built. The engine sets them itself, on the grid that mapped MIDI controls use, so the output is the same at any buffer size and works with no screen.
- **The patch file gains a list of lanes** on each level, beside the MIDI mappings. A file without it loads as before.
- **What a lane does is not an edit:** playing a song adds no undo step and does not mark the patch unsaved.
- **Many controls may move at the same time.** The cost of drawing them must be measured.
- **The Lanes data kind stays** for the Automation module. The lanes of controls use the same points and bends.

## Prior art

Drawing the moves of a control under a ruler in bars is a common idea in studio software. We take only that general idea, and design the lanes from our own needs (ADR-0018). ADR-0077 has the research.
