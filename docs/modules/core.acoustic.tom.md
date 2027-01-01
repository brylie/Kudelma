# Tom

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A tom that bends down to its note after a hard strike.

| | |
|---|---|
| ID | `core.acoustic.tom` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | 0 | Sets the note in place of Tune. Zero is middle C and 0.1 is an octave higher. |
| **Gate** (`gate`) | gate | 0 | A rising edge plays one stroke. Holding the gate does not lengthen it. |
| **Velocity** (`velocity`) | modulation | 1 | The strength of the stroke, read on the rising edge. Zero skips it. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio, stereo | bipolar | The complete stroke after the envelope, level and pan. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Tune** (`tune`) | 58 to 232 Hz, logarithmic | 116 Hz | The note of the skin with no cable in Pitch. |
| **Attack** (`attack`) | 0, or 1 ms to 0.1 s, logarithmic | 0 s | Time to rise to full level. Zero lets the whole impact through. |
| **Decay** (`decay`) | 0.005 to 12 s, logarithmic | 1 s | Time from full level to silence for the entire hit. The drum may fall silent sooner. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | Volume of the complete hit. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Variation** (`variation`) | 0 to 1 (shown as 0% to 100%) | 50% | How much the next hit can differ in touch and strength. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks a repeatable pattern of small differences between hits. |
| **Sweep** (`sweep`) | 0 to 3 | 0.4 | How far a hard hit falls in pitch. Zero keeps the note steady. |
| **Ring** (`ring`) | 0.2 to 3, logarithmic | 1 | How long the skin rings freely, before the envelope. Two doubles the time. |
| **Damp** (`damp`) | 0 to 1 (shown as 0% to 100%) | 0% | Pressure on the skin. Press harder to muffle the ringing modes. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | How hard the hand or beater feels on the next stroke. Harder brings out high tones. |
| **Position** (`position`) | 0 to 1 (shown as 0% to 100%) | 50% | Where the next stroke lands, from the rim to the centre. |

## Panel

15 by 12 grid units.

- Contour face
- Knob: **Tune** (`tune`)
- Knob: **Attack** (`attack`)
- Knob: **Decay** (`decay`)
- Knob: **Sweep** (`sweep`)
- Knob: **Position** (`position`)
- Knob: **Level** (`level`)
- Knob: **Pan** (`pan`)
- Knob: **Variation** (`variation`)
- Number: **Seed** (`seed`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play a tuned fill or follow a melody with a drum. A pitch cable moves the ringing note as well as the next hit.

**Try this:** Raise Sweep and listen for the pitch to settle. Shorten Decay until only the first bend remains.

## Example patch

Start the transport. A rhythm plays Tom and a random signal moves Position on each hit.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Tom strokes"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.gate.euclidean@1", params: {"hits": 5.0}),
        PatchModule(id: 3, kind: "core.mod.random@1", params: {"low": -1.0}),
        PatchModule(id: 4, kind: "core.acoustic.tom@1"),
        PatchModule(id: 5, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "trigger"), to: (3, "trigger")),
        PatchCable(from: (2, "trigger"), to: (4, "gate")),
        PatchCable(from: (4, "out"), to: (5, "in")),
    ],
    modulation: [
        PatchModulation(source: (3, "out"), target: (4, "position"), depth: 0.4),
    ],
)
```

## Why it works this way

A hard strike stretches the skin. The extra tension falls away as the skin settles. Position changes which parts of the skin can move.

The gate starts a single attack and decay. Shortening Decay fades the entire stroke. Holding the gate high lets the stroke finish.

## See also

- [How struck things ring](../learn/how-struck-things-ring.md)
- [Drum controls](../design/drum.md)
- [Euclidean Rhythm](core.gate.euclidean.md)
