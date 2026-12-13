# Key State

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

Reports whether one key is held on the MIDI input, whether any key is, and how many are.

| | |
|---|---|
| ID | `loom.io.key-state` |
| Version | 1 |
| Family | Interface |
| Category | I/O |

## Inputs

None.

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Held** (`held`) | gate | unipolar | High while the chosen key is held. |
| **Any** (`any`) | gate | unipolar | High while at least one key is held. |
| **Count** (`count`) | modulation | unipolar | How many keys are held, on the channels it listens to. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Key** (`key`) | -60 to 67 st, whole numbers | 0 st | The key to watch, in semitones from middle C: 0 is C4, MIDI note 60. |
| **Channel** (`channel`) | 0 to 16, whole numbers | 0 | The MIDI channel to listen to, from 1 to 16. 0 listens to all. |

## Panel

12 by 5 grid units.

- Number: **Key** (`key`)
- Number: **Channel** (`channel`)
- Light: **Held** (`held`): Lit while the chosen key is held.
- Light: **Any** (`any`): Lit while any key is held.
- Readout: **Count** (`count`): How many keys are held.

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->
