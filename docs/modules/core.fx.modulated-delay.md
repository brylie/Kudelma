# Modulated Delay

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

A short delay whose time sweeps, mixed with the dry sound: chorus, ensemble, flanger, vibrato, and doubling.

| | |
|---|---|
| ID | `core.fx.modulated-delay` |
| Version | 1 |
| Family | Filters and effects |
| Category | Effect |
| Fills roles | [Effect](core.role.effect.md) |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **In** (`in`) | audio, stereo | 0 | The sound to modulate. |
| **Phase** (`phase`) | phase | own phase | The sweep's phase. With nothing patched, the module's own phase at Rate or Note length. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Out** (`out`) | audio, stereo | bipolar | The dry sound and the moving copies, mixed. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Mode** (`mode`) | Chorus, Ensemble, Flanger, Through-zero, Vibrato, or Doubler | Chorus | What the delay does: Chorus, Ensemble, Flanger, Through-zero (its whole output is Delay late), Vibrato, or Doubler. |
| **Rate mode** (`rate_mode`) | Hertz or Notes | Hertz | Whether the sweep's rate is set in hertz or as a note at the tempo. |
| **Rate** (`rate`) | 0.01 to 10 Hz, logarithmic | 0.8 Hz | How many sweeps a second. |
| **Note length** (`note`) | 4 bars, 4 bars dotted, 4 bars triplet, 2 bars, 2 bars dotted, 2 bars triplet, 1 bar, 1 bar dotted, 1 bar triplet, 1/2, 1/2 dotted, 1/2 triplet, 1/4, 1/4 dotted, 1/4 triplet, 1/8, 1/8 dotted, 1/8 triplet, 1/16, 1/16 dotted, 1/16 triplet, 1/32, 1/32 dotted, or 1/32 triplet | 1 bar | How long one sweep lasts, as a note at the tempo. |
| **Delay** (`delay`) | 0.0005 to 0.04 s, logarithmic | 0.012 s | The copies' delay in the middle of the sweep: about 1 to 5 ms for Flanger and Through-zero, 10 to 30 ms for the others. |
| **Depth** (`depth`) | 0 to 1 (shown as 0% to 100%) | 30% | How far the sweep moves the delay, as a share of Delay: 1 sweeps from none to twice. |
| **Feedback** (`feedback`) | -0.95 to 0.95 (shown as −95% to 95%) | 0% | How much of the copy comes back into the delay: ringing peaks between the notches. Far below 0 the peaks are where the notches were. |
| **Spread** (`spread`) | 0 to 1 (shown as 0% to 100%) | 50% | How far apart the two sides' sweeps run: from together to a quarter of a sweep apart. |
| **Mix** (`mix`) | 0 to 1 (shown as 0% to 100%) | 50% | How much of the moving copies: half gives the deepest notches. |
| **Output** (`output`) | 0 to 3.981072 (shown as −∞ to +12.0 dB) | 0.0 dB | The level of the mixed sound. |
| **Copies** (`copies`) | 2 to 6, whole numbers | 3 | How many copies a side in Ensemble, their sweeps spaced evenly. |
| **Seed** (`seed`) | 1 to 65535, whole numbers | 1 | Which drift the Doubler takes: the same seed gives the same drift. |

## Panel

24 by 6 grid units.

- Select: **Mode** (`mode`)
- Select: **Rate mode** (`rate_mode`)
- Select: **Note length** (`note`)
- Number: **Copies** (`copies`)
- Knob: **Rate** (`rate`)
- Knob: **Delay** (`delay`)
- Knob: **Depth** (`depth`)
- Knob: **Feedback** (`feedback`)
- Knob: **Spread** (`spread`)
- Knob: **Mix** (`mix`)
- Knob: **Output** (`output`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use the Modulated Delay to make a sound wider, or to make it swirl. It plays a copy a few milliseconds late, and keeps moving how late. Pick a **Mode** first:

- **Chorus:** wider and warmer.
- **Ensemble:** several copies on each side, like a section of players.
- **Flanger:** notches that sweep through the sound, like a jet.
- **Through-zero:** a flanger whose copy passes the dry sound, and cancels it hard on each sweep.
- **Vibrato:** the copy alone, so only its pitch wobbles.
- **Doubler:** a copy that drifts at random, like a second take.

**Try this:** play a saw chord in Chorus. Then choose Flanger, turn Delay down to 2 ms, and turn Feedback up. The soft movement becomes a ringing sweep.

## Example patch

A saw through a flanger with feedback, sweeping once every two bars.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Flanged Saw"),
    modules: [
        PatchModule(id: 1, kind: "core.io.midi-note@1"),
        PatchModule(id: 2, kind: "core.osc.oscillator@1", label: Some("Saw"), params: {"shape": "Saw"}),
        PatchModule(id: 3, kind: "core.mod.envelope@1"),
        PatchModule(id: 4, kind: "core.level.amplifier@1", params: {"gain": 0.5}),
        PatchModule(id: 5, kind: "core.fx.modulated-delay@1", params: {"mode": "Flanger", "rate_mode": "Notes", "note": "2 bars", "delay": 0.002, "depth": 0.8, "feedback": 0.6}),
        PatchModule(id: 6, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (1, "pitch"), to: (2, "pitch")),
        PatchCable(from: (1, "gate"), to: (3, "gate")),
        PatchCable(from: (2, "out"), to: (4, "in")),
        PatchCable(from: (3, "out"), to: (4, "level")),
        PatchCable(from: (4, "out"), to: (5, "in")),
        PatchCable(from: (5, "out"), to: (6, "in")),
    ],
)
```

## Why it works this way

- **A moving delay bends the pitch.** While the copy gets later it is a little flat, and while it catches up it is a little sharp. That is the warmth of a chorus.
- **The notches come from the mix.** Where the copy is half a cycle late, it cancels the dry sound. So 50% Mix gives the deepest notches.
- **Short delays flange, and longer ones chorus.** With a very short delay the notches are few and wide, and you hear each one move. With a longer one there are too many to follow.
- **Through-zero makes the whole sound late,** by Delay. The copy can only pass the dry sound if the dry sound waits for it.

[Chorus and flanging](../learn/chorus-and-flanging.md) explains the ideas, and the [design](../design/modulated-delay.md) has every rule.

## See also

- [Phaser](core.fx.phaser.md), whose notches do not follow the harmonics
- [Delay](core.fx.delay.md), for echoes
