# Chaos Steps

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Applies the logistic map, an iterated map, once per cycle of its phase and holds each new value. Chaos moves it from one settled value, through cycles of 2, 4, and 8, into chaos.

| | |
|---|---|
| ID | `core.pattern.chaos-steps` |
| Version | 1 |
| Family | Modulation |
| Category | Pattern |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Phase** (`phase`) | phase | own phase | The map takes one step each time the phase wraps. With no cable, it runs its own phase at Rate. A cable replaces it. |
| **Reset** (`reset`) | gate | transport reset | A rising edge puts the value back at Start, so the same run plays again. With no cable, the transport's return to bar 1 resets it. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | modulation | unipolar | The value after the last step, from 0 to 1. It holds between steps. |
| **Previous** (`previous`) | modulation | unipolar | The value before the last step. Against Out it draws the map's return map: the parabola, or the few points of a cycle. |
| **Step** (`step`) | gate | unipolar | Fires at each step of the map. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Rate** (`rate`) | 0.01 to 20 Hz, logarithmic | 2 Hz | The own phase's rate: one step per cycle. Ignored while a phase cable is connected. |
| **Chaos** (`chaos`) | 0 to 1 (shown as 0% to 100%) | 100% | The map's r, from 2.8 to 4. Below 17% the value settles; from there it cycles through 2, 4, and 8 values; from about 64% it is chaotic. |
| **Start** (`start`) | 0 to 1 | 0.5 | Where Reset puts the value. Kept just off 0 and 1, where the map would stay for ever. |

## Panel

15 by 6 grid units.

- XY scope: **Previous** (`previous`) across, **Out** (`out`) up
- Knob: **Rate** (`rate`)
- Knob: **Chaos** (`chaos`)
- Knob: **Start** (`start`)
- Light: **Step** (`step`): Flashes at each step of the map.

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use Chaos Steps for a line that can settle, repeat, or never repeat, all with one knob. Each step puts the last value through one line of arithmetic, and holds the result until the next.

**Chaos** decides what comes out:

- **Below about 17%:** one value that stays.
- **From 17%:** two values in turn, a two-note riff.
- **From 54%:** four, and then eight.
- **From about 64%:** a line that never repeats.

**Try this:** play a melody from it, and turn Chaos down slowly from 100%. The line falls into a loop, and the loop gets shorter until one note is left.

## Example patch

A melody from the map, one note per step, with a short envelope on each.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Logistic Riff"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.pattern.chaos-steps@1", params: {"rate": 4.0, "chaos": 0.6}),
        PatchModule(id: 3, kind: "core.level.depth-offset@1", params: {"depth": 0.2}),
        PatchModule(id: 4, kind: "core.pitch.quantise@1"),
        PatchModule(id: 5, kind: "core.osc.oscillator@1", label: Some("Sine")),
        PatchModule(id: 6, kind: "core.mod.envelope@1", params: {"mode": "AD", "attack": 0.005, "decay": 0.2}),
        PatchModule(id: 7, kind: "core.level.amplifier@1", params: {"gain": 0.3}),
        PatchModule(id: 8, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "out"), to: (3, "in")),
        PatchCable(from: (3, "out"), to: (4, "in")),
        PatchCable(from: (4, "out"), to: (5, "pitch")),
        PatchCable(from: (2, "step"), to: (6, "gate")),
        PatchCable(from: (5, "out"), to: (7, "in")),
        PatchCable(from: (6, "out"), to: (7, "level")),
        PatchCable(from: (7, "out"), to: (8, "in")),
    ],
)
```

## Why it works this way

- **It is not random.** Each value comes only from the one before. So the scope, which draws each value against the next, shows one smooth hill and not a cloud.
- **Order comes back inside the chaos.** Near 86% the line suddenly repeats three values. Such windows are part of the mathematics.
- **It plays the same each time.** The transport's return to bar 1 puts the value back at Start.
- **One step for each cycle of its phase.** With nothing in Phase it steps at Rate. Patch in a clock's beat phase, and it steps on the beat.

[Chaos and sensitivity](../learn/chaos-and-sensitivity.md) explains the ideas, and the [design](../design/living-systems.md#iterated-map-mt-mod-11) has every rule.

## See also

- [Attractor](core.pattern.attractor.md), chaos that moves smoothly
- [Slope Detector](core.mod.slope.md), whose Rising gate plays a note only when the value goes up
