# Duduk

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

An Armenian duduk in A with a wide double reed on a cylindrical bore. Bend with the lips, change the bridle or cover a tone hole.

| | |
|---|---|
| ID | `core.acoustic.duduk` |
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
| **Pressure** (`pressure`) | 0 to 1.1 (shown as 0% to 110%) | 54% | How hard to blow. At 100% the resting reed closes. If the note stops, move back towards the middle. |
| **Bridle** (`bridle`) | 0.1 to 0.9 (shown as 10% to 90%) | 50% | Reed opening set by the band around the blades. A wider opening lowers the pitch and spends more air. |
| **Lip bend** (`lip_bend`) | -120 to 200 cents | 0 cents | How far the lips bend the note up or down in cents, before the finger moves. |
| **Hole cover** (`hole_cover`) | 0 to 1 (shown as 0% to 100%) | 0% | How far a finger covers the tone hole. Full cover lowers the pitch a whole tone. Half cover lets more air through. |
| **Lip vibrato** (`lip_vibrato`) | 0 to 38 cents | 1.6 cents | How far the lips rock the note in cents. Set it to 0 for a steady dam under a moving part. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

25 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Knob: **Bridle** (`bridle`)
- Knob: **Lip bend** (`lip_bend`)
- Knob: **Hole cover** (`hole_cover`)
- Knob: **Lip vibrato** (`lip_vibrato`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play a moving line over a second player's held note, the dam. This duduk in A sounds from F sharp 3 to A4, and the lips can take the top up to B4.

**Try this:** Hold D4 over the dam. Cover the hole halfway, then all the way. Listen for the extra air in the middle and the pitch settling a whole tone lower.

## Example patch

Press **Toggle** on the Button module to start the dam, a steady A3. Play D4 on the on-screen keyboard. Move **Hole cover** by hand or with the MIDI modulation wheel. Press **Toggle** again to stop the dam.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "A line and its dam"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato"}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.duduk@1"),
        PatchModule(id: 4, kind: "core.io.audio-out@1"),
        PatchModule(id: 5, kind: "core.control.button@1", label: Some("Dam")),
        PatchModule(id: 6, kind: "core.pitch.constant@1", params: {"semitones": -3}),
        PatchModule(id: 7, kind: "core.acoustic.duduk@1", label: Some("Dam on A3"), params: {"breath_length": "Endless", "lip_vibrato": 0.0, "seed": 2}),
        PatchModule(id: 8, kind: "core.mix.mixer@1", params: {"level1": 0.8, "level2": 0.45}),
        PatchModule(id: 9, kind: "core.clock.transport@1"),
    ],
    cables: [
        PatchCable(from: (1, "pitch"), to: (3, "pitch")),
        PatchCable(from: (1, "gate"), to: (3, "gate")),
        PatchCable(from: (1, "velocity"), to: (3, "velocity")),
        PatchCable(from: (5, "gate"), to: (7, "gate")),
        PatchCable(from: (6, "out"), to: (7, "pitch")),
        PatchCable(from: (3, "out"), to: (8, "in1")),
        PatchCable(from: (7, "out"), to: (8, "in2")),
        PatchCable(from: (8, "out"), to: (4, "in")),
    ],
    modulation: [
        PatchModulation(source: (2, "out"), target: (3, "hole_cover"), depth: 1.0),
    ],
)
```

## Why it works this way

The band around the broad double reed sets its opening. The player's lips and finger bend the same note. The corner shows their combined bend in cents before vibrato. A hundred cents is a semitone. On the second player Endless lets you hold the dam without a break.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Oboe](core.acoustic.oboe.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
