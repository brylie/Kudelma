# Baritone Saxophone

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

An E flat baritone saxophone with a low A key. Open the reed for a broader low note and bring in vibrato with the jaw.

| | |
|---|---|
| ID | `core.acoustic.baritone-sax` |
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
| **Reed opening** (`reed_opening`) | 0.15 to 0.85 (shown as 15% to 85%) | 50% | The gap at rest. A wider opening uses more air and takes more pressure to close. |
| **Jaw drop** (`jaw_drop`) | 0 to 1 (shown as 0% to 100%) | 0% | How far the lower jaw falls. Ease it down to lower the note and lift it to return to the key. |
| **Subtone** (`subtone`) | 0 to 1 (shown as 0% to 100%) | 0% | How much the lip cushions the reed. Raise it for a softer sound with more air and fewer high harmonics. |
| **Growl** (`growl`) | 0 to 1 (shown as 0% to 100%) | 0% | How strongly the player hums into the mouthpiece. Listen for a rough edge on the note. |
| **Jaw vibrato** (`jaw_vibrato`) | 0 to 35 (shown as 0 cents to 35 cents) | 0 cents | How far the jaw rocks the pitch either way after the attack. At zero you still hear small changes in the breath. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

20 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Knob: **Reed opening** (`reed_opening`)
- Knob: **Jaw vibrato** (`jaw_vibrato`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play a low reed part with enough time for each note to open up. This E flat baritone saxophone covers sounding C2 to A4. Its low A key gives you sounding C2.

**Try this.** Hold F2 for a few seconds. Listen to the high notes inside the low one. Raise **Jaw vibrato** to 12 cents and compare a short attack with a sustained note.

## Example patch

Play F2 on the on-screen keyboard. Move **Jaw vibrato** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Low F with vibrato"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato", "octave": -2}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.baritone-sax@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "jaw_vibrato"), depth: 0.34285715),
    ],
)
```

## Why it works this way

The lip follows the pressure more slowly in the low register. Air and the bell change different harmonics even with **Jaw vibrato** at zero. Adding vibrato rocks the pitch about five times a second after the attack. The white lines show how far the jaw swings.

Widen **Reed opening** to use more air. If the reed closes, ease off **Pressure**. Try **Growl** and **Subtone** separately in the inspector.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Tenor Saxophone](core.acoustic.tenor-sax.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
