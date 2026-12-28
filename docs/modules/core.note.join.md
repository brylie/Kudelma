# Note Join

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Puts the notes of two sources on one set of voices.

| | |
|---|---|
| ID | `core.note.join` |
| Version | 1 |
| Family | Notes and pitch |
| Category | Note |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch 1** (`pitch1`) | pitch | 0 | The pitch of each note of the first source. 0 is middle C. |
| **Gate 1** (`gate1`) | gate | 0 | Each rising edge starts a note of the first source. |
| **Velocity 1** (`velocity1`) | modulation | 1 | The velocity of each note of the first source, from 0 to 1. |
| **Pitch 2** (`pitch2`) | pitch | 0 | The pitch of each note of the second source. 0 is middle C. |
| **Gate 2** (`gate2`) | gate | 0 | Each rising edge starts a note of the second source. |
| **Velocity 2** (`velocity2`) | modulation | 1 | The velocity of each note of the second source, from 0 to 1. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | bipolar | The pitch of this voice's note. 0 is middle C. |
| **Gate** (`gate`) | gate | unipolar | High while this voice holds a note. |
| **Velocity** (`velocity`) | modulation | unipolar | The velocity of this voice's note, from 0 to 1. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Voices** (`voices`) | 1 to 16, whole numbers | 8 | Number of simultaneous voices. |
| **Mode** (`mode`) | Oldest, Legato, or Retrigger | Oldest | How a single voice articulates notes. With more voices, the oldest note gives way. |

## Panel

5 by 3 grid units.

- Number: **Voices** (`voices`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use it to play over a running phrase on the same synth: the phrase goes into the first three inputs, and your keyboard into the other three. A chord on either side stays a chord. It also brings notes together again after [Chord Parts](core.voice.parts.md) has split them.

- **A side with no notes takes no voice,** so you never have to choose a side.
- **With more notes than voices,** the oldest note stops, whichever side it came from. It stays silent until its side plays it again.
- **With Voices at 1,** the last note of either side plays. **Mode**, in the inspector, says whether each new note starts a new attack.

**Try this:** hold a chord while the phrase plays, then turn **Voices** down to 3. The phrase now takes notes out of your chord.

## Example patch

A two-bar phrase goes round, and the keys you play sound over it on the same soft saw.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Play Over a Phrase"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.seq.note-cycle@1", label: Some("Phrase")),
        PatchModule(id: 3, kind: "core.io.midi-note@1", label: Some("Your Keys"), params: {"voices": 8, "mode": "Oldest"}),
        PatchModule(id: 4, kind: "core.note.join@1"),
        PatchModule(id: 5, kind: "core.osc.oscillator@1", label: Some("Saw"), params: {"shape": "Saw"}),
        PatchModule(id: 6, kind: "core.filter.multimode@2", params: {"cutoff": 1400.0}),
        PatchModule(id: 7, kind: "core.mod.envelope@1", params: {"attack": 0.005, "decay": 0.3, "sustain": 0.5, "release": 0.3}),
        PatchModule(id: 8, kind: "core.level.amplifier@1", params: {"gain": 0.15}),
        PatchModule(id: 9, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "pitch"), to: (4, "pitch1")),
        PatchCable(from: (2, "gate"), to: (4, "gate1")),
        PatchCable(from: (2, "velocity"), to: (4, "velocity1")),
        PatchCable(from: (3, "pitch"), to: (4, "pitch2")),
        PatchCable(from: (3, "gate"), to: (4, "gate2")),
        PatchCable(from: (3, "velocity"), to: (4, "velocity2")),
        PatchCable(from: (4, "pitch"), to: (5, "pitch")),
        PatchCable(from: (4, "gate"), to: (7, "gate")),
        PatchCable(from: (5, "out"), to: (6, "in")),
        PatchCable(from: (6, "low_pass"), to: (8, "in")),
        PatchCable(from: (7, "out"), to: (8, "level")),
        PatchCable(from: (8, "out"), to: (9, "in")),
    ],
)
```

## Why it works this way

- **The same pitch from both sides is two notes.** So when the phrase lets go of a note you also hold, yours goes on.
- **A note keeps its pitch while it fades,** also when the other side starts a note, as long as another voice is free. With none free, the new note takes the voice and cuts the tail.
- **Pressure and timbre do not pass.** Stored notes have neither, so half of those ports would do nothing.
- **For a third source,** put a second Note Join after the first.

The [specification](../design/note-join.md) has the exact rules.

## See also

- [Voices and polyphony](../learn/voices-and-polyphony.md)
- [Voice Assigner](core.voice.assign.md)
- [Note Cycle](core.seq.note-cycle.md)
- [Voice Merge](core.voice.merge.md)
