# Ocarina

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A vessel flute with one main resonance. Dip the pitch with a finger or vary the air without jumping an octave.

| | |
|---|---|
| ID | `core.acoustic.ocarina` |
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
| **Pressure** (`pressure`) | 0 to 1 (shown as 0% to 100%) | 50% | How hard to blow. More pressure raises the note a little without a register jump. |
| **Area covered** (`area_covered`) | 0 to 0.25 (shown as 0% to 25%) | 0% | How much of the open area a finger covers. Less open area lowers the pitch. |
| **Finger vibrato** (`finger_vibrato`) | 0 to 0.06 (shown as 0% to 6%) | 0% | How much more of the opening a finger covers on each dip, about five times a second. |
| **Vessel** (`vessel`) | Standard or Small | Standard | Size and colour of the hollow body. Standard suits A4 to D flat 6. Small suits B flat 5 to B6. |
| **Wind noise** (`wind_noise`) | 0 to 1 (shown as 0% to 100%) | 18% | How much of the hiss around the jet reaches the listener. |
| **Breath movement** (`breath_movement`) | 0 to 1 (shown as 0% to 100%) | 50% | How far the flow of air varies on its own. Raise it for a more uneven held note. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

28 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Two-way box: **Vessel** (`vessel`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Knob: **Area covered** (`area_covered`)
- Knob: **Finger vibrato** (`finger_vibrato`)
- Knob: **Wind noise** (`wind_noise`)
- Knob: **Breath movement** (`breath_movement`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Give a quiet melody a round sound with a little hiss. Standard suits A4 to D flat 6. Try Small for B flat 5 to B6.

**Try this:** Hold E5. Turn Breath movement down, then bring it back. Add some Wind noise. Finally raise Finger vibrato and listen for a regular dip in pitch against the uneven breath.

## Example patch

Play E5 on the on-screen keyboard. Move **Finger vibrato** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "A moving finger"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato", "octave": 1}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.ocarina@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "finger_vibrato"), depth: 0.75),
    ],
)
```

## Why it works this way

The air in the vessel moves as a whole. Partly closing a hole lowers its resonance. The finger in the picture follows that movement. Stronger breath raises the pitch a little without the jump to another register that you hear on a flute.

The left gauge shows how much breath is left. The line below grows on lower notes. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Pan Flute](core.acoustic.pan-flute.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
