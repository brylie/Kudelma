# Bassoon

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A low double reed with a curved bocal. Vent selected attacks to start in the upper register or cushion the reed with the lips as the note grows.

| | |
|---|---|
| ID | `core.acoustic.bassoon` |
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
| **Bocal** (`bocal`) | -15 to 15 mm | 0 mm | Millimetres added to the curved tube between the reed and bore. Pull it out to lower the note, especially on high keys. |
| **Vent** (`vent`) | 0 to 1 (shown as 0% to 100%) | 100% | How far the vent opens on the next attack. On A3 through C4 and D4, open it further to hear less of the lower octave. Other notes ignore it. |
| **Lip cushion** (`lip_cushion`) | 0 to 1 (shown as 0% to 100%) | 50% | How far the lips cushion the reed. A softer edge takes less air and the blades close sooner. |
| **Vibrato** (`vibrato`) | 0 to 26 cents | 3.4 cents | How far the player rocks the pitch either way in cents. The movement grows after the attack. |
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
- Knob: **Bocal** (`bocal`)
- Knob: **Vent** (`vent`)
- Knob: **Lip cushion** (`lip_cushion`)
- Knob: **Vibrato** (`vibrato`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play a short bass figure or a singing line above it. This bassoon covers B flat 1 to D5.

**Try this:** Play several short A3s. Close the Vent for the next note and listen for a lower start. Open it again and soften the tone with Lip cushion while you hold a note.

## Example patch

Play A3 on the on-screen keyboard. Move **Lip cushion** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Cushioning the bassoon reed"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato", "octave": -1}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.bassoon@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "lip_cushion"), depth: 0.44),
    ],
)
```

## Why it works this way

The vent opens briefly at the start of A3 through C4 and D4. Other notes ignore it. At 0% you hear the lower octave at first. Open **Vent** further to hear less of it, or set it to 100% to start in the upper register. Pulling out the Bocal adds length to the tube and lowers the pitch. The same extra length has a larger effect on high notes.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Oboe](core.acoustic.oboe.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
