# Pan Flute

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A row of stopped pipes. Tilt a pipe to lower its note, blow across the rim for a puff of air or overblow to the third harmonic.

| | |
|---|---|
| ID | `core.acoustic.pan-flute` |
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
| **Pressure** (`pressure`) | 0 to 1 (shown as 0% to 100%) | 54% | How hard to blow across the rim. Overblowing favours the third harmonic. |
| **Tilt away** (`tilt_away`) | 0 to 1 (shown as 0% to 100%) | 0% | How far to tip the pipe away. At full tilt the note falls one semitone. |
| **Lip opening** (`lip_opening`) | 0 to 1 (shown as 0% to 100%) | 50% | How wide the lips open. A wider jet uses more air. |
| **Percussive air** (`percussive_air`) | 0 to 1 (shown as 0% to 100%) | 12% | How much of the jet spills over the rim. A strong puff leaves the low tone under bands of air. |
| **Breath vibrato** (`breath_vibrato`) | 0 to 1 (shown as 0% to 100%) | 0% | Depth of a pulse in the jet at 4.7 Hz. It changes both strength and pitch. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

26 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Knob: **Tilt away** (`tilt_away`)
- Knob: **Lip opening** (`lip_opening`)
- Knob: **Percussive air** (`percussive_air`)
- Knob: **Breath vibrato** (`breath_vibrato`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Play a row of pipes from F4 to C7. Start each note with a puff or hold it with a pulse of breath.

**Try this:** Hold A4 and turn Tilt away all the way up. The sound falls to A flat. Bring it back, add Percussive air and raise Breath vibrato a little.

## Example patch

Play A4 on the on-screen keyboard. Move **Tilt away** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Tilt the rim"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato"}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.pan-flute@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "tilt_away"), depth: 1.0),
    ],
)
```

## Why it works this way

Each pipe is closed at the foot. The next strong resonance is an octave and a fifth above the first. Pressure can bring it forward. Tilting the rim changes how the air meets it and lowers the note without moving to a different pipe.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Ocarina](core.acoustic.ocarina.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
