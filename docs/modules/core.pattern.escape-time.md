# Escape-Time Fractal

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Moves a point over the Mandelbrot set or a Julia set and steps its orbit. Gives how many steps the orbit takes to escape, a trigger when it does, and where the orbit is.

| | |
|---|---|
| ID | `core.pattern.escape-time` |
| Version | 1 |
| Family | Modulation |
| Category | Pattern |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **X** (`x`) | modulation | 0 | Moves the point left and right of Centre. -1 to 1 spans the view at Zoom. |
| **Y** (`y`) | modulation | 0 | Moves the point down and up from Centre. -1 to 1 spans the view at Zoom. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Count** (`count`) | modulation | unipolar | How many steps the last orbit stayed before it escaped, as a share of Limit: 0 far outside the set, near 1 close to its edge, and exactly 1 only inside it. Held until the next orbit ends. |
| **Escape** (`escape`) | gate | unipolar | Fires when an orbit escapes. A point inside the set never fires it. |
| **Orbit X** (`orbit_x`) | modulation | bipolar | Where the orbit is, left and right: 1 is 2 units right of 0, the escape circle's edge. |
| **Orbit Y** (`orbit_y`) | modulation | bipolar | Where the orbit is, down and up: 1 is 2 units above 0, the escape circle's edge. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Set** (`set`) | Mandelbrot, Rabbit, Dendrite, San Marco, Siegel disk, or Own c | Mandelbrot | Mandelbrot: the orbit starts at 0 and adds the point each step. The other choices are Julia sets: the orbit starts at the point and adds a fixed number each step. Rabbit, Dendrite, San Marco, and Siegel disk are named sets. Own c: set c with Julia X and Y in the inspector. |
| **Centre X** (`centre_x`) | -2 to 2 | -0.5 | The middle of the view, left and right. |
| **Centre Y** (`centre_y`) | -2 to 2 | 0 | The middle of the view, down and up. |
| **Zoom** (`zoom`) | 0.5 to 10000, logarithmic | 1 | How close the view is. At 1 the inputs span 4 units, the whole Mandelbrot set; at 100 they span 0.04. |
| **Julia X** (`julia_x`) | -2 to 2 | -0.8 | The number a Julia orbit adds each step, left and right. Each choice is a different set. |
| **Julia Y** (`julia_y`) | -2 to 2 | 0.156 | The number a Julia orbit adds each step, down and up. |
| **Limit** (`limit`) | 8 to 256, whole numbers | 64 | The most steps an orbit takes. An orbit that has not escaped by then counts as inside the set, and a new one starts. |
| **Rate** (`rate`) | 1 to 2000 Hz, logarithmic | 200 Hz | How many steps the orbit takes per second. At the default an orbit of 64 steps takes about a third of a second. |

## Panel

16 by 9 grid units.

- XY scope: **Orbit X** (`orbit_x`) across, **Orbit Y** (`orbit_y`) up
- Select: **Set** (`set`)
- Readout: **Count** (`count`): The Count output: how many steps the last orbit stayed before it escaped, as a share of Limit, or exactly 1 when it stayed inside.
- Light: **Escape** (`escape`): Flashes each time an orbit escapes.
- Knob: **Zoom** (`zoom`)
- Knob: **Rate** (`rate`)
- Number: **Limit** (`limit`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use Escape-Time Fractal to turn the edge of a fractal into melodies and rhythms. It takes a point on the plane and applies one small formula to it, again and again. Far from the set, the result flies away in a step or two. Near the edge it wanders for a long time first. Inside, it never leaves.

- **Count** says how long the last orbit took: small far away, large near the edge, and 1 inside.
- **Escape** fires each time an orbit gets away.
- **Orbit X** and **Orbit Y** follow the orbit as it hops.

**Try this:** patch slow LFOs into X and Y, and send Count to a pitch. As the point moves along the edge, the melody jumps. Then use Escape as the gate, for an uneven rhythm.

## Example patch

A slow loop around the edge of the set. Count picks the notes, and Escape plays them.

```ron example
Patch(
    version: 1,
    metadata: Metadata(name: "Edge Melody"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.mod.lfo@1", params: {"rate": 0.05, "amount": 0.6}),
        PatchModule(id: 3, kind: "core.pattern.escape-time@1", params: {"centre_x": -0.75, "centre_y": 0.1, "zoom": 4.0, "rate": 40.0}),
        PatchModule(id: 4, kind: "core.level.depth-offset@1", params: {"depth": 0.3}),
        PatchModule(id: 5, kind: "core.pitch.quantise@1"),
        PatchModule(id: 6, kind: "core.osc.oscillator@1", label: Some("Sine")),
        PatchModule(id: 7, kind: "core.mod.envelope@1", params: {"mode": "AD", "attack": 0.002, "decay": 0.15}),
        PatchModule(id: 8, kind: "core.level.amplifier@1", params: {"gain": 0.3}),
        PatchModule(id: 9, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "out"), to: (3, "x")),
        PatchCable(from: (2, "out90"), to: (3, "y")),
        PatchCable(from: (3, "count"), to: (4, "in")),
        PatchCable(from: (4, "out"), to: (5, "in")),
        PatchCable(from: (5, "out"), to: (6, "pitch")),
        PatchCable(from: (3, "escape"), to: (7, "gate")),
        PatchCable(from: (6, "out"), to: (8, "in")),
        PatchCable(from: (7, "out"), to: (8, "level")),
        PatchCable(from: (8, "out"), to: (9, "in")),
    ],
)
```

## Why it works this way

- **The edge is where the music is.** Two points side by side can take very different times to escape there. So a smooth movement in gives sudden jumps out.
- **Zoom makes a movement smaller.** Closer in, the same LFO moves the point less, and you hear finer detail.
- **Rate sets how fast you hear a point.** A slow rate walks through each orbit, step by step. A fast one reads each point quickly.
- **A Julia set turns the idea round.** The number that is added stays the same, and each orbit starts at your point. Own c lets you choose that number.

The [design](../design/living-systems.md#escape-time-fractal-mt-mod-12) has every rule.

## See also

- [Wandering Particle](core.phys.wandering-particle.md), to move the point
- [Pitch Quantiser](core.pitch.quantise.md), to put Count in a scale
