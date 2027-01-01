# Hat

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A hi-hat that closes on a ringing hit. Patch Open to play the pedal.

| | |
|---|---|
| ID | `core.acoustic.hat` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Gate** (`gate`) | gate | 0 | A rising edge plays one stroke. Holding the gate does not lengthen it. |
| **Velocity** (`velocity`) | modulation | 1 | The strength of the stroke, read on the rising edge. Zero skips it. |
| **Open** (`open`) | modulation | 0 | Replaces Open. Raise it to separate the plates. Drop to zero to choke a ringing hit. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio, stereo | bipolar | The complete stroke after the envelope, level and pan. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Tune** (`tune`) | 246.99998 to 589 Hz, logarithmic | 380 Hz | Reference frequency that moves all the metal's resonances together. |
| **Attack** (`attack`) | 0, or 1 ms to 0.1 s, logarithmic | 0 s | Time to rise to full level. Zero lets the whole impact through. |
| **Decay** (`decay`) | 0.005 to 12 s, logarithmic | 1.5 s | Time from full level to silence for the entire hit. The drum may fall silent sooner. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | Volume of the complete hit. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Variation** (`variation`) | 0 to 1 (shown as 0% to 100%) | 50% | How much the next hit can differ in touch and strength. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks a repeatable pattern of small differences between hits. |
| **Position** (`position`) | 0 to 1 (shown as 0% to 100%) | 30% | From the inner bow to the edge of the plate. |
| **Open** (`open`) | 0 to 1 (shown as 0% to 100%) | 0% | Separate the plates. Turn down to close and choke them. |

## Panel

15 by 12 grid units.

- Contour face
- Knob: **Tune** (`tune`)
- Knob: **Attack** (`attack`)
- Knob: **Decay** (`decay`)
- Knob: **Open** (`open`)
- Knob: **Position** (`position`)
- Knob: **Level** (`level`)
- Knob: **Pan** (`pan`)
- Knob: **Variation** (`variation`)
- Number: **Seed** (`seed`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play open and closed hi-hats on one track. A gate or a continuous pedal signal in Open sets the gap between the plates.

**Try this:** Raise Open and trigger a hit. Turn Open down sharply during the ring and listen for the closing tick.

## Example patch

Start the transport. A rhythm plays Hat and a random signal moves Open on each hit.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Hat strokes"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.gate.euclidean@1", params: {"hits": 5.0}),
        PatchModule(id: 3, kind: "core.mod.random@1", params: {"low": -1.0}),
        PatchModule(id: 4, kind: "core.acoustic.hat@1"),
        PatchModule(id: 5, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "trigger"), to: (3, "trigger")),
        PatchCable(from: (2, "trigger"), to: (4, "gate")),
        PatchCable(from: (4, "out"), to: (5, "in")),
    ],
    modulation: [
        PatchModulation(source: (3, "out"), target: (4, "open"), depth: 1.0),
    ],
)
```

## Why it works this way

The plates take energy from each other as they touch. A quick close also knocks them together. A long Decay gives you time to hear this while a stroke rings.

The gate starts a single attack and decay. Shortening Decay fades the entire stroke. Holding the gate high lets the stroke finish.

## See also

- [How struck things ring](../learn/how-struck-things-ring.md)
- [Drum controls](../design/drum.md)
- [Euclidean Rhythm](core.gate.euclidean.md)
