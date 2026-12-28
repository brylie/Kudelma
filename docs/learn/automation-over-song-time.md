# Automation over song time

A phase repeats; a song does not. This explainer shows the difference between reading a curve by a phase and reading it by the song's position, why an automation lane holds its value before and after its points, and the two kinds of lane in Kudelma.

- **Decisions:** [ADR-0077](../adr/0077-a-modules-lanes-over-song-time-edited-in-a-bottom-dock.md), [ADR-0116](../adr/0116-a-lane-may-belong-to-a-control.md). Builds on [ADR-0011](../adr/0011-everything-is-a-module.md) and [ADR-0015](../adr/0015-one-transport-per-patch.md).
- **Specification:** [Automation lanes](../design/automation-lanes.md), [Clock: Position](../design/clock.md#position).

## Two kinds of time

Kudelma's modules mostly follow a **phase**: a number that runs from 0 to 1 and starts again ([phase and cycles](phase-and-cycles.md)). A curve read by a phase repeats each cycle. That is right for an LFO shape, a drum pattern, or a four-bar loop.

A piece also has **song time**: one position that starts at bar 1 and runs to the end, without coming back. The transport keeps it as a count of quarter-note beats since bar 1 ([clock](../design/clock.md#position)). At 120 BPM, five minutes is 600 beats, or 150 bars of 4/4.

A change that happens once over a whole piece, such as a filter that opens over the first minute and closes in the last, belongs to song time. Drawing it on a phase would mean a cycle as long as the song, with every point placed as a share of that length. Changing the song's length would move every point.

## A lane is a curve over song position

An automation lane is a list of points, each at a position in beats, with a value. Between two points the value follows a segment, straight or bent, by the same rule as a drawn curve. At any moment the lane's value is the curve at the song's position.

So the value **belongs to the place.** Bar 64 sounds the same whether the song played into it, jumped to it, or stopped there. This is why jumps have no glide: a glide would make the same bar sound different after a jump.

## Before the first point, after the last

A lane holds the first point's value before it, and the last point's value after it. Think of a fader on a mixing desk: the engineer moves it, lets go, and it stays where it was left. A lane that dropped to 0 after its last point would silence a filter at the end of every piece that ran past the drawing.

## Two kinds of lane

**A lane that moves a control.** Think of a hand on a fader that remembers its moves. The lane sets the control's own value, in the control's own units, so a level is drawn in decibels and a cutoff in hertz. The control moves on screen, and modulation still swings around it. When your real hand takes the control, the lane waits until you give it back.

**A lane that is a signal.** In Kudelma, modules talk through outputs ([ADR-0011](../adr/0011-everything-is-a-module.md)). A lane of an Automation module is an output, from 0 to 1, so it can:

- feed a cable into any input, as an LFO can;
- drive several parameters through assignments, each with its own depth ([modulation without cables](modulation-without-cables.md));
- do both at once.

Which one to use? To move one control, ask the control for its lane. To shape several things with one curve, or to feed an input, use an Automation module. In both cases the patch shows the link: at the control, or at the output. A module has a fixed set of ports, so one Automation module holds eight lanes. The dock along the bottom of the window shows both kinds.

## When the time itself changes

The lanes follow the transport, whatever moves it: a reset, a jump from the ruler, or a DAW host in a plugin. If a lane drives the tempo, it changes how fast the position moves, which the lane reads in turn. The transport computes each position from its last change of tempo, so the sum never drifts, and the tempo follows the lane one buffer late.
