# Vibraphone

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Metal bars over tubes. A motor opens and closes the tubes while the bars ring.

| | |
|---|---|
| ID | `core.acoustic.vibraphone` |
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
| **Tune** (`tune`) | 174.61 to 1396.9 Hz, logarithmic | 261.63 Hz | The next note when Pitch has no cable. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | The mallet of the next strike. A harder mallet brings out high tones. |
| **Position** (`position`) | 0 to 1 (shown as 0% to 100%) | 84% | Where the mallet lands, from the end of the bar to the middle. |
| **Ring** (`ring`) | 0.2 to 3, logarithmic | 1 | How long it rings: 1 is as the real instrument does, and 2 is twice as long. |
| **Damp** (`damp`) | 0 to 1 (shown as 0% to 100%) | 0% | A mallet or a hand left on it. At 100% only a dead stroke is left. |
| **Level** (`level`) | 0 to 1.9952623 (shown as −∞ to +6.0 dB) | 0.0 dB | The volume of the whole note. |
| **Pan** (`pan`) | -1 to 1 (shown as L 100% to R 100%) | Centre | Where the sound sits between left and right. Pan for a mono cable, balance for a stereo cable. |
| **Let ring** (`let_ring`) | Off or On | On | On: a note rings out. Off: it stops when the gate ends. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |
| **Rate** (`rate`) | 0.5 to 10 Hz, logarithmic | 4 Hz | How many times a second the motor opens the tubes. |
| **Depth** (`depth`) | 0 to 1 (shown as 0% to 100%) | 0% | How far the motor closes the tubes. Zero leaves them open. |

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
- Knob: **Rate** (`rate`)
- Knob: **Depth** (`depth`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

The motor turns the vanes above the tubes. The low tone rises and falls against steadier upper tones. Start with **Depth** at 80% and slow **Rate** to hear it. Turn **Let ring** off to stop a note as you release its key.

**Try this:** Take **Depth** down to zero, then back up. Change **Rate** while a note rings and follow the pulses.

With just a Gate cable, **Tune** chooses the note. For a keyboard, connect **Pitch**, **Gate** and **Velocity**. Set **Voices** on MIDI Note above one to let different notes ring together.

## Example patch

Start the transport. Melody Chain plays 2 notes per bar in the instrument's register.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Turning vanes"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.seq.melody-chain@1", params: {"lowest": -5.0, "span": 17.0, "steps": 2.0}),
        PatchModule(id: 3, kind: "core.acoustic.vibraphone@1", params: {"depth": 0.8}),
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
