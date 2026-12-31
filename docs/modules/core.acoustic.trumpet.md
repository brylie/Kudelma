# Trumpet

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A B flat trumpet. Stop the first valve halfway to hear air through the piston, or change the mute on a held note.

| | |
|---|---|
| ID | `core.acoustic.trumpet` |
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
| **First valve** (`first_valve`) | 0 to 1 (shown as Key pitch to 100%) | Key pitch | How far the first piston moves. At 50% the air path narrows. At 100% the pitch falls a whole tone. |
| **Second valve** (`second_valve`) | 0 to 1 (shown as Key pitch to 100%) | Key pitch | How far the second piston moves. Press it all the way to lower the open note one semitone. |
| **Third valve** (`third_valve`) | 0 to 1 (shown as Key pitch to 100%) | Key pitch | How far the third piston moves. Fully down, it lowers the open note three semitones. |
| **Third slide** (`third_slide`) | 0 to 35 (shown as Key pitch to 35 mm) | Key pitch | Millimetres the third slide moves out. With the first and third valves down, pull it out about 17 mm to correct the pitch. It has no effect with the third valve up. |
| **Mute** (`mute`) | Open, Straight, or Cup | Open | Change the bell while you play. Straight brings out a narrow, bright band. Cup softens the upper harmonics. |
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
- Knob: **Lip slur** (`lip_slur`)
- Knob: **First valve** (`first_valve`)
- Select: **Mute** (`mute`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Give a melody a clear attack, then change its colour without lifting the key. This B flat trumpet plays at sounding pitch from E3 to D6.

**Try this.** Hold middle C. Turn **Half valve** to 50% and hear the air around the note. Go all the way down and the note clears at B flat 3. Return to zero. Switch **Mute** from Open to Straight, then Cup, on one breath.

## Example patch

Play C4 on the on-screen keyboard. Move **Half valve** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Through half valve"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1"),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.trumpet@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "first_valve"), depth: 1.0),
    ],
)
```

## Why it works this way

Each valve adds a loop of pipe. Halfway down a piston partly blocks both routes. The panel and **First valve** in the inspector move the same piston. **Key pitch** means the piston is up.

With C4 held, press the first and third valves fully. The note sounds a little sharp of G3. Pull **Third slide** out about 17 mm to bring it in tune. Add the second valve for F sharp 3 and try 32 mm. A lip slur crosses to a neighbouring resonance past 72% and returns inside 68%.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Trombone](core.acoustic.trombone.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
