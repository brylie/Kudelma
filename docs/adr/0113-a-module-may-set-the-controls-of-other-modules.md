# ADR-0113: A module may set the controls of other modules

- **Status:** Accepted
- **Date:** 2026-12-27
- **Related requirements:** FR-LIB-23
- **Related decisions:** [ADR-0001](0001-lock-free-control-audio-boundary.md) (two threads), [ADR-0011](0011-everything-is-a-module.md) (everything is a module), [ADR-0022](0022-copies-take-state-from-the-running-instance.md) (state on a swap), [ADR-0032](0032-module-data-in-typed-slots.md) (module data)
- **Refines:** [ADR-0014](0014-modulation-without-cables.md). Modulation still adds to a control and never sets it. This adds a second way for a module to reach a control, which sets it.
- **Specification:** [Scene](../design/scene.md)

## Context

A Scene stores the values of chosen controls and brings them back, at once or over some bars. So one module has to change the controls of others.

Nothing in the engine lets a module do that. A cable reaches only an input. Modulation adds to the value of a control, and does not move the knob. A MIDI control change sets the value and moves the knob, but it comes from outside the patch.

## Options considered

1. **The controller sets the values.** The module sends an event to the control thread, which edits the patch, again and again during a morph. The engine does not change. But the time of a change then depends on the buffer size and on how busy the computer is, so the same patch does not give the same output twice.
2. **Modulation.** A scene is a set of depths. There is no new path. But depths add to each other, so two scenes give a sum and not one or the other. The knobs do not show what is heard, and a save does not keep it.
3. **The engine sets the values.** The Scene has a list of controls, its targets. The engine sets their values when the module asks, as it does for a mapped MIDI control. It needs a new list in the engine, a way back to the screen, and rules for two writers of one control.

## Decision

Option 3.

1. **A module may set the base value of another module's control.** The base value is the one that a hand on the knob sets. Modulation still adds on top.
2. **Only through a list of targets that the player made.** The list is saved in the patch, beside the MIDI mappings. *Why:* the player can see and change what a module reaches, and the names in the list can follow a copy and paste.
3. **Only on the module's own level of the patch.** To reach into a sub-patch, expose the control, as for modulation. *Why:* a sub-patch stays a closed box.
4. **Only a control that a MIDI control could be mapped to,** and never one that starts such a change itself. *Why:* a value set in the engine cannot change the graph. And two modules that start each other have no clear end.
5. **The last writer has the control.** The writers are the hand, a MIDI control, and each module with the control in its list. A module that loses a control lets it go until it is asked for its next change. *Why:* the person on stage has the last word.
6. **The engine sets the values,** from a list that the control thread builds. *Why:* the change is then at the same frame at any buffer size, and it works with no screen.
7. **The new values come back to the patch,** and the last one always arrives. *Why:* the knob on screen and the saved file must have the value that is heard.

## Consequences

- **The engine gains a third writer of base values,** after edits and mapped MIDI controls. All three follow one order, so an old value that comes back late never replaces a newer one.
- **The patch file gains a list.** A file without it loads as before.
- **Undo has to leave out the values that a module sets,** as it leaves out those of a MIDI control. If it did not, any other edit during a morph would record them.
- **A knob can now move by itself.** The screen has to show which module moves it.
- **Other modules can use the same path,** such as one that blends scenes by position. Each needs a specification of its own.

## Prior art

Instruments and mixing desks have long stored settings under a button and recalled them. We take only that general idea, and design the path from our own rules (ADR-0018).
