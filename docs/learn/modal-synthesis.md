# Modal synthesis

Why a struck object rings at a set of frequencies, why those frequencies tell a bar from a drum, and how a bank of resonators plays them. For players of the Modal resonator.

- **Kind:** explainer.
- **Used by:** [sound sources, modal resonator](../design/sound-sources.md#modal-resonator-mt-src-06).
- **Related:** [Poles, zeros, and the biquad](poles-and-zeros.md), [Reading a module face](reading-a-module-face.md).

## A body rings in modes

Strike a bar, a plate, or a drum skin, and it vibrates in many ways at once. Each way, a **mode**, has its own frequency and dies away at its own rate. What you hear is their sum. A mode is a damped sine: it starts at some level and fades.

A resonator, a filter with one sharp peak, rings exactly like that when something knocks it. So a bank of resonators, one per mode, each tuned and damped to match, plays the body. That is modal synthesis.

## The ratios name the body

What makes a bar sound like a bar is where its modes sit, relative to the lowest.

| Body | Mode ratios | Why |
|---|---|---|
| String | 1, 2, 3, 4, ... | A string's waves fit a whole number of half-waves along it. |
| Tube closed at one end | 1, 3, 5, 7, ... | Only odd quarter-waves fit. |
| Bar free at both ends | 1, 2.76, 5.40, 8.93, ... | Bending waves travel at a speed that depends on frequency. |
| Round drum skin | 1, 1.59, 2.14, 2.30, ... | The zeros of the Bessel functions, which describe circular waves. |
| Square plate, edges held | 1, 2.5, 4, 5, 6.5, ... | Two directions of bending at once, `(m² + n²) / 2`. |

A string and a tube sound pitched because their modes are whole multiples. A bar and a skin do not, so they sound like a clang or a thud with a pitch inside it.

## Decay and brightness

Real bodies lose energy faster at high frequencies, so the high modes die first. The Damping control sets how much faster. Where the body is struck, and how hard and with what, sets which modes start loud. The Brightness control tilts that from dull to bright.

## A resonator that stays calm when tuned

The usual two-pole filter can click or swell when its frequency moves quickly. The Modal resonator uses a form where the state is a point turning on a circle, shrinking a little each sample. Turning faster or slower changes the pitch, and shrinking changes the decay, and neither changes how far from the centre the point is now. So a mode can be retuned while it rings, with no jump in level.

## Further reading

- J. O. Smith III, *Physical Audio Signal Processing*, 2010, "Modal Expansion".
- M. Mathews and J. O. Smith, "Methods for Synthesizing Very High Q Parametrically Well Behaved Two Pole Filters", SMAC 2003.
- B. E. Anderson, "A laboratory experiment to test the limits of Bernoulli-Euler theory for flexural waves in bars", *Proc. Mtgs. Acoust.* 29, 2016, for the bar's ratios.
