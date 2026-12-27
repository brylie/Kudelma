# Phrase Sequencer

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Plays up to eight phrases of stored notes that take turns.

| | |
|---|---|
| ID | `core.seq.phrases` |
| Version | 1 |
| Family | Time and rhythm |
| Category | Sequencer |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Bar phase** (`bar_phase`) | phase | bar phase | The place in the bar. The module counts its turns, so one turn is one bar of the phrase, forward or backward. With no cable, it follows the song. |
| **Play** (`play`) | gate | 1 | A gate plays the phrases while it is high. A trigger plays the marked phrase once, or until Stop after ends it. |
| **Reset** (`reset`) | gate | transport reset | A rising edge starts the marked phrase, or A, from its beginning while Play is high. It also starts the draws again. With no cable, the transport's return to bar 1 resets it. |
| **Next** (`next`) | gate | 0 | A rising edge marks the phrase after the marked one, or after the one that plays. |
| **Previous** (`previous`) | gate | 0 | A rising edge marks the phrase before the marked one, or before the one that plays. |
| **Random** (`random`) | gate | 0 | A rising edge marks another phrase, never the one that plays. |
| **Select** (`select`) | phase | 0 | Marks a phrase each time it enters another step. 0 is A. With N phrases, 1 / N is B, and so on. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | bipolar | The pitch of this voice's note. 0 is middle C. |
| **Gate** (`gate`) | gate | unipolar | High while this voice holds a note. |
| **Velocity** (`velocity`) | modulation | unipolar | The velocity of this voice's note, from 0 to 1. |
| **Start** (`start`) | gate | unipolar | Fires one sample each time the phrase that plays passes its beginning. |
| **Done** (`done`) | gate | unipolar | Fires one sample when the tile ends by itself, by Stop after or after a trigger in Play. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Phrases** (`phrases`) | 1 to 8, whole numbers | 1 | How many phrases take turns, from A on. |
| **Length A** (`length_a`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase A is, in bars. Notes past it stay in the phrase and are silent. |
| **Length B** (`length_b`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase B is, in bars. Notes past it stay in the phrase and are silent. |
| **Length C** (`length_c`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase C is, in bars. Notes past it stay in the phrase and are silent. |
| **Length D** (`length_d`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase D is, in bars. Notes past it stay in the phrase and are silent. |
| **Length E** (`length_e`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase E is, in bars. Notes past it stay in the phrase and are silent. |
| **Length F** (`length_f`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase F is, in bars. Notes past it stay in the phrase and are silent. |
| **Length G** (`length_g`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase G is, in bars. Notes past it stay in the phrase and are silent. |
| **Length H** (`length_h`) | 1 bar to 64 bars, whole numbers | 2 bars | How long phrase H is, in bars. Notes past it stay in the phrase and are silent. |
| **Change at** (`change_at`) | Loop end, Bar, Beat, or Now | Loop end | When the marked phrase takes over: at the end of the loop, the next bar, the next beat, or now. |
| **Keep place** (`keep_place`) | Off or On | Off | On, the next phrase goes on at the place where it would be by now. Off, it starts from its beginning. |
| **Stop after** (`stop_after`) | Never, Rounds, or Bars | Never | What ends the tile by itself: nothing, a number of rounds that come back to A, or a number of bars. |
| **Stop count** (`stop_count`) | 1 to 256, whole numbers | 4 | After how many rounds or bars it ends. |
| **Voices** (`voices`) | 1 to 16, whole numbers | 8 | Number of simultaneous voices. |
| **Mode** (`mode`) | Oldest, Legato, or Retrigger | Oldest | With one voice, whether a note that overlaps the last one is struck again. With more, the oldest note gives way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks what Random marks, and which notes with a chance below 100% play. The same seed plays the same way each time. |
| **By hand** (`by_hand`) | 0 to 18, whole numbers, not saved | 0 | A press on the tile: 1 to 8 for A to H, 9 for previous, 10 for next, and 11 to 18 for A to H taken out. Not saved. |

## Panel

27 by 11 grid units.

- Note picture face
- Letters: one for each of **Phrases** (`phrases`), previous, next, and add
- Number: **Length A** (`length_a`)
- Number: **Length B** (`length_b`)
- Number: **Length C** (`length_c`)
- Number: **Length D** (`length_d`)
- Number: **Length E** (`length_e`)
- Number: **Length F** (`length_f`)
- Number: **Length G** (`length_g`)
- Number: **Length H** (`length_h`)
- Select: **Change at** (`change_at`)
- Toggle: **Keep place** (`keep_place`)
- Select: **Stop after** (`stop_after`)
- Number: **Stop count** (`stop_count`)
- Number: **Voices** (`voices`)
- Light: **Gate** (`gate`): Lit while a note plays.
- Light: **Started** (`started`): Flashes when the phrase passes its beginning.
- Light: **Finished** (`finished`): Flashes when the tile ends by itself.

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use it when you have a few short phrases and want to move between them while you play, or let the patch choose. It holds up to eight phrases, A to H, and plays one at a time on the same voices. A new one holds one phrase, a two-bar tune.

- **Next, Previous, and Random** mark the phrase that comes next. The one that plays goes on until **Change at** says that it is time, so a trigger can come early.
- **Select** marks a phrase by its place from 0 to 1. A slow phase in it walks through the phrases.
- **Keep place** on goes on in the middle of the next phrase, where it would be by now. Off, the next phrase starts from its beginning.
- **Stop after** ends the tile after some rounds or bars. **Done** then fires, and can start another tile.

For one phrase, use a [Note Cycle](core.seq.note-cycle.md). For phrases that sound together, use a Note Cycle for each.

**Try this:** patch **Start** into a [Clock Divide](core.clock.divide.md) with Division 2 and Offset 1, and that into **Random**. Each phrase plays twice, and then another one comes.

## Example patch

Two phrases that take turns: **Start** goes into **Next**, so each loop marks the other phrase.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Two Phrases"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.seq.phrases@1", params: {"phrases": 2}, data: {
            "phrase_b": Notes(notes: [
                Note(pitch: -0.1, start: 0.0, length: 4.0, velocity: 0.75),
                Note(pitch: 0.075, start: 0.0, length: 1.0, velocity: 0.85),
                Note(pitch: 0.058333334, start: 1.0, length: 2.0, velocity: 0.75),
                Note(pitch: -0.041666668, start: 4.0, length: 4.0, velocity: 0.75),
                Note(pitch: 0.016666668, start: 4.0, length: 3.0, velocity: 0.8),
            ]),
        }),
        PatchModule(id: 3, kind: "core.osc.oscillator@1", label: Some("Saw"), params: {"shape": "Saw"}),
        PatchModule(id: 4, kind: "core.filter.multimode@2", params: {"cutoff": 1400.0}),
        PatchModule(id: 5, kind: "core.mod.envelope@1", params: {"attack": 0.005, "decay": 0.3, "sustain": 0.5, "release": 0.2}),
        PatchModule(id: 6, kind: "core.level.amplifier@1", params: {"gain": 0.15}),
        PatchModule(id: 7, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "start"), to: (2, "next")),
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

- **The place is worked out from the song's position,** and not added up. So the phrases stay on the bar lines however often they change.
- **Start fires at the beginning of a loop, and not at its end.** A rule that listens to it has a whole loop to answer. One that heard the end would answer too late, and the change would wait for one more loop.
- **A reset drops a mark that waits for its line,** and starts Random's draws again. So the song plays the same each time from bar 1.
- **With a cable in Select, each loop starts 0.2 ms after its line.** A slow phase that falls enters its next step just after the line, and this gives it the time.

## See also

- [Phase and cycles](../learn/phase-and-cycles.md)
- [Note Cycle](core.seq.note-cycle.md)
- [Clock Divide](core.clock.divide.md)
- [Phase Span](core.phase.span.md)
