# Clarinet

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A B flat clarinet, from a clear low register to a bright upper one. A firm attack lifts the odd harmonics and too much pressure shuts the reed.

| | |
|---|---|
| ID | `core.acoustic.clarinet` |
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
| **Pressure** (`pressure`) | 0 to 1.1 (shown as 0% to 110%) | 50% | How hard to blow. At 100% the resting reed closes. If the note stops, move back towards the middle. |
| **Reed opening** (`reed_opening`) | 0.15 to 0.9 (shown as 15% to 90%) | 49% | The gap at rest. A wider opening passes more air and shortens the breath. |
| **Breath noise** (`breath_noise`) | 0 to 1 (shown as 0% to 100%) | 10% | How much air you hear around the note as it passes the reed. |
| **Brightness** (`brightness`) | 0 to 1 (shown as 0% to 100%) | 50% | How far the upper harmonics carry through the bore and bell. Move it while holding a note. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

22 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Knob: **Reed opening** (`reed_opening`)
- Knob: **Breath noise** (`breath_noise`)
- Knob: **Brightness** (`brightness`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play a low, round melody or a clear line above other instruments. The notes from D3 to C6 suit this B flat clarinet, and the key you play is the note you hear.

**Try this:** Hold A4, then play it again with a firmer key. Listen for a second voice one octave above the note. Go down to D3 and listen for the hollow sound of the low register.

## Example patch

Play A4 on the on-screen keyboard. Move **Brightness** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "An open reed"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato"}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.clarinet@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "brightness"), depth: 0.48),
    ],
)
```

## Why it works this way

The reed closes against a mouthpiece. The returning wave in the tube makes it open again. That cycle favours the first, third and fifth harmonics low down. Pressure closes the gap in the picture. If the reed shuts, ease off Pressure until it opens again.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Bass Clarinet](core.acoustic.bass-clarinet.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
