# Note Monitor

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

Shows the last note and the last controller the MIDI input sent, to check a setup.

| | |
|---|---|
| ID | `loom.display.note-monitor` |
| Version | 1 |
| Family | Interface |
| Category | Display |

## Inputs

None.

## Outputs

None.

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Channel** (`channel`) | 0 to 16, whole numbers | 0 | The MIDI channel to listen to, from 1 to 16. 0 listens to all. |

## Panel

12 by 4 grid units.

- Readout: **Note** (`note`): The last note played.
- Readout: **Velocity** (`velocity`): How hard the last note was played, from 1 to 127.
- Readout: **Controller** (`controller`): The last controller moved: a controller number, the pitch bend, or the pressure.
- Readout: **Value** (`value`): The last controller's value: 0 to 127, or -8192 to 8191 for pitch bend.

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->
