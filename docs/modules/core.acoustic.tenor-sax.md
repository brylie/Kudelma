# Tenor Saxophone

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A B flat tenor saxophone. Hum into the mouthpiece on a held note, then drop the jaw to bend it down.

| | |
|---|---|
| ID | `core.acoustic.tenor-sax` |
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
- Knob: **Growl** (`growl`)
- Knob: **Jaw drop** (`jaw_drop`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Add a rough edge to a warm low line. This B flat tenor saxophone covers sounding A flat 2 to E5.

**Try this.** Hold G3. Raise **Growl** slowly until you hear a hum rubbing against the note. Lower **Growl**, then raise **Jaw drop** to bend the note down.

## Example patch

Play G3 on the on-screen keyboard. Move **Growl** by hand or with the MIDI modulation wheel.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Hum into the note"),
    modules: [
        PatchModule(id: 1, kind: "core.control.keyboard@1", params: {"mode": "Legato", "octave": -1}),
        PatchModule(id: 2, kind: "core.io.midi-controller@1", params: {"controller": 1}),
        PatchModule(id: 3, kind: "core.acoustic.tenor-sax@1"),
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
        PatchModulation(source: (2, "out"), target: (3, "growl"), depth: 0.72),
    ],
)
```

## Why it works this way

The player hums into the mouthpiece. This changes the flow through the reed and brings out new frequencies around the harmonics. The height of the wave at the mouthpiece shows the strength of the hum.

Near middle C the second harmonic can be stronger than the first. Compare a gentle key with a firm one. Try **Subtone** in the inspector for a softer high end. If the reed closes, ease off **Pressure**.

The left gauge shows how much breath is left. The line below shows how much of the tube sounds. Choose **Endless** for a continuous note.

To breathe together, patch **Phase** from one [LFO](core.mod.lfo.md) to each player's **Lungs** input. At 0.25 Hz they breathe in for the last 0.4 seconds of every four seconds.

**Technique** takes effect on the next key. For a slur, keep **Gate** high as the pitch changes. To play from a MIDI keyboard, replace Keyboard with MIDI Note and connect the same three outputs.

## See also

- [How a breath becomes a note](../learn/how-a-breath-becomes-a-note.md)
- [Baritone Saxophone](core.acoustic.baritone-sax.md)
- [MIDI Note](core.io.midi-note.md)
- [MIDI Controller](core.io.midi-controller.md)
