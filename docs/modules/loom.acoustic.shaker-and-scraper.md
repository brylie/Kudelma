# Shaker and Scraper

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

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
| **Velocity** (`velocity`) | modulation | 1 | How hard the stroke of the gate is, from 0 to 1, read when it starts. A harder one is brighter, and on the tambourine it meets the palm. On the güiro, it presses the stick harder. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio | bipolar | The sound, one channel for each voice. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Instrument** (`instrument`) | Maracas, Shaker, Tambourine, Sleigh bells, or Güiro | Maracas | Which one plays. A new one plays at once. |
| **Beads** (`beads`) | 0 to 1 (shown as 0% to 100%) | 50% | How many seeds, jingles, or bells. 50% is the instrument's usual number. |
| **Settling** (`settling`) | 0.3 to 4, logarithmic | 1 | How long they go on after a stroke: 1 is as long as the real one, and 2 is twice as long. |
| **Notches** (`notches`) | 2 to 12 mm, logarithmic | 5 mm | How far apart the notches are. |
| **Stroke** (`stroke`) | 0.1 to 2 m/s, logarithmic | 0.6 m/s | How fast the gate moves the stick. |
| **Size** (`size`) | 0.6 to 1.6, logarithmic | 1 | How big it is: 1 is the size of the real one. A bigger one is lower. |
| **Ring** (`ring`) | 0.3 to 3, logarithmic | 1 | How long each hit rings: 1 is as long as on the real one, and 2 is twice as long. |
| **Hardness** (`hardness`) | 0 to 1 (shown as 0% to 100%) | 50% | How hard the beads or the stick are: more is brighter. 50% is the instrument's usual one. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks the hits. The same seed gives the same hits. |

## Panel

16 by 12 grid units.

- Body face
- Select: **Instrument** (`instrument`)
- Number: **Seed** (`seed`)
- Knob: **Size** (`size`)
- Knob: **Beads** (`beads`)
- Knob: **Notches** (`notches`)
- Knob: **Settling** (`settling`)
- Knob: **Stroke** (`stroke`)
- Knob: **Ring** (`ring`)
- Knob: **Hardness** (`hardness`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## How it plays

Cable an [LFO](loom.mod.lfo.md) into **Motion**. It is the hand that shakes the instrument, and no gate is needed. A faster LFO throws the beads harder, so it is louder. A still hand is silent, wherever it is.

A rhythm or a keyboard into **Gate** plays it too. The start of the gate is one stroke, and its end is the lighter stroke back, so a longer gate moves the second hit. Motion and Gate add up.

On the **Güiro**, the hand holds a stick. Motion draws it over the notches, and each notch knocks it once. A gate draws it from one end to the other, for as long as the gate is high.

Nothing is recorded. On the **Maracas**, the **Tambourine**, and the **Sleigh bells**, every loose part is followed on its own: 40 peas in a gourd, 8 pairs of jingles on their pins, 12 bells on a strap. A part keeps its speed when the hand turns, so it flies across its gap, meets the far wall, and bounces until it rests. Each bounce wakes tones: the peas wake the short tones of the gourd, and each jingle and each bell has tones of its own, which no two share. The strap of the sleigh bells bends, so its bells follow the hand one after another.

A hand that moves slowly and not far leaves the parts lying on their wall, and there is no sound. Make the LFO on **Motion** faster or deeper, or play strokes with **Gate**.

A stroke of the gate sounds at once. A player starts the hand a moment early, so that the first part lands on the beat, and the gate does the same.

The **Shaker** is fine grains in a metal tube. They are not followed one by one. They share one energy, which dies away, and each hit comes at a random moment and is as strong as the energy that is left.

The face shows the shell where the hand is, with its beads. They fly as high as their energy. The picture has fewer beads than the sound. For the güiro it shows the stick on its notches, with a dot where it knocks.

## Accents and groove

These instruments carry a rhythm by their accents: a few strong strokes among many light ones. Send **Velocity** a value for each step, high on the accents and about 30% to 50% between them.

- **A harder stroke is brighter and sharper,** not only louder, because fast beads wake more of the high tones and land together.
- **On the Tambourine, a strong stroke meets the palm.** Below about half Velocity you hear only the jingles. Near 100% you also hear the skin and the wooden rim.
- **There and back:** let the gate last one sixteenth, and play an eighth apart. The end of each gate is the lighter stroke back, on the sixteenth between. For a stroke back that swings with a [Clock](loom.clock.clock.md), cable the Clock's **Phase** into the sequencer's **Phase**, with its **Division** at 1 and its **Gate length** at 100%. With the Clock's Trigger in **Clock**, the sequencer only knows how long the last step was, and the stroke back comes early.

Open `patch-library/patches/shaken-groove.ron` for a whole bar of it: maracas, tambourine, güiro, clave, and hand drum.

## Playing techniques

- **A shaker that follows the beat:** set the LFO's **Sync** to Synced, and its **Cycles** to 8. In a 4/4 bar that is two waves to a beat, there and back each time. The Transport must run.
- **A player who speeds up:** assign a slow LFO to the Rate of the one in Motion.
- **Uneven hands:** set the LFO's **Shape** to Ramp up. The hand goes slowly one way and comes back at once, so there is one hard throw in each wave and not two.
- **A long scrape and two short ones:** on the güiro, send gates of different lengths.
- **A duller, bigger one:** turn **Hardness** down, and **Size** up.
- **Several players:** play it with a polyphonic keyboard, or use more than one with a different **Seed**. Each voice has its own hits.

**Beads** and **Hardness** are the usual ones for that instrument at 50%. **Velocity** is read at the start of the gate. Everything else acts at once, a new **Instrument** too.

## Which controls show

- **Beads** and **Settling:** the maracas, the shaker, the tambourine, and the sleigh bells.
- **Notches** and **Stroke:** the güiro, in their place.

The other controls show for every instrument.

## Where the numbers come from

The method is from published work on shaken and scraped sounds, and on balls that bounce between walls. Two regions of the güiro's tones are from a listening test. Where the tones of the tambourine, the sleigh bells, and the maracas lie, and how long they ring, follows our own measurements of recordings of full-size instruments that are free to use. The sizes of the gaps and the numbers of parts are those of such instruments. Every other number is a round number of our own.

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

- [How struck things ring](../learn/how-struck-things-ring.md): what each small hit wakes.
- [Drum](loom.acoustic.drum.md)
- [Bars and Bells](loom.acoustic.bars-and-bells.md)
- [LFO](loom.mod.lfo.md)
- [Multi-Lane Sequencer](loom.seq.lanes.md): a rhythm and its accents in one row.
- [Euclidean Rhythm](loom.gate.euclidean.md)
