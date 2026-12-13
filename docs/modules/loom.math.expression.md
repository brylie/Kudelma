# Expression

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

Works out a short formula you type, such as a * b + 0.1, on inputs a, b, c, and d at each sample. It knows + - * / % ^, comparisons, and, or, not, c ? x : y, pi, and functions such as sin, min, clamp, and mix, and outputs 0 while the formula has an error.

| | |
|---|---|
| ID | `loom.math.expression` |
| Version | 1 |
| Family | Logic and math |
| Category | Math |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **A** (`a`) | modulation | 0 | A value the formula reads by this input's name. 0 with no cable. |
| **B** (`b`) | modulation | 0 | A value the formula reads by this input's name. 0 with no cable. |
| **C** (`c`) | modulation | 0 | A value the formula reads by this input's name. 0 with no cable. |
| **D** (`d`) | modulation | 0 | A value the formula reads by this input's name. 0 with no cable. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | modulation | bipolar | The formula's value. It never reaches infinity, and is 0 while the formula has an error. |

## Parameters

None.

## Panel

12 by 2 grid units.

- Readout: **Out** (`out`): The output's value, for the readout.

<!-- Hand-written notes go below this line. `loom modules --markdown` keeps them. -->

## The formula

Type the formula in the inspector's **Formula** field and press Enter or **Apply**. A formula with an error is not applied: the field names the character where the error is, and the module keeps the last formula that worked. The tile reads the formula and the output, such as `a * b + 0.1 = 0.30`.

What a formula can use:

- `a`, `b`, `c`, `d`: the four inputs. With no cable an input is 0.
- `pi`: 3.14159…
- `+ - * /`: arithmetic. A division by 0 gives 0.
- `%`: the remainder, with the sign of the divisor. `a % 1` wraps a phase into 0 to 1.
- `^`: a power. `2^3^2` is 2⁹, and `-a^2` is −(a²).
- `< <= > >= == !=`: a comparison, 1 or 0. Only one per level: `a < b < c` is an error.
- `and`, `or`, `not`: logic, 1 or 0. A value counts as true above 0.2, as on a gate input.
- `c ? x : y`: `x` where `c` is true, else `y`.
- `abs sign floor ceil round frac sqrt exp log log2 sin cos tan tanh`: functions of one value.
- `min max pow atan2 step`: functions of two values. `step(edge, x)` is 1 where `x` is at least `edge`.
- `clamp mix`: functions of three values, `clamp(x, low, high)` and `mix(x, y, t)`.

A formula holds at most 256 characters. It never reaches infinity: a result too large holds at the largest number, and one that is not a number gives 0.

Examples:

- A wavefolder: `sin(a * pi * (1 + b * 4))`
- A gate that is open while A is high and B is not: `a > 0.5 and not b`
- A crossfade of A and B by C: `mix(a, b, c)`
- A phase that wraps: `(a + b) % 1`

The full rules are in the [Expression specification](../design/expression.md).

## Example patch

A sine goes through a wavefolder written as a formula. The constant on B sets how hard it folds.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Formula Wavefolder"),
    modules: [
        PatchModule(id: 1, kind: "loom.osc.sine@1"),
        PatchModule(id: 2, kind: "loom.math.constant@1", params: {"value": 0.5}),
        PatchModule(id: 3, kind: "loom.math.expression@1", data: {"formula": Text("sin(a * pi * (1 + b * 4)) * 0.5")}),
        PatchModule(id: 4, kind: "loom.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "out"), to: (3, "a")),
        PatchCable(from: (2, "out"), to: (3, "b")),
        PatchCable(from: (3, "out"), to: (4, "in")),
    ],
)
```

## See also

- [Function](loom.math.function.md)
- [Divide](loom.math.divide.md)
