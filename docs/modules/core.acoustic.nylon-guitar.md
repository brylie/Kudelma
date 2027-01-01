# Nylon Guitar

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A nylon string on a classical guitar. Play softly with the finger or hard with the nail.

| | |
|---|---|
| ID | `core.acoustic.nylon-guitar` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | 0 | The note, followed while the string rings, so it bends. 0 is middle C, and +0.1 is one octave up. |
| **Gate** (`gate`) | gate | 0 | A rising edge plucks. With Let ring off, the string stops when the gate ends. |
| **Velocity** (`velocity`) | modulation | 1 | How far the string is pulled, from 0 to 1, read when it is plucked. Farther is louder and brighter. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio | bipolar | The sound, one channel for each voice. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Technique** (`technique`) | Normal, Harmonic, or Snap | Normal | How the next pluck plays. Harmonic touches the middle of the string, and sounds an octave up. Snap lets go at the string's fastest. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | What plucks next, from the flesh of a finger to a hard pick. 50% is the instrument's usual one. |
| **Position** (`position`) | 0 to 1 (shown as 0% to 100%) | 50% | Where the next pluck is: 0% at the bridge, and 100% in the middle of the string. 50% is the instrument's usual place. |
| **Ring** (`ring`) | 0.1 to 3, logarithmic | 1 | At 1 the string rings for the model's usual time. At 2 it rings twice as long. |
| **Damp** (`damp`) | 0 to 1 (shown as 0% to 100%) | 0% | The hand on the strings. More of it takes the high partials first. |
| **Body** (`body`) | 0 to 1 (shown as 0% to 100%) | 75% | From the string alone to the body alone, for the next pluck. |
| **Let ring** (`let_ring`) | Off or On | Off | On: a note rings out. Off: the string stops when the gate ends. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

16 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Toggle: **Let ring** (`let_ring`)
- Knob: **Hardness** (`hardness`)
- Knob: **Position** (`position`)
- Knob: **Ring** (`ring`)
- Knob: **Damp** (`damp`)
- Knob: **Body** (`body`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Each key plucks one string. Use key velocity to shape the attack and **Pitch** to bend the ringing note.

**Try this:** Play a quiet chord followed by a firm one. Listen for the nail at the start of the louder notes.

## Example patch

Play the on-screen keyboard. The modulation wheel raises **Hardness**. You can also turn the knob by hand.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Nylon Guitar with a wheel"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"voices": 6}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.nylon-guitar@1"),
        PatchModule(id: 4, kind: "core.io.audio-out@1"),
        PatchModule(id: 5, kind: "core.clock.transport@1"),
    ],
    cables: [
        PatchCable(from: (1, "pitch"), to: (3, "pitch")),
        PatchCable(from: (1, "gate"), to: (3, "gate")),
        PatchCable(from: (1, "velocity"), to: (3, "velocity")),
        PatchCable(from: (3, "out"), to: (4, "in")),
    ],
    modulation: [
        PatchModulation(source: (2, "out"), target: (3, "hardness"), depth: 0.4),
    ],
)
```

## Why it works this way

The model uses published string measurements and a body response fitted to a classical guitar. Lifting a finger ends the note. Turn on **Let ring** to let a chord fade on its own.

## See also

- [How the string works](../learn/plucked-strings.md)
- [Plucked String](core.acoustic.plucked-string.md)
- [The specification](../design/plucked-string.md)
