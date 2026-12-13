# XY Pad

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

A point on a square: its X and Y, and four corner levels that blend at a steady loudness.

| | |
|---|---|
| ID | `loom.control.xy-pad` |
| Version | 1 |
| Family | Interface |
| Category | Control |

## Inputs

None.

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **X** (`x`) | modulation | unipolar | The point's place from left to right, from 0 to 1. |
| **Y** (`y`) | modulation | unipolar | The point's place from bottom to top, from 0 to 1. |
| **Top left** (`top_left`) | modulation | unipolar | Loudest with the point in the top left corner. The four corners always blend to the same power. |
| **Top right** (`top_right`) | modulation | unipolar | Loudest with the point in the top right corner. The four corners always blend to the same power. |
| **Bottom left** (`bottom_left`) | modulation | unipolar | Loudest with the point in the bottom left corner. The four corners always blend to the same power. |
| **Bottom right** (`bottom_right`) | modulation | unipolar | Loudest with the point in the bottom right corner. The four corners always blend to the same power. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **X** (`x`) | 0 to 1 | 0.5 | The point's place from left to right. |
| **Y** (`y`) | 0 to 1 | 0.5 | The point's place from bottom to top. |

## Panel

6 by 6 grid units.

- XY pad: **X** (`x`), **Y** (`y`)

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->
