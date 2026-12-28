# ADR-0120: A picture shows, and its controls set

- **Status:** Accepted
- **Date:** 2026-12-28
- **Supersedes:** [ADR-0053](0053-module-anatomy-and-face-archetypes.md) in part: in "Colour follows ADR-0052", the words "Orange is a handle". [ADR-0055](0055-a-face-handle-steps-as-its-knob-twin.md) in part: in "A musical step is new work", the words "a handle on SVF's cutoff moves 1% of its 20 Hz to 20 kHz range per arrow, about 1.2 semitones". Everything else in both still holds: a handle still has a twin, and still steps as its twin does.
- **Related requirements:** FR-CANVAS-14 (module faces), NFR-UX-01 (keyboard and focus), NFR-UX-06 (screen readers), NFR-UX-08 (accessibility floors)
- **Related decisions:** [ADR-0052](0052-signal-colour-and-shape.md) (signal colour and shape), [ADR-0107](0107-the-canvas-draws-an-image-for-the-fractal.md) (the fractal's image)
- **Specification:** [Module faces, Which faces have a handle](../design/module-faces.md#which-faces-have-a-handle) and [The look of a handle](../design/module-faces.md#the-look-of-a-handle); [Living systems](../design/living-systems.md)
- **Decided by:** Brylie, 2026-12-27.

## Context

Many module faces had orange dots, called handles, that a player could drag. Each one set a parameter that also has a control under the picture (ADR-0053).

The dots covered the pictures they stood on. Where two came close, one had to move aside, with a line back to its true place, and each new face needed rules for that. A picture is small, so a drag in it is less exact than the knob right beside it. And the dot did nothing that the control did not do. So a player had two places for one value, and a picture that was harder to read.

In a few pictures the drag is worth more than the control: where the player aims at a place that one knob cannot show.

## Options considered

1. **Keep a handle wherever a parameter has a place in the picture.** Every value can be dragged. But the pictures stay covered, and the rules for handles that meet grow with each face.
2. **Hide the dots until the pointer is in the picture.** The picture is clean at rest. But the dots still cover it when the player looks closely, which is when the pointer is there, and the two places for one value stay.
3. **No handles at all.** One rule with no exception. But on an equaliser the player then looks for one band among many knobs, and finds a place on a map with two knobs.
4. **No handles, except where the picture is the better control.** Four faces keep something to take hold of, each in the form that suits its picture.

## Decision

Option 4. A picture shows, and the controls beside it set. Four faces have something that a player takes hold of:

- **EQ** keeps a dot for each section. The dots show only while the pointer or the keys are in the picture.
- **The Envelope** has no dot. The player drags the parts of the line itself: a stage left and right for its time, and the flat part up and down for the sustain level.
- **Escape-Time Fractal** and **Drifting Cells** have a reticle on the place the player picks. It always shows, because it is the value itself, and its middle is open, so the place stays in view.

A handle is orange only while it is pointed at, dragged, or chosen with the keys.

What a player draws or picks in the picture itself is not a handle in this sense, and does not change: the points of a curve, a drawn envelope, the steps of a grid, the notes in the note editor, the root on a scale's keys, and the two ends of a range.

## Consequences

- **No value is lost.** Every handle had a control beside it (ADR-0053), so each value can still be set by pointer, by keyboard, and by a screen reader.
- **A face with no handle is still a focus stop** that reads its state. It names the values it says and follows in a list of its own.
- **The pictures get simpler rules.** A dot no longer needs to move aside for another one, wait at the end of an axis, or snap to a note length.
- **A player who dragged in a picture uses the control under it.** Release notes say so.
- **A new Escape-Time Fractal starts at X 0.44, Y 0.10,** on the edge of the set, where all four outputs do something. A saved patch keeps its place, through an upgrade step.
- **A new face has no handle.** To give it one takes a new decision, with a reason why the picture is a better control than the knob.
