# Scene

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Stores the values of chosen controls, and goes from one set of values to another, at once or over some bars.

| | |
|---|---|
| ID | `core.control.scene` |
| Version | 1 |
| Family | Interface |
| Category | Control |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Next** (`next`) | gate | 0 | A rising edge asks for the scene after the one asked for last. After the last scene comes the first. |
| **Previous** (`previous`) | gate | 0 | A rising edge asks for the scene before the one asked for last. Before the first scene comes the last. |
| **Select** (`select`) | phase | 0 | Asks for a scene when its step changes: with N scenes, 0 is the first and 1 / N the second. The first value asks for nothing. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Scene** (`scene`) | phase | unipolar | Which scene is there, as the middle of its step: 0.5 / N for the first of N scenes. A Select with N steps then picks the same place. |
| **Done** (`done`) | gate | unipolar | Fires when a scene has arrived. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Scene** (`scene`) | A, B, C, D, E, F, G, or H | A | The scene that is there. |
| **Start at** (`start_at`) | Now, Next beat, or Next bar | Next bar | When the morph begins: now, at the next beat, or at the next bar. |
| **Morph** (`morph`) | 0 to 64 | 4 | How long the controls take to reach the next scene. At 0 they change at once. |
| **Unit** (`unit`) | Beats, Bars, or Seconds | Bars | What Morph counts: beats or bars of the transport, or seconds. |
| **Curve** (`curve`) | Even, Slow start, Slow end, or Slow both ends | Even | How the controls go to the next scene. A control can have a curve of its own. |

## Panel

25 by 15 grid units.

- Scene list: a line for each chosen control, a letter for each scene, + to add one, and Store
- Select: **Start at** (`start_at`)
- Number: **Morph** (`morph`)
- Select: **Unit** (`unit`)
- Select: **Curve** (`curve`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use Scene to go between two sounds of the same patch, such as a quiet verse and a loud chorus. It remembers where you set the controls that you choose, and brings them back at a press. The controls do not jump: they glide to the new scene over the time in **Morph**. At 0 they change at once.

- Right-click a control and choose **Add to Scene**, or add it in the inspector.
- Set the sound of the verse, and press **Store**. It is now in scene A.
- Press **+**. Scene B starts as a copy of what you hear.
- Set the sound of the chorus, and press **Store**.

**Try this:** press **A** and **B** to go between them, then turn **Morph** up, and hear the chorus open over four bars. Then set **Curve** to Slow start: the chorus holds back, and comes in at the end.

## Example patch

One note plays all the time. Every fourth bar, a Scene opens or closes the filter and the level. The library patch "Verse and chorus" does it with a tune and drums.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Verse and chorus"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.clock.divide@1", params: {"division": 4, "offset": 3}),
        PatchModule(id: 3, kind: "core.control.scene@1", params: {"morph": 1}),
        PatchModule(id: 4, kind: "core.osc.oscillator@1", params: {"shape": "Saw", "octave": -2}),
        PatchModule(id: 5, kind: "core.filter.multimode@2", params: {"cutoff": 300}),
        PatchModule(id: 6, kind: "core.level.amplifier@1", params: {"gain": 0.1}),
        PatchModule(id: 7, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "on_bar"), to: (2, "clock")),
        PatchCable(from: (2, "trigger"), to: (3, "next")),
        PatchCable(from: (4, "out"), to: (5, "in")),
        PatchCable(from: (5, "low_pass"), to: (6, "in")),
        PatchCable(from: (6, "out"), to: (7, "in")),
    ],
    scenes: [
        PatchScene(module: 3, names: ["Quiet verse", "Loud chorus"], controls: [
            PatchSceneControl(target: (5, "cutoff"), values: [300, 4000]),
            PatchSceneControl(target: (6, "gain"), values: [0.1, 0.4]),
        ]),
    ],
)
```

## Why it works this way

- **A turned knob does not change a scene.** A dot on the letter says that something moved. Press **Store** to keep it, or press the letter to go back.
- **Switches and choices change at the end** of a morph, because they have no way between two values. That is on a bar line when the morph starts on one and lasts whole bars.
- **A control that you move during a morph stays in your hand.** The others go on. The next scene takes it back.
- **To get the first note right,** set **Morph** to 0, leave **Start at** on Next bar, and ask for the scene before the bar line. The new values are there when the first note starts. With a longer Morph the controls only begin to move at that bar. On Now the values come just after the trigger, up to 32 samples late.
- **A cable into Select that has a value when the patch opens changes nothing.** The patch sounds as you saved it. The scene changes when the value next moves to another step.
- **While the transport is stopped,** a morph in beats or bars is a cut. A morph in seconds always runs.
- **Each control moves along the travel of its knob,** so with **Curve** on Even a cutoff climbs evenly in pitch, and a level evenly in decibels, as we hear them.
- **One control can move in its own way.** Press the small curve on its line. A filter with a Slow start stays closed for longer, while the level already climbs. All of them still arrive together.

## See also

- [Transport](core.clock.transport.md)
- [Clock Divide](core.clock.divide.md)
- [XY Pad](core.control.xy-pad.md)
