# Glide

<!-- Generated from the module's descriptor by `kudelma modules --markdown`. Edit the descriptor, not this part. -->

Slides a pitch to its new note, each slide in the same time or at the same speed.

| | |
|---|---|
| ID | `core.pitch.glide` |
| Version | 1 |
| Family | Notes and pitch |
| Category | Pitch |

## Inputs

| Port | Signal | Unconnected | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | 0 | The pitch to slide. A move of more than 10 cents at once is a new note; a smaller one, as of a vibrato, passes straight through. |

## Outputs

| Port | Signal | Polarity | Description |
|---|---|---|---|
| **Pitch** (`pitch`) | pitch | bipolar | The pitch on its way to each new note. |

## Parameters

| Parameter | Range | Default | Description |
|---|---|---|---|
| **Each slide** (`each_slide`) | Same time or Same speed | Same time | What every slide has in common. Same time: a chord arrives together. Same speed: a longer way takes longer. |
| **Time** (`time`) | 0.01 to 120 s, logarithmic | 0.3 s | How long each slide takes, however far it goes. |
| **One octave** (`one_octave`) | 0.01 to 120 s, logarithmic | 1 s | How long a slide of one octave takes. A shorter way takes less. |

## Panel

13 by 8 grid units.

- Slides face
- Two-way box: **Each slide** (`each_slide`)
- Number: **Time** (`time`)
- Number: **One octave** (`one_octave`)

<!-- Hand-written notes go below this line. `kudelma modules --markdown` keeps them. -->

## When to use it

Use Glide between the module that plays the notes and the oscillator. Each new note then slides in from the last one: a short slide joins the notes of a melody, and a long one turns a change of chord into a slow movement.

**Each slide** says what all slides have in common:

- **Same time:** every slide takes Time, however far it goes. The voices of a chord all arrive together.
- **Same speed:** an octave takes One octave, and a shorter way takes less. The voices of a chord arrive one after another.

Each choice keeps its own number, so you can go back and forth.

The picture has a row for each note that is sounding. The line in the middle is that voice's new note, and the dot is where the voice is now: left is below the note, right is above it. Under the rows stands how long the last voice still needs. With no cable in, the picture shows what the choice does to three notes that go to one.

**What slides.** A move of more than 10 cents at once is a new note. A smaller one, as of a vibrato or a bend by hand, passes straight through, also during a slide. So a scale with steps of 10 cents or less does not slide from step to step. A controller with a wide bend range can send a bend in larger jumps, which then slide too. To keep such a bend at once, add it after Glide.

**What does not slide.** The first note after you add Glide or plug a cable in starts at its own pitch.

For a different time up and down, or to smooth a signal that is not a pitch, use Slew.

## Example patch

Four chords of four notes, one chord a bar, into a triangle wave. Every voice that gets a new note slides to it for one second, and they arrive together. Set Each slide to Same speed to hear a longer way take longer.

```ron example
Patch(
    version: 1,
    upgrades: 21,
    metadata: Metadata(name: "Sliding chords"),
    modules: [
        PatchModule(id: 1, kind: "core.clock.transport@1"),
        PatchModule(id: 2, kind: "core.seq.chords@1", params: {"steps": 4, "division": 1, "voice_leading": "Off", "hold_shared": "On"}, data: {
            "chords": Pattern(lanes: [Chords(chords: {
                0: Chord(root: Name("C"), shape: "maj7"),
                1: Chord(root: Name("A"), shape: "min7"),
                2: Chord(root: Name("F"), shape: "maj7"),
                3: Chord(root: Name("G"), shape: "7"),
            })]),
        }),
        PatchModule(id: 3, kind: "core.pitch.glide@1", params: {"time": 1.0}),
        PatchModule(id: 4, kind: "core.osc.oscillator@1", label: Some("Triangle"), params: {"shape": "Triangle"}),
        PatchModule(id: 5, kind: "core.level.amplifier@1", params: {"gain": 0.2}),
        PatchModule(id: 6, kind: "core.voice.merge@1"),
        PatchModule(id: 7, kind: "core.io.audio-out@1"),
    ],
    cables: [
        PatchCable(from: (2, "pitch"), to: (3, "pitch")),
        PatchCable(from: (3, "pitch"), to: (4, "pitch")),
        PatchCable(from: (4, "out"), to: (5, "in")),
        PatchCable(from: (5, "out"), to: (6, "in")),
        PatchCable(from: (6, "out"), to: (7, "in")),
    ],
)
```

## See also

- [Glide spec](../design/glide.md)
- [Slew](core.level.slew.md)
- [Pitch at 0.1 per octave](../learn/pitch.md)
