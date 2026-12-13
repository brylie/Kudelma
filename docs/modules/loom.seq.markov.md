# Markov

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

Learns which note follows which from a line you play, then plays a line that keeps those moves in the same proportions but never quite repeats. What it learns is not saved yet: closing or reopening the patch, or Panic, clears it.

| | |
|---|---|
| ID | `loom.seq.markov` |
| Version | 1 |
| Family | Time and rhythm |
| Category | Sequencer |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Phase** (`phase`) | phase | bar phase | One cycle plays Steps steps. A cable here drives it in either mode. With no cable, Phase mode follows the bar and waits while the transport is stopped. |
| **Clock** (`clock`) | gate | 0 | Each rising edge plays one step, in Clock mode while the phase input has no cable. |
| **Reset** (`reset`) | gate | 0 | A rising edge goes back to the first note it learned, at the next step. It does not forget. |
| **Pitch** (`pitch`) | pitch | 0 | The notes to learn from, read as each one starts on Played. A note more than 10 octaves from middle C is not learned. |
| **Played** (`played`) | gate | 0 | The gate of the notes to learn from. While Learn is on, each rising edge learns the note on Pitch. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | bipolar | The note it plays, held between steps. 0 until its first note. |
| **Gate** (`gate`) | gate | unipolar | Rises on each step and falls after the length. Low until it has learned a note. |
| **Trigger** (`trigger`) | gate | unipolar | Fires once on each step. Silent until it has learned a note. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Source** (`source`) | Phase or Clock | Phase | Phase: the steps come from the phase. Clock: each clock plays one step, while the phase input has no cable. |
| **Steps** (`steps`) | 1 to 32, whole numbers | 8 | How many steps one phase cycle plays: 8 in a bar plays eighth notes in 4/4. |
| **Learn** (`learn`) | Off or On | Off | On: each note played on Pitch and Played adds one move from the note before. Turning it on starts a new take, so no move joins two takes. |
| **Clear** (`clear`) | 0 to 1, whole numbers, not saved | 0 | Forgets every note and move it learned, once per press. Never saved. |
| **Length** (`length`) | 0.01 to 1 (shown as 1% to 100%) | 50% | How much of each step the gate is high, read as the step starts. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks the line it plays from what it learned. The same seed and the same moves give the same line. |

## Panel

12 by 10 grid units.

- Select: **Source** (`source`)
- Number: **Steps** (`steps`)
- Toggle: **Learn** (`learn`)
- Knob: **Length** (`length`)
- Button: **Clear** (`clear`) (momentary)
- Readout: **Notes** (`notes`): How many notes and moves it has learned, up to 16 notes. Not saved yet: closing or reopening the patch, or Panic, clears it.
- Readout: **Saved** (`saved`): Whether it has learned anything that is not saved. What it learns lives only while the patch is open: closing or reopening the patch, or Panic, clears it.

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->

## Notes

**Teach it.** Cable a line's pitch to **Pitch** and its gate to **Played**, then turn **Learn** on. Each note adds one move from the note before. Turn Learn off to keep what it has, or press **Clear** to forget it. Turning Learn on again starts a new take, so the last note of one take never leads into the first of the next.

**What it learned is not saved yet.** It lives while the patch is open, and an edit elsewhere in the patch keeps it. Closing the patch, reopening it, or **Panic** clears it. Saving it comes later.

**Silent until it learns.** Before its first note it sends no gate and no trigger, and Pitch is 0.

**Notes, not scale steps.** It plays back the exact notes it heard, to the cent, so a line taught in a key stays in it. It holds up to 16 notes; a 17th new note is not learned, and the readout starts with "Full:".

Open `examples/patches/markov-learner.ron` to hear it learn from the built-in Changing melody. [Markov chains](../learn/markov-chains.md) explains the table.

A random line in the patch scale teaches Markov, and Markov plays a sine pluck from what it learned:

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Learning Line"),
    modules: [
        PatchModule(id: 1, kind: "loom.clock.transport@1"),
        PatchModule(id: 2, kind: "loom.clock.clock@2", params: {"note": 15.0}),
        PatchModule(id: 3, kind: "loom.mod.random@1"),
        PatchModule(id: 4, kind: "loom.pitch.quantise@1"),
        PatchModule(id: 5, kind: "loom.seq.markov@1", params: {"learn": 1.0}),
        PatchModule(id: 6, kind: "loom.osc.sine@1"),
        PatchModule(id: 7, kind: "loom.mod.envelope@1", params: {"mode": 1, "attack": 0.005, "decay": 0.2}),
        PatchModule(id: 8, kind: "loom.level.amplifier@1", params: {"gain": 0.3}),
        PatchModule(id: 9, kind: "loom.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "trigger"), to: (3, "trigger")),
        PatchCable(from: (3, "out"), to: (4, "in")),
        PatchCable(from: (4, "out"), to: (5, "pitch")),
        PatchCable(from: (2, "trigger"), to: (5, "played")),
        PatchCable(from: (5, "pitch"), to: (6, "pitch")),
        PatchCable(from: (5, "trigger"), to: (7, "gate")),
        PatchCable(from: (6, "out"), to: (8, "in")),
        PatchCable(from: (7, "out"), to: (8, "level")),
        PatchCable(from: (8, "out"), to: (9, "in")),
    ],
)
```
