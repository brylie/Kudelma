# Endless pitch

Why a tone can seem to rise forever without ever getting higher. The [Endless glissando](../design/sound-source-built-ins.md#endless-glissando-mt-src-11) is built this way.

## Pitch has two parts

We hear two things in a pitch. One is its height: low or high. The other is its place in the octave, its chroma: a C sounds like a C in any octave. Most tones tie the two together, so a rising tone gets both higher and moves round the octave.

## Octaves blur the height

Play a tone made of sines an octave apart, such as 55, 110, 220, 440, and 880 Hz. Each has the same chroma, so together they sound like one note. But which octave is it in? The ear weighs the sines by how loud each is, so the height depends on the levels, not on any one sine.

Shepard fixed those levels with a bell over the octaves: loud in the middle of the span, quiet at both ends. Each tone of the scale moves every sine up the same step, and the bell stays where it is. So each step sounds higher, but after twelve steps the tone is the same set of sines as at the start, and it sounds the same.

## Gliding instead of stepping

Risset made the steps continuous. Every sine glides up together. When a sine reaches the top of the span, the bell has already faded it out, and a new one fades in at the bottom, an octave below the lowest. The ear follows the glide of the loud sines in the middle and never hears one arrive or go, so the tone seems to rise forever.

## Why the window must be fixed

The bell must not move with the sines. If it moved, the loud part would climb with them, and the tone would really get higher. Held still, it keeps the height ambiguous. This is also why each sine's level depends only on where it is in the span, not on time.

## Keeping the loudness steady

Eight sines 1/8 of the span apart, under a raised-cosine bell, always add up to the same total level. So the tone does not swell or dip as the sines move under the bell.

## Further reading

- R. N. Shepard, "Circularity in Judgments of Relative Pitch", *Journal of the Acoustical Society of America* 36(12), 1964.
- J.-C. Risset, "Pitch Control and Pitch Paradoxes Demonstrated with Computer-Synthesized Sounds", *Journal of the Acoustical Society of America* 46(1A), 1969.
