# Ride

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A heavier cymbal with a clear stick attack and a ringing bell.

| | |
|---|---|
| ID | `core.acoustic.ride` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Gate** (`gate`) | gate | 0 | A rising edge plays one stroke. Holding the gate does not lengthen it. |
| **Velocity** (`velocity`) | modulation | 1 | The strength of the stroke, read on the rising edge. Zero skips it. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio, stereo | bipolar | The complete stroke after the envelope, level and pan. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Tune** (`tune`) | 169 to 403 Hz, logarithmic | 260 Hz | Reference frequency that moves all the metal's resonances together. |
| **Attack** (`attack`) | 0, or 1 ms to 0.1 s, logarithmic | 0 s | Time to rise to full level. Zero lets the whole impact through. |
| **Decay** (`decay`) | 0.005 to 12 s, logarithmic | 5 s | Time from full level to silence for the entire hit. The drum may fall silent sooner. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | Volume of the complete hit. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Variation** (`variation`) | 0 to 1 (shown as 0% to 100%) | 50% | How much the next hit can differ in touch and strength. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks a repeatable pattern of small differences between hits. |
| **Position** (`position`) | 0 to 1 (shown as 0% to 100%) | 18% | From the inner bow to the edge of the plate. |
| **Bell** (`bell`) | 0 to 1 (shown as 0% to 100%) | 50% | How strongly the stick brings out the bell. |

## Panel

15 by 12 grid units.

- Contour face
- Knob: **Tune** (`tune`)
- Knob: **Attack** (`attack`)
- Knob: **Decay** (`decay`)
- Knob: **Bell** (`bell`)
- Knob: **Position** (`position`)
- Knob: **Level** (`level`)
- Knob: **Pan** (`pan`)
- Knob: **Variation** (`variation`)
- Number: **Seed** (`seed`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Keep time with a clear stick tap over a sustained ring. Bell brings the raised centre forward.

**Try this:** Raise Bell. Listen for a pair of close tones that beat against each other.

## Example patch

Start the transport. A rhythm plays Ride and a random signal moves Bell on each hit.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Ride strokes"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.gate.euclidean@1", params: {"hits": 5.0}),
        PatchModule(id: 3, kind: "core.mod.random@1", params: {"low": -1.0}),
        PatchModule(id: 4, kind: "core.acoustic.ride@1"),
        PatchModule(id: 5, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "trigger"), to: (3, "trigger")),
        PatchCable(from: (2, "trigger"), to: (4, "gate")),
        PatchCable(from: (4, "out"), to: (5, "in")),
    ],
    modulation: [
        PatchModulation(source: (3, "out"), target: (4, "bell"), depth: 0.4),
    ],
)
```

## Why it works this way

A heavy plate keeps many modes ringing. Two nearby resonances stand out in the bell. Tune shifts the estimated spectrum together.

The gate starts a single attack and decay. Shortening Decay fades the entire stroke. Holding the gate high lets the stroke finish.

## See also

- [How struck things ring](../learn/how-struck-things-ring.md)
- [Drum controls](../design/drum.md)
- [Euclidean Rhythm](core.gate.euclidean.md)
