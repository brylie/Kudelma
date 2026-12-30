# Note Cycle

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Plays one phrase of stored notes, round and round or once.

| | |
|---|---|
| ID | `core.seq.note-cycle` |
| Version | 1 |
| Family | Time and rhythm |
| Category | Sequencer |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Phase** (`phase`) | phase | own phase | One turn plays the whole phrase, forward or backward. Nothing plays while the transport is stopped. |
| **Play** (`play`) | gate | 1 | A trigger plays the phrase once. With Loop on, a gate plays it round and round while it is high. With Loop off, a gate plays it once, to its end, also when the gate falls. With a phase cable, the notes sound while it is high. |
| **Reset** (`reset`) | gate | transport reset | A rising edge starts the phrase from its beginning while Play is high, and ends it otherwise. It also starts the chances again. With no cable, the transport's return to bar 1 resets it. With a phase cable, a cable here does nothing. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | bipolar | The pitch of this voice's note. 0 is middle C. |
| **Gate** (`gate`) | gate | unipolar | High while this voice holds a note. |
| **Velocity** (`velocity`) | modulation | unipolar | The velocity of this voice's note, from 0 to 1. |
| **End** (`end`) | gate | unipolar | Fires one sample each time the phrase comes to its end while it plays, and each time a phase cable wraps. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Length** (`length`) | 1 bar to 64 bars, whole numbers | 2 bars | How long the phrase is, in bars. Notes past it stay in the phrase and are silent. |
| **Loop** (`loop`) | Off or On | On | On, the phrase goes round while Play is high. Off, it plays once. |
| **Voices** (`voices`) | 1 to 16, whole numbers | 8 | Number of simultaneous voices. |
| **Mode** (`mode`) | Oldest, Legato, or Retrigger | Oldest | How a single voice articulates notes. With more voices, the oldest note gives way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks which notes with a chance below 100% play. The same seed plays the same way each time. |

## Panel

18 by 9 grid units.

- Note picture face
- Number: **Length** (`length`)
- Toggle: **Loop** (`loop`)
- Number: **Voices** (`voices`)
- Light: **Gate** (`gate`): Lit while a note plays.
- Light: **Ended** (`ended`): Flashes when the phrase comes to its end.

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use it to play a melody, a bass line, or chords while your hands do something else. It holds one phrase of notes and plays it on up to 16 voices. A new one holds a two-bar tune, so you hear it as soon as it reaches a synth.

- **With no cables,** it follows the song: the phrase starts at bar 1 and goes round.
- **With a trigger in Play,** it plays the phrase once. With a gate and Loop on, it goes round while the gate is high. With Loop off, it plays to its end, also when the gate falls.
- **With a cable in Phase,** the phase is the place in the phrase. A slower phase plays the same notes slower, and a falling one plays them backward. Play then only opens and closes the notes.

**Try this:** patch a [Phase Span](core.phase.span.md) of 4 bars into **Phase**. The two-bar phrase now takes four bars, and every note keeps its pitch.

**Write your own phrase:** double-click the picture, or select the tile and press Ctrl+Enter (Cmd+Return on a Mac). The notes open under the patch. Click to draw a note, drag it to move it, and double-click it to remove it. With the keys, `+` adds a note, and the arrows move it at once. On a note that is there already, press Enter first to take hold of it. Ctrl+`=` and Ctrl+`-` (Cmd on a Mac) zoom in time.

## Example patch

The phrase of a new Note Cycle on a soft saw, round and round.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "One Phrase"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.seq.note-cycle@1"),
        PatchModule(id: 3, kind: "core.osc.oscillator@1", label: Some("Saw"), params: {"shape": "Saw"}),
        PatchModule(id: 4, kind: "core.filter.multimode@2", params: {"cutoff": 1400.0}),
        PatchModule(id: 5, kind: "core.mod.envelope@1", params: {"attack": 0.005, "decay": 0.3, "sustain": 0.5, "release": 0.2}),
        PatchModule(id: 6, kind: "core.level.amplifier@1", params: {"gain": 0.15}),
        PatchModule(id: 7, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "pitch"), to: (3, "pitch")),
        PatchCable(from: (2, "gate"), to: (5, "gate")),
        PatchCable(from: (3, "out"), to: (4, "in")),
        PatchCable(from: (4, "low_pass"), to: (6, "in")),
        PatchCable(from: (5, "out"), to: (6, "level")),
        PatchCable(from: (6, "out"), to: (7, "in")),
    ],
)
```

## Why it works this way

- **A jump into a long note plays the rest of that note.** Pads and bass notes then sound at once when you start the song in the middle of a phrase.
- **A gate of 1 ms or less counts as a trigger.** Triggers are one sample long, and no gate you hear as a gate is that short.
- **Two Note Cycles can start each other:** patch each one's **End** into the other's **Play**. Neither starts by itself, so the first one also needs a trigger: patch your start trigger and the second one's **End** into a [Logic](core.logic.logic.md) set to Or, and its output into the first one's **Play**. They stay on the bar lines however long they play, because each phrase is counted from its line and not from the frame the trigger came.

## See also

- [Phase and cycles](../learn/phase-and-cycles.md)
- [Voices and polyphony](../learn/voices-and-polyphony.md)
- [Phase Span](core.phase.span.md)
- [Chord Sequencer](core.seq.chords.md)
