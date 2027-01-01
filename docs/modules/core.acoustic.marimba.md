# Marimba

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Wooden bars over open tubes. The mallet brings out the high modes of each arched bar.

| | |
|---|---|
| ID | `core.acoustic.marimba` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | 0 | The next note in place of Tune. Zero is middle C and 0.1 is an octave higher. |
| **Gate** (`gate`) | gate | 0 | A rising edge strikes. With Let ring off, the note stops when the gate ends. |
| **Velocity** (`velocity`) | modulation | 1 | How fast the mallet lands, from 0 to 1, read when it strikes. Faster is louder and brighter. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio, stereo | bipolar | The ringing note after Level and Pan. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Tune** (`tune`) | 65.41 to 2093 Hz, logarithmic | 261.63 Hz | The next note when Pitch has no cable. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | The mallet of the next strike. A harder mallet brings out high tones. |
| **Position** (`position`) | 0 to 1 (shown as 0% to 100%) | 84% | Where the mallet lands, from the end of the bar to the middle. |
| **Ring** (`ring`) | 0.2 to 3, logarithmic | 1 | How long it rings: 1 is as the real instrument does, and 2 is twice as long. |
| **Damp** (`damp`) | 0 to 1 (shown as 0% to 100%) | 0% | A mallet or a hand left on it. At 100% only a dead stroke is left. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | The volume of the whole note. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Let ring** (`let_ring`) | Off or On | On | On: a note rings out. Off: it stops when the gate ends. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

17 by 12 grid units.

- Body face
- Knob: **Tune** (`tune`)
- Knob: **Hardness** (`hardness`)
- Knob: **Position** (`position`)
- Knob: **Ring** (`ring`)
- Knob: **Damp** (`damp`)
- Knob: **Level** (`level`)
- Knob: **Pan** (`pan`)
- Toggle: **Let ring** (`let_ring`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Hit the middle for a round note. Towards the end, more modes answer the same blow. A low wooden bar keeps its round tone after the short click dies away. Raise **Damp** to stop it with the mallet.

**Try this:** Move **Position** from the middle towards the end. Raise **Hardness** to hear more of the short upper tones.

With just a Gate cable, **Tune** chooses the note. For a keyboard, connect **Pitch**, **Gate** and **Velocity**. Set **Voices** on MIDI Note above one to let different notes ring together.

## Example patch

Start the transport. Melody Chain plays 6 notes per bar in the instrument's register.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Wood and air"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.seq.melody-chain@1", params: {"lowest": -12.0, "span": 24.0, "steps": 6.0}),
        PatchModule(id: 3, kind: "core.acoustic.marimba@1"),
        PatchModule(id: 4, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "pitch"), to: (3, "pitch")),
        PatchCable(from: (2, "gate"), to: (3, "gate")),
        PatchCable(from: (3, "out"), to: (4, "in")),
    ],
)
```

## See also

- [Bars](core.acoustic.bars.md) changes instrument between strokes.
- [How struck things ring](../learn/how-struck-things-ring.md)
