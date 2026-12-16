# Shaker and Scraper

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

Many small hits, calculated as you play: maracas, shaker, tambourine, sleigh bells, and güiro. A moving hand plays them.

| | |
|---|---|
| ID | `loom.acoustic.shaker-and-scraper` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Motion** (`motion`) | modulation | 0 | Where the hand is, from -1 to 1. Turning it sharply throws the beads. On the güiro, its way is the stick's way over the notches. An LFO here plays with no gate. |
| **Gate** (`gate`) | gate | 0 | A rising edge is one stroke, and the end of the gate is the lighter one back. On the güiro, the stick moves while the gate is high, to the end of the notches. |
| **Velocity** (`velocity`) | modulation | 1 | How hard the stroke of the gate is, from 0 to 1, read when it starts. On the güiro, it presses the stick harder. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio | bipolar | The sound, one channel for each voice. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Instrument** (`instrument`) | Maracas, Shaker, Tambourine, Sleigh bells, or Güiro | Maracas | Which one plays. A new one plays at once. |
| **Beads** (`beads`) | 0 to 1 (shown as 0% to 100%) | 50% | How many seeds, jingles, or bells. 50% is the instrument's usual number. |
| **Settling** (`settling`) | 0.3 to 4, logarithmic | 1 | How long they go on after a stroke, beside the real one: 1 is the real one. |
| **Notches** (`notches`) | 2 to 12 mm, logarithmic | 5 mm | How far apart the notches are. |
| **Stroke** (`stroke`) | 0.1 to 2 m/s, logarithmic | 0.6 m/s | How fast the gate moves the stick. |
| **Size** (`size`) | 0.6 to 1.6, logarithmic | 1 | How big it is beside the real one: 1 is the real one. A bigger one is lower. |
| **Ring** (`ring`) | 0.3 to 3, logarithmic | 1 | How long each hit rings beside the real one: 1 is the real one, and 2 twice as long. |
| **Softness** (`softness`) | 0 to 1 (shown as 0% to 100%) | 0% | Duller hits, as of softer beads or a softer stick. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks the hits. The same seed gives the same hits. |

## Panel

19 by 13 grid units.

- Body face
- Select: **Instrument** (`instrument`)
- Number: **Seed** (`seed`)
- Knob: **Size** (`size`)
- Knob: **Beads** (`beads`)
- Knob: **Settling** (`settling`)
- Knob: **Notches** (`notches`)
- Knob: **Stroke** (`stroke`)
- Knob: **Ring** (`ring`)
- Knob: **Softness** (`softness`)

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->

## How it plays

Cable an [LFO](loom.mod.lfo.md) into **Motion**. It is the hand that shakes the instrument, and no gate is needed. A faster LFO throws the beads harder, so it is louder. A still hand is silent, wherever it is.

A rhythm or a keyboard into **Gate** plays it too. The start of the gate is one stroke, and its end is the lighter stroke back, so a longer gate moves the second hit. Motion and Gate add up.

On the **Güiro**, the hand holds a stick. Motion draws it over the notches, and each notch knocks it once. A gate draws it from one end to the other, for as long as the gate is high.

Nothing is recorded. The beads are not followed one by one. They share one energy, which dies away, and each hit comes at a random moment and is as strong as the energy that is left. Each hit wakes a few short tones of the shell, or one of many small bells.

The face shows the shell where the hand is, with its beads. They fly as high as their energy. The picture has fewer beads than the sound. For the güiro it shows the stick on its notches, with a dot where it knocks.

## Playing techniques

- **A shaker that follows the beat:** set the LFO to a tempo-synced rate, two or four turns to a beat.
- **A player who speeds up:** assign a slow LFO to the Rate of the one in Motion.
- **Uneven hands:** offset the Shape of the LFO, so the hand turns more sharply on one side. Those hits are louder.
- **A long scrape and two short ones:** on the güiro, send gates of different lengths.
- **A far section:** turn **Softness** up, and **Size** too.
- **Several players:** play it with a polyphonic keyboard, or use more than one with a different **Seed**. Each voice has its own hits.

**Beads**, at 50%, is the usual number for that instrument. **Settling** is how long they go on after a stroke. **Notches** and **Stroke** are the güiro's, and take their place. A new **Instrument** plays at once.

## Where the numbers come from

The method is from published work on shaken and scraped sounds. Two regions of the güiro's tones are from a listening test. Almost no other measurement of these instruments was found, so every other tone, ring time, and number of hits is a round number of our own.

## Example patch

One LFO is the hand that shakes the maracas.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Shaking Hand"),
    modules: [
        PatchModule(id: 1, kind: "loom.mod.lfo@1", params: {"rate": 4.0}),
        PatchModule(id: 2, kind: "loom.acoustic.shaker-and-scraper@1"),
        PatchModule(id: 3, kind: "loom.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "out"), to: (2, "motion")),
        PatchCable(from: (2, "out"), to: (3, "in")),
    ],
)
```

## See also

- [Drum](loom.acoustic.drum.md)
- [Bars and Bells](loom.acoustic.bars-and-bells.md)
- [LFO](loom.mod.lfo.md)
- [Euclidean Rhythm](loom.gate.euclidean.md)
