# Mute

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

Silences a signal while its button is on, with a short fade so it never clicks. While a cable is in the gate, the gate decides instead.

| | |
|---|---|
| ID | `loom.route.mute` |
| Version | 1 |
| Family | Level and routing |
| Category | Route |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **In** (`in`) | audio | 0 | The signal to pass or silence. |
| **Mute gate** (`gate`) | gate | 0 | While a cable is in it, the gate decides over the button: high mutes, low plays. Pulled, the button decides again. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio | bipolar | The signal, or silence while muted, faded between the two. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Mute** (`mute`) | Off or On | Off | Silences the signal. While a cable is in the gate, the gate decides instead. |
| **Fade** (`fade`) | 0, or 1 ms to 1 s, logarithmic | 0.005 s | The time a mute takes to fade in or out, as a linear ramp. At 0 it is instant, which clicks on audio. |

## Panel

6 by 3 grid units.

- Toggle: **Mute** (`mute`)
- Knob: **Fade** (`fade`)

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->

## When to use it

Use it to silence a part on stage without a click. The button mutes by hand. While a cable is in the **Mute gate**, the gate decides instead: high mutes and low plays, so a sequencer or an LFO can mute on time. Pull the cable and the button decides again, as with Transport's **Run**.

**Fade** is a short straight ramp, 5 ms by default, long enough that nothing clicks and short enough to sound instant. While the signal is fully muted, the output is exactly 0.

## Example patch

A saw that an LFO mutes for part of each cycle.

```ron
Patch(
    version: 1,
    metadata: Metadata(name: "Muted by an LFO"),
    modules: [
        PatchModule(id: 1, kind: "loom.osc.saw@1"),
        PatchModule(id: 2, kind: "loom.mod.lfo@1", params: {"rate": 2.0}),
        PatchModule(id: 3, kind: "loom.route.mute@1"),
        PatchModule(id: 4, kind: "loom.level.amplifier@1", params: {"gain": -12.0}),
        PatchModule(id: 5, kind: "loom.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "out"), to: (3, "in")),
        PatchCable(from: (2, "out"), to: (3, "gate")),
        PatchCable(from: (3, "out"), to: (4, "in")),
        PatchCable(from: (4, "out"), to: (5, "in")),
    ],
)
```

## See also

- [Mixer](loom.mix.mixer.md)
- [Triggers and gates](../learn/triggers-and-gates.md)
