# Additive synthesis

How a tone is built by adding sines, why a saw and a square are sums of sines with set levels, why partials that are not whole multiples need their own phase, and why partials near half the sample rate fade out. For players of the Additive oscillator.

- **Kind:** explainer.
- **Used by:** [sound sources, additive oscillator](../design/sound-sources.md#additive-oscillator-mt-src-03).
- **Related:** [Phase and cycles](phase-and-cycles.md), [Reading a spectrum](reading-a-spectrum.md), [Distortion and aliasing](distortion-and-aliasing.md).

## A tone is a sum of sines

Any sound that repeats can be written as sines at whole multiples of its frequency, its **partials** or harmonics, each at its own level. Building a tone this way is additive synthesis: set the levels, add the sines.

Some level patterns are familiar shapes:

| Levels | Shape |
|---|---|
| `1/k` for every partial `k` | a saw |
| `1/k` for odd `k` only | a square |
| only partial 1 | a sine |

So the Slope control, which sets how fast the levels fall, moves between bright (flat) and dark (steep), and Even, which turns the even partials down, moves towards the hollow sound of a square. At -6 dB per octave the level halves each time the partial number doubles, which is `1/k`.

## Many sines for the price of two

Partial `k` of a phase `θ` is `sin(k θ)`. Working out 64 sines each sample costs a lot. But `sin(kθ) = 2 cos θ · sin((k-1)θ) - sin((k-2)θ)`, so from one sine and one cosine each next partial is one multiply and one subtract. Small errors grow a little with each step, so the sum is kept in 64-bit numbers.

## When partials leave the whole multiples

A stiff string, like a piano's, has partials a little above the whole multiples, more so the higher they go: `k f sqrt(1 + B k²)`. Bells and bars go further still. The Stretch control moves partials this way.

A partial at 2.1 times the pitch cannot be read from the oscillator's phase. When the phase wraps from 1 to 0, `2.1 × phase` jumps from 2.1 to 0, and 2.1 is not a whole cycle, so the sine would jump. So a stretched partial runs its own phase at its own speed. A phase from a cable says nothing about speed apart from its steps, so with a phase cable the partials stay whole multiples.

## The top of the range

A partial above half the sample rate cannot be played. It folds back as a lower tone. The Additive oscillator never plays one: each partial fades out between 0.45 and 0.5 of the sample rate. The fade, rather than a cut, means a pitch sweep does not click when a partial crosses the line.

## Further reading

- J. O. Smith III, *Spectral Audio Signal Processing*, 2011, "Additive Synthesis".
- H. Fletcher, "Normal Vibration Frequencies of a Stiff Piano String", *J. Acoust. Soc. Am.* 36(1), 1964.
- NIST Digital Library of Mathematical Functions, sections 18.5 and 18.9, for the recurrence.
