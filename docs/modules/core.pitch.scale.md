# Scale and Tuning

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Holds the patch's tuning and up to eight scales, and switches the active scale on a trigger. Pitch modules that follow the patch scale use the new scale on the same sample.

| | |
|---|---|
| ID | `core.pitch.scale` |
| Version | 1 |
| Family | Notes and pitch |
| Category | Pitch |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Trigger** (`trigger`) | gate | 0 | In Step mode, each rising edge moves to the next scale, and after the last back to the first. The first after the start or a reset stays on scale 1. |
| **Select** (`select`) | modulation | 0 | In Select mode, picks the scale. 0 is the first. With N scales, 1 / N is the second, and so on. |
| **Reset** (`reset`) | gate | 0 | In Step mode, a rising edge goes back to the first scale, and the next trigger stays there, even on the same sample. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Root** (`root`) | pitch | bipolar | The pitch of the active scale's root in the octave from middle C up. |
| **Changed** (`changed`) | gate | unipolar | Gives a one-sample pulse when the active scale changes. |
| **Scale** (`scale`) | modulation | unipolar | The active scale, as a phase. 0 is the first. With N scales, 1 / N is the second, and so on. A Selector with N inputs picks the one of the same number. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Tuning** (`tuning`) | 5 equal, 7 equal, 12 equal, 17 equal, 19 equal, 22 equal, 24 equal, 31 equal, 41 equal, 53 equal, Just 5-limit, Just 7-limit, or Imported | 12 equal | How the octave is divided. Equal steps, or a just set: ratios of small whole numbers, pure in one key (5-limit or 7-limit). Imported plays a Scala file; import one in the inspector first. |
| **Mode** (`mode`) | Step or Select | Step | Step: each rising edge at Trigger moves to the next scale. Select: the Select input picks the scale. |
| **Scales** (`scales`) | 1 to 8, whole numbers | 1 | How many of the eight stored scales the module switches between. |
| **Root 1** (`root1`) | 0 to 63, whole numbers | 0 | The first note of scale 1, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 2** (`root2`) | 0 to 63, whole numbers | 0 | The first note of scale 2, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 3** (`root3`) | 0 to 63, whole numbers | 0 | The first note of scale 3, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 4** (`root4`) | 0 to 63, whole numbers | 0 | The first note of scale 4, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 5** (`root5`) | 0 to 63, whole numbers | 0 | The first note of scale 5, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 6** (`root6`) | 0 to 63, whole numbers | 0 | The first note of scale 6, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 7** (`root7`) | 0 to 63, whole numbers | 0 | The first note of scale 7, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |
| **Root 8** (`root8`) | 0 to 63, whole numbers | 0 | The first note of scale 8, as a number of steps up from the tuning's first note. In 12 equal, 0 is C and 7 is G. A number past the last step is held to the last step. |

## Panel

14 by 14 grid units.

- Select: **Tuning** (`tuning`)
- Step grid: **Scale notes** (`scales`), lanes Scale, Scale, Scale, Scale, Scale, Scale, Scale, Scale
- Select: **Mode** (`mode`)
- Number: **Scales** (`scales`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use Scale and Tuning to choose the notes that a whole patch plays. It holds the tuning and up to eight scales. Modules that follow the patch scale, such as the [Pitch Quantiser](core.pitch.quantise.md), need no cable to it. A patch has one.

A new scale holds every note. Click a note on the keys to turn it on or off. In 12 equal steps, where Root 0 is C:

- **C major:** keep 0, 2, 4, 5, 7, 9, and 11.
- **C minor:** keep 0, 2, 3, 5, 7, 8, and 10.

**Try this:** open the example patch [Wandering in Key](../../patch-library/patches/wandering-in-key.ron), and turn notes off while it plays. The melody never plays a note that is off.

To change key, set **Scales** to 2 or more. In **Step** mode each trigger moves to the next scale. In **Select** mode a cable picks one. To edit the other scales, click the two small arrows beside the keys, and pick a scale from the list.

## Example patch

The key changes every bar, from C to G and back. A sine plays the root on each beat.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Key change every bar"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1", params: {"tempo": 96}),
        PatchModule(id: 2, kind: "core.pitch.scale@1", params: {"scales": 2, "root2": 7}),
        PatchModule(id: 3, kind: "core.osc.oscillator@1", label: Some("Sine")),
        PatchModule(id: 4, kind: "core.mod.envelope@1", params: {"attack": 0.005, "decay": 0.3, "sustain": 0, "release": 0.1}),
        PatchModule(id: 5, kind: "core.level.amplifier@1"),
        PatchModule(id: 6, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "on_bar"), to: (2, "trigger")),
        PatchCable(from: (1, "jump"), to: (2, "reset")),
        PatchCable(from: (2, "root"), to: (3, "pitch")),
        PatchCable(from: (1, "on_beat"), to: (4, "gate")),
        PatchCable(from: (3, "out"), to: (5, "in")),
        PatchCable(from: (4, "out"), to: (5, "level")),
        PatchCable(from: (5, "out"), to: (6, "in")),
    ],
)
```

## Why it works this way

- **Notes are counted from the tuning's first note, not from the root.** So D dorian is Root 2 with the white keys: 0, 2, 4, 5, 7, 9, and 11. If you count a pattern from the root, you get the right root but other notes.
- **The first trigger stays on scale 1.** So a bar trigger can start the patch and still play the first scale in bar 1. The second trigger moves on.
- **A new tuning keeps the numbers, not the notes.** Step 7 is G in 12 equal, and another pitch in 19 equal.
- **One key for everyone.** A chord of triggers still gives one scale, so the parts of a patch never disagree.

[Equal divisions and just intonation](../learn/equal-divisions-and-just-intonation.md) explains the tunings, and the [design](../design/scale-and-tuning.md) has every rule.

## See also

- [Pitch Quantiser](core.pitch.quantise.md)
- [Transport](core.clock.transport.md), whose bar trigger can change the key
