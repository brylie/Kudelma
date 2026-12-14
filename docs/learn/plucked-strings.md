# Plucked strings

How a short loop of delay turns a click of noise into a plucked string, and why higher notes die sooner. The [String model](../design/sound-source-built-ins.md#string-model-mt-src-10) is built this way.

## A string is a loop

Pluck a string and a bump runs along it, reflects at each end, and comes back. The time for one trip there and back is one period of the note. So a string behaves like a delay line one period long whose output feeds its input: whatever goes in comes round again and again, once a period, and so it sounds at that pitch.

Fill such a loop with a short burst of random noise and you hear a pitched tone at once. The noise is the same each time round, so it repeats at the period, and a repeating wave is a note. The burst only sets how the note starts.

## The loss in the loop

A real string loses energy each trip, and it loses its high harmonics fastest: a pluck starts bright and turns mellow. In the loop this is a gain below 1 (the string's **ring**) and a gentle low-pass (its **damping**). Each trip the sound gets a little quieter and a little darker. Karplus and Strong's first loop used the simplest low-pass, the average of two neighbouring samples, and it already sounded like a string.

A low-pass also delays the sound a little, which would make the loop longer and the note flat. The Comb Filter subtracts that delay from its line, so the loop stays in tune however dark it is.

## Why higher notes die sooner

The loss happens once per trip. A note an octave higher makes twice as many trips each second, so at the same loss per trip it dies twice as fast. This is what real strings do too: the high strings of a piano or a harp ring shorter than the low ones. That is why the String model's Ring is a loss per trip and not a time.

## Where you pluck

Pluck a string exactly in the middle and it cannot vibrate in any shape that has a still point there. Those shapes are the even harmonics, so the tone goes hollow. Pluck at a third of the length and every third harmonic is missing. Near the end, almost every harmonic is there, and the tone is bright. Jaffe and Smith copy this with a comb on the noise burst that cuts the harmonics the pick point lacks.

## How hard you pluck

A harder pluck is louder and also brighter. The String model makes the burst through a low-pass gate: a longer burst is brighter and noisier, a shorter one softer and darker.

## Further reading

- K. Karplus and A. Strong, "Digital Synthesis of Plucked-String Timbres", *Computer Music Journal* 7(2), 1983.
- D. A. Jaffe and J. O. Smith, "Extensions of the Karplus-Strong Plucked-String Algorithm", *Computer Music Journal* 7(2), 1983.
- J. O. Smith, *Physical Audio Signal Processing*, on the Karplus-Strong algorithm.
