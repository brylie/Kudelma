# Agogô

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Two joined metal bells. Strike either one while the other rings.

| | |
|---|---|
| ID | `core.acoustic.agogo` |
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
| **Tune** (`tune`) | 523.5 to 2094 Hz, logarithmic | 1047 Hz | The low bell's pitch. The high bell follows at the same interval. |
| **Attack** (`attack`) | 0, or 1 ms to 0.1 s, logarithmic | 0 s | Time to rise to full level. Zero lets the whole impact through. |
| **Decay** (`decay`) | 0.005 to 12 s, logarithmic | 0.8 s | Time from full level to silence for the entire hit. The drum may fall silent sooner. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | Volume of the complete hit. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Variation** (`variation`) | 0 to 1 (shown as 0% to 100%) | 50% | How much the next hit can differ in touch and strength. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks a repeatable pattern of small differences between hits. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | How hard the hand or beater feels on the next stroke. Harder brings out high tones. |
| **Bell** (`bell`) | Low or High | Low | Which bell the stick strikes next. |

## Panel

18 by 12 grid units.

- Contour face
- Knob: **Tune** (`tune`)
- Knob: **Attack** (`attack`)
- Knob: **Decay** (`decay`)
- Knob: **Hardness** (`hardness`)
- Two-way box: **Bell** (`bell`)
- Knob: **Level** (`level`)
- Knob: **Pan** (`pan`)
- Knob: **Variation** (`variation`)
- Number: **Seed** (`seed`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## How it plays

Use **Bell** to pick Low or High. Connect a rhythm to Gate and a second pattern to Bell. A high hit leaves the low bell ringing. Try High at a third of full **Velocity**. Listen for a higher tone coming through as the note fades.

A rising **Gate** starts one stroke. Shorten **Decay** to shorten the whole sound. Connect **Velocity** to vary the force. **Variation** adds small differences between hits. At zero the touch stays fixed. **Seed** also sets the pattern of noise in the high bell.

## Example patch

Start the transport. Each trigger plays Agogô and picks a new Bell setting.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Low and high bells"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.gate.euclidean@1", params: {"hits": 7.0}),
        PatchModule(id: 3, kind: "core.mod.random@1", params: {"low": 0.0}),
        PatchModule(id: 4, kind: "core.acoustic.agogo@1"),
        PatchModule(id: 5, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "trigger"), to: (3, "trigger")),
        PatchCable(from: (2, "trigger"), to: (4, "gate")),
        PatchCable(from: (4, "out"), to: (5, "in")),
    ],
    modulation: [
        PatchModulation(source: (3, "out"), target: (4, "bell"), depth: 1.0),
    ],
)
```

## Why it works this way

**Tune** sets the low bell. The high bell follows at the interval of the recorded pair. Each has its own envelope. Changing the selector during a note leaves it alone.

## See also

- [How struck things ring](../learn/how-struck-things-ring.md)
- [Wood and metal percussion](../design/drum.md#wood-and-metal-percussion)
- [Euclidean Rhythm](core.gate.euclidean.md)
