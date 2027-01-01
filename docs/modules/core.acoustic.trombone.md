# Trombone

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A tenor trombone. Slide between pitches, add the F attachment and open or close a plunger over the bell.

| | |
|---|---|
| ID | `core.acoustic.trombone` |
| Version | 1 |
| Family | Sources |
| Category | Acoustic |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | 0 | Sounding pitch, with 0 at middle C and +0.1 one octave up. Change it with Gate high to slur. |
| **Gate** (`gate`) | gate | 0 | The player starts a note when Gate rises and releases air when it falls. |
| **Velocity** (`velocity`) | modulation | 1 | Key strength from 0 to 1. A gentle key uses less air, starts more softly and changes the tone. |
| **Lungs** (`lungs`) | phase | own phase | A phase from 0 to 1 leads the breath, with the last tenth for breathing in. Gate still starts and stops the note. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio | bipolar | The sound, one channel for each voice. |
| **Breath** (`breath`) | phase | unipolar | How much air the player has used, from 0 to 1. This follows Lungs when connected and stays at 0 on Endless without a cable. |
| **Turn** (`turn`) | gate | unipolar | One trigger when the player starts to breathe in on a held key. A low Gate keeps Turn silent even while Lungs moves. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Pressure** (`pressure`) | 0 to 1 (shown as 0% to 100%) | 60% | How hard to blow into the mouthpiece. A firm stroke fills the bell sooner and brings out the upper harmonics. |
| **Slide travel** (`slide_travel`) | 0 to 620 (shown as 0 mm to 620 mm) | 0 mm | How far the slide travels from the keyed pitch, in millimetres. Each arm adds that length to the air column. |
| **Lip slur** (`lip_slur`) | -1 to 1 (shown as −100% to 100%) | 0% | Ease the lips down or up. Pass 72% either way to reach the next resonance. Come back inside 68% to return to the keyed note. |
| **F trigger** (`f_trigger`) | 0 to 1 (shown as 0% to 100%) | 0% | How far the trigger opens the F attachment. Fully down it lowers the keyed note by a fourth with the slide in. |
| **Plunger** (`plunger`) | 0 to 1 (shown as 0% to 100%) | 0% | How far the plunger closes over the bell. Move it while playing to shape the upper harmonics. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

27 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Fader: **Slide travel** (`slide_travel`)
- Knob: **Lip slur** (`lip_slur`)
- Knob: **F trigger** (`f_trigger`)
- Knob: **Plunger** (`plunger`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Slide between notes or colour a held chord with the plunger. This tenor trombone responds to sounding notes from E2 to C5.

**Try this:** Play B flat 3. Press F trigger with the slide in to reach F3, then move Slide travel a little. Return the slide, let the trigger go and close the Plunger slowly.

## Example patch

Play B flat 3 on the on-screen keyboard. Move **Slide travel** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Two arms of a slide"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato", "octave": -1}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.trombone@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "slide_travel"), depth: 1.0),
    ],
)
```

## Why it works this way

Pitch already sets the note. Both arms of the slide lengthen the air column as you move it out. The trigger opens a longer route. Lip slur switches to a neighbouring resonance near either end. Pull back towards the middle to return.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Horn](core.acoustic.horn.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
