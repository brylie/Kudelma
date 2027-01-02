# Violin

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A high solo string. Draw the bow near the bridge for a bright edge.

| | |
|---|---|
| ID | `core.acoustic.violin` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | 0 | The note, followed at once, for slides and vibrato. 0 is middle C, and +0.1 is one octave up. |
| **Gate** (`gate`) | gate | 0 | The bow is on the string and moves while the gate is high. A rising edge starts a note. |
| **Velocity** (`velocity`) | modulation | 1 | How much of Speed the bow has, from 0 to 1, followed while the note is held. For Pizzicato, how far the string is pulled, read when the note starts. |
| **Arm** (`arm`) | modulation | 0 | Where the arm is, from -1 to 1, which is the length of the bow. Moving it draws the bow, with no gate needed. An LFO here plays. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio | bipolar | The sound, one channel for each voice. |
| **Bow** (`bow`) | modulation | unipolar | Where on the bow the string is, from 0 at its start to 1 at its end. It goes up with one stroke and down with the next. An Endless bow goes up, or down when Speed is below 0 or the arm moves back, and goes on from the other end. |
| **Turn** (`turn`) | gate | unipolar | A trigger each time the bow begins to go the other way. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Technique** (`technique`) | Détaché, Legato, Martelé, Staccato, Spiccato, Tremolo, Harmonic, High harmonic, or Pizzicato | Détaché | What the bow or the hand does with the next note. Détaché is a new stroke for each, and Legato one long one. Martelé is a short, hard one, Staccato is short and stopped, and Spiccato bounces. Tremolo trembles. Harmonic is an octave up, and High harmonic two, thin and soft. Pizzicato is plucked. |
| **Speed** (`speed`) | -0.6 to 0.6 m/s | 0.2 m/s | How fast the bow moves. Below 0 it moves the other way, and at 0 it is still and silent. Not used when plucked. |
| **Weight** (`weight`) | 0.08 to 1.5 (shown as 8% to 150%) | 40% | How hard the bow presses, as a share of what the string bears. Above 60% the note goes flat, and past 100% it growls. Not used when plucked. |
| **Position** (`position`) | 0.04 to 0.25 (shown as 4% to 25%) | 10% | Where the bow is, as a share of the string from the bridge. Nearer the bridge is brighter. |
| **Bow length** (`bow_length`) | Endless or Turns | Turns | Turns: the bow goes the other way when it reaches its end. Endless: it has no end. Not used when plucked. |
| **Body** (`body`) | 0 to 1 (shown as 0% to 100%) | 80% | From the string alone to the body alone. |
| **Mute** (`mute`) | 0 to 1 (shown as 0% to 100%) | 0% | A weight on the bridge, which makes the sound darker and softer. |
| **Hair** (`hair`) | 0 to 1 (shown as 0% to 100%) | 40% | How rough the hair of the bow is, which is its noise. Not used when plucked. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Picks the noise of the hair and how the hand drifts. The same seed gives the same noise. A new one starts with the next note, or the arm's next stroke. |
| **Vibrato** (`vibrato`) | 0 to 50 cents | 12 cents | How far the hand rocks the pitch up and down, about six times a second. It starts a moment after each note and drifts as a player's does. At 0 the hand is still. Harmonics have none. A patched pitch moves the note as well. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

26 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Bow length** (`bow_length`)
- Knob: **Speed** (`speed`)
- Knob: **Weight** (`weight`)
- Knob: **Position** (`position`)
- Knob: **Hair** (`hair`)
- Knob: **Body** (`body`)
- Knob: **Mute** (`mute`)
- Knob: **Vibrato** (`vibrato`)
- Number: **Seed** (`seed`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Each key plays a solo part. A light key slows the bow and softens the high tones. A moving signal on **Arm** can draw the bow on its own.

**Try this:** Hold A4 and ease the bow towards the bridge. Listen for a brighter edge as the pressure rises.

## Example patch

Play the on-screen keyboard. The modulation wheel raises **Weight**. You can also turn the knob by hand.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Violin with a wheel"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato"}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.violin@1", params: {"octave": 1.0}),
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
        PatchModulation(source: (2, "out"), target: (3, "weight"), depth: 0.4),
    ],
)
```

## Why it works this way

The hand begins to rock after the note starts. The pitch moves through narrow resonances of the wooden body. A harmonic uses a lighter bow and a still finger.

## See also

- [How the string works](../learn/how-a-bow-sticks-and-slips.md)
- [Bowed String](core.acoustic.bowed-string.md)
- [The specification](../design/bowed-string.md)
