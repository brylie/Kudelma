# The endless glissando

How a tone can seem to rise for ever without getting higher, and how eight sines and a fixed bell make it. For players of the Endless glissando.

- **Kind:** explainer.
- **Used by:** [source abstractions, endless glissando](../design/source-abstractions.md#endless-glissando-mt-src-11).
- **Related:** [Pitch at 0.1 per octave](pitch.md), [Unison](unison.md) (stack mode and spread).

## The trick

Play eight sines an octave apart: 50, 100, 200, ... 6400 Hz. Slide all eight up together. After one octave each sine is where the one above it started, so the set is the same as at the start, except that the top one has gone out of range and nothing is at the bottom.

So give every sine a level from one fixed bell over log frequency: quiet at the bottom, loud in the middle, quiet at the top. A sine fades in as it enters at the bottom, is loudest in the middle, and fades out at the top. When it reaches the top it is silent, so it can jump back to the bottom unheard. The ear follows the motion of the loud middle sines, which always rise, and never hears a jump.

R. N. Shepard showed this with stepped tones in 1964; J.-C. Risset made the gliding version in 1969.

## In a patch

The Endless glissando is a sub-patch in stack mode with eight copies. Each copy reads one shared slow phase, moved by an eighth of a cycle per copy. That phase sets the copy's pitch, across eight octaves, and its level, through a raised cosine that is 0 at both ends of the phase and 1 in the middle. The jump from top to bottom happens where the phase wraps, which is exactly where the level is 0.

Reverse the phase and the tone falls for ever instead.

## Further reading

- R. N. Shepard, "Circularity in Judgments of Relative Pitch", *J. Acoust. Soc. Am.* 36(12), 1964.
- J.-C. Risset, "Pitch control and pitch paradoxes demonstrated with computer-synthesized sounds", *J. Acoust. Soc. Am.* 46, 1969.
