# Tuba

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A contrabass tuba in C. Slur down to the pedal or combine the fourth and long fifth valves in the low register.

| | |
|---|---|
| ID | `core.acoustic.tuba` |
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
| **Pressure** (`pressure`) | 0 to 1 (shown as 0% to 100%) | 60% | How hard to blow. Higher pressure brings out the upper harmonics and uses more air. |
| **Lip slur** (`lip_slur`) | -1 to 1 (shown as −100% to 100%) | 0% | Ease the lips down or up. Pass 72% either way to reach the next resonance. Come back inside 68% to return to the keyed note. |
| **First valve** (`first_valve`) | 0 to 1 (shown as Key pitch to 100%) | Key pitch | Press fully to lower the open note a whole tone. With the fourth down, use the long fifth instead for a full tone. |
| **Fourth valve** (`fourth_valve`) | 0 to 1 (shown as Key pitch to 100%) | Key pitch | How far the fourth valve moves. Fully down it lowers C2 to G1. Add the long fifth to reach F1. |
| **Long fifth valve** (`long_fifth_valve`) | 0 to 1 (shown as Key pitch to 100%) | Key pitch | How far the long fifth valve moves. It adds enough tubing to lower the note a whole tone with the fourth valve down. |
| **Technique** (`technique`) | Tongued, Soft, Accent, Flutter, or Staccato | Tongued | How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts the air after 150 ms. |
| **Breath length** (`breath_length`) | Turns or Endless | Turns | Turns leaves a 180 ms pause to take a breath when the air runs out. Endless holds a drone. A cable on Lungs leads either way. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Chooses the small changes of pressure, tuning and air noise. Each voice has its own stream. A new seed takes effect on the next note. |
| **Octave** (`octave`) | -4 to 4 oct, whole numbers | 0 oct | Shifts the pitch in octaves. |

## Panel

28 by 12 grid units.

- Body face
- Select: **Technique** (`technique`)
- Two-way box: **Breath length** (`breath_length`)
- Number: **Seed** (`seed`)
- Knob: **Pressure** (`pressure`)
- Knob: **Lip slur** (`lip_slur`)
- Knob: **First valve** (`first_valve`)
- Knob: **Fourth valve** (`fourth_valve`)
- Knob: **Long fifth valve** (`long_fifth_valve`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Give a brass chord a low foundation or play a bass line with a soft front to each note. This contrabass tuba in C covers C1 to C4.

**Try this.** Hold C2. Ease **Lip slur** below −72% to reach pedal C1, then back past −68% to return. Set the keyboard one octave lower and try the opposite motion from C1. The wheel moves the lips down on this patch.

## Example patch

Play C2 on the on-screen keyboard. Move **Lip slur** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Down to pedal C"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"octave": -2}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.tuba@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "lip_slur"), depth: -0.5),
    ],
)
```

## Why it works this way

The lips can settle on different resonances of the same column of air. The white mark at the mouthpiece follows the lips. The pedal is the lowest resonance. Listen for the upper harmonics that help you hear it on a small speaker.

With the lips centred, press **Fourth valve** fully for G1 from C2. Add **Long fifth valve** for F1. Swap the long fifth for **First valve** and listen for a slightly sharp F. The first valve lowers the open note a whole tone. The longer air column needs more tubing for the same interval.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Horn](core.acoustic.horn.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
