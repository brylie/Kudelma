# Phase Warp

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Speeds a phase up and slows it down inside its cycle, along a curve you draw. The cycles still line up.

| | |
|---|---|
| ID | `core.phase.warp` |
| Version | 1 |
| Family | Time and rhythm |
| Category | Phase |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Phase** (`phase`) | phase | bar phase | The phase to bend. With no cable, it follows the bar. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Phase** (`phase`) | phase | unipolar | The bent phase, from 0 to 1. |
| **Trigger** (`trigger`) | gate | unipolar | Fires at the start of each cycle of the input. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Amount** (`amount`) | -1 to 1 | 1 | How much of the curve plays. At 1 it plays as drawn, and at 0 the phase does not change. Below 0 the curve is turned half round, so a slow start becomes a fast one. |

## Panel

15 by 10 grid units.

- Curve: the points of **Curve** (`curve`), read as input and output
- Knob: **Amount** (`amount`)
- Light: **Fired** (`fired`): Flashes each time the trigger fires.

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Put it between a phase and what reads it. The cycle keeps its length, and time inside it speeds up and slows down.

Draw how in the picture. The phase that comes in runs across, and the one that goes out runs up. Where the line is steep, time is fast. Where it is flat, time is slow. A straight line changes nothing.

- **Rush or drag:** drag the middle of the line up or down.
- **Ease in and out:** click the line's middle to add a point, then bend the first half down and the second half up.
- **Swing:** add a point at half height and move it right. The first of two steps is then longer.

The two ends stay at 0 and 1, so the cycles line up. The line and the ring show the phase now. The ring is at the height that goes out, so it leaves the line when **Amount** is not 1.

**Amount** says how much of the curve plays. At 0 nothing changes. Below 0 the curve is turned half round, so a slow start becomes a fast one.

On an oscillator's phase, it changes the tone, because the wave is read unevenly.

**Trigger** fires at the start of each cycle that comes in. Turning **Amount** or drawing never fires it.

## Example patch

A beat's phase drives two hits, and a point that is moved right gives them a swing.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Swung Hits"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.clock@2", params: {"note": "1/4"}),
        PatchModule(id: 2, kind: "core.phase.warp@1", data: {
            "curve": Curve(points: [(0.0, 0.0, 0.0), (0.675, 0.5, 0.0), (1.0, 1.0, 0.0)]),
        }),
        PatchModule(id: 3, kind: "core.gate.euclidean@1", params: {"steps": 2, "hits": 2}),
        PatchModule(id: 4, kind: "core.mod.envelope@1", params: {"mode": "AD", "attack": 0.001, "decay": 0.06}),
        PatchModule(id: 5, kind: "core.osc.noise@1"),
        PatchModule(id: 6, kind: "core.level.amplifier@1"),
        PatchModule(id: 7, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "phase"), to: (2, "phase")),
        PatchCable(from: (2, "phase"), to: (3, "phase")),
        PatchCable(from: (3, "trigger"), to: (4, "gate")),
        PatchCable(from: (5, "out"), to: (6, "in")),
        PatchCable(from: (4, "out"), to: (6, "level")),
        PatchCable(from: (6, "out"), to: (7, "in")),
    ],
)
```

## See also

- [Phase and cycles](../learn/phase-and-cycles.md#bending-a-phase)
- [Phase Mirror](core.phase.mirror.md)
- [Phase Shift](core.phase.shift.md)
