# Claves

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Two wooden sticks. Choose a pair with two close tones or a higher, clearer note.

| | |
|---|---|
| ID | `core.acoustic.claves` |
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
| **Tune** (`tune`) | 1000 to 4000 Hz, logarithmic | 2000 Hz | The main tone of the first pair. The second pair follows higher. |
| **Attack** (`attack`) | 0, or 1 ms to 0.1 s, logarithmic | 0 s | Time to rise to full level. Zero lets the whole impact through. |
| **Decay** (`decay`) | 0.005 to 12 s, logarithmic | 0.35 s | Time from full level to silence for the entire hit. The drum may fall silent sooner. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | Volume of the complete hit. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Variation** (`variation`) | 0 to 1 (shown as 0% to 100%) | 50% | How much the next hit can differ in touch and strength. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks a repeatable pattern of small differences between hits. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | How hard the hand or beater feels on the next stroke. Harder brings out high tones. |
| **Pair** (`pair`) | I or II | I | Which pair of sticks plays next. |

## Panel

18 by 12 grid units.

- Contour face
- Knob: **Tune** (`tune`)
- Knob: **Attack** (`attack`)
- Knob: **Decay** (`decay`)
- Knob: **Hardness** (`hardness`)
- Two-way box: **Pair** (`pair`)
- Knob: **Level** (`level`)
- Knob: **Pan** (`pan`)
- Knob: **Variation** (`variation`)
- Number: **Seed** (`seed`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## How it plays

Choose **Pair** I for two close tones. Switch to II for a higher, clearer note. Raise **Hardness** to bring out the sharp contact between sticks.

A rising **Gate** starts one stroke. Shorten **Decay** to shorten the whole sound. Connect **Velocity** to vary the force. **Variation** adds small differences between hits. At zero the touch stays fixed. The brief noise of wood hitting wood still varies with each strike. **Seed** chooses a repeatable sequence.

## Example patch

Start the transport. Each trigger plays Claves and picks a new Pair setting.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Two pairs of sticks"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.gate.euclidean@1", params: {"hits": 5.0}),
        PatchModule(id: 3, kind: "core.mod.random@1", params: {"low": 0.0}),
        PatchModule(id: 4, kind: "core.acoustic.claves@1"),
        PatchModule(id: 5, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "trigger"), to: (3, "trigger")),
        PatchCable(from: (2, "trigger"), to: (4, "gate")),
        PatchCable(from: (4, "out"), to: (5, "in")),
    ],
    modulation: [
        PatchModulation(source: (3, "out"), target: (4, "pair"), depth: 1.0),
    ],
)
```

## Why it works this way

One stick rests over a cupped hand. The other strikes it. Each pair has different resonances. **Tune** sets the main tone of the first pair and moves the second with it.

## See also

- [How struck things ring](../learn/how-struck-things-ring.md)
- [Wood and metal percussion](../design/drum.md#wood-and-metal-percussion)
- [Euclidean Rhythm](core.gate.euclidean.md)
