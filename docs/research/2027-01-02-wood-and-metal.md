# Two bells and two wooden voices

2027-01-02. Evidence for [wood and metal percussion](../design/drum.md#wood-and-metal-percussion).

## Which strokes

I checked the strongest tones in all 50 files in Agogo Bells, Cowbells,
Claves and Woodblock from the [Versilian Community Sample Library](https://versilian-studios.com/vcsl/)
1.2.2-RC (CC0). See the [survey](2027-01-01-vcsl-survey.md) for the archive.
The four models use 22 isolated hits from consistent sets. The recordings
stay outside the project.

| Set | Hits | What to listen for |
|---|---:|---|
| Agogo_Low and Agogo_High, Mid | 2 + 3 | The lower bell settles on 1047 Hz. The higher one has a very bright attack above its 1486 Hz tone. Other bells near 698 and 1228 Hz would change the interval. |
| Cowbell2_Normal and Cowbell2_Muted, Mid | 2 + 2 | The open stroke settles near 459 Hz. A stopped hit brings out 1285 and 1432 Hz. Double strikes have two contacts. |
| Claves1_Hit and Claves2_Hit, Mid | 3 + 3 | In the first pair, 1845 Hz rivals 2000 Hz. The second has one strong tone near 2352 Hz. |
| Files starting with `wood_click_` | 7 | Five takes settle near 1390 Hz. The two forte takes settle closer to 1330 Hz. Other blocks have distinct tunings. |

## From a strike to a sound

A short raised cosine pulse excites eight main modes. The two bell responses described below also use pairs of modes. Each follows the
[damped oscillator](https://openstax.org/books/university-physics-volume-1/pages/15-5-damped-oscillations)
in OpenStax, University Physics I, §15.5 (2016). To lose 60 dB of
amplitude in T seconds, multiply by exp(−ln(1000)/(T × sample rate))
each sample. See also the [mallet model](2026-12-15-struck-bars-and-bells.md).
A harder hit shortens contact. More of the high tones get through.
The mode frequencies below are starting points in Hz. Some closely
spaced modes approximate the changing shape of the attack. I chose their
signs and lifetimes by comparing spectra and levels.

| Body | Modes at the starting Tune |
|---|---|
| Low | 1047, 2300, 2975, 3939, 4870, 5440, 6811, 10803 |
| High | 1486, 1512, 710, 4792, 5966, 6844, 7778, 11066 |
| Cowbell | 460, 481, 1285, 1435, 2324, 2872, 4880, 5860 |
| Claves I | 2000, 1845, 2100, 2165, 2230, 3455, 4500, 5630 |
| Claves II | 2352, 2240, 2508, 2012, 3710, 5660, 5850, 7330 |
| Woodblock | 1390, 1431, 1258, 1532, 2169, 3132, 3632, 1109 |

## Comparing the bodies

I took channel one at 48 kHz, starting where the magnitude first
passed 2% of peak. I looked for peaks in Hann windows from 5 to 70 ms
and 65 to 145 ms. For brightness I used the mean frequency weighted
by squared FFT magnitude in each window below. For level I compared
each window's RMS with the first 20 ms of that hit.

Play each body at its default tuning, Hardness and Position halfway,
before the module envelope and variation. Set Mute fully up for
Muted. Divide the velocity number by the highest number in that set.
For the block use 0.27, 0.48, 0.8 and 1 for pp, mp, f and ff. These
strengths are estimates. The recordings include the room.

| Median absolute difference over 22 hits | First fit | First listen | Second listen | Third listen | Current |
|---|---:|---:|---:|---:|---:|
| Brightness, 0 to 40 ms | 104 Hz | 67 Hz | 82 Hz | 99 Hz | 119 Hz |
| Brightness, 50 to 150 ms | 197 Hz | 67 Hz | 105 Hz | 106 Hz | 144 Hz |
| Level, 40 to 60 ms | 3.5 dB | 2 dB | 2 dB | 2 dB | 2 dB |
| Level, 100 to 140 ms | 4 dB | 2 dB | 1.5 dB | 2 dB | 2 dB |

The first mute killed the whole bell too quickly. Reducing the force
on the two low modes and keeping the high tap brought the late level
of a loud stopped stroke from −96 to −25 dB. The take reaches −24 dB.
At 40 to 60 ms the model is still about 4 dB too loud.

## After the first listening round

Brylie heard too little ring on High, thin sticks, little contact
noise and a glassy block. The brightness averages alone missed these
differences. The changes below accept some increase in brightness
error for more weight and a closer late level. There is no added room.

- The low agogô stayed sample identical. The main mode of High
  took 0.79 s to lose 60 dB instead of 0.64 s. In successive 10 ms
  windows relative to the strongest, the median level at 220 ms rose
  from −28 to −24 dB. The takes reach −27 dB. The middle strike's
  early brightness reaches 5198 Hz against 6373 Hz. The strongest
  recorded strike is darker at 4537 Hz, while the model gets brighter.
- The cowbell has a little more weight near 460 Hz. At full strength
  the open hit reaches −19 dB at 100 to 140 ms against −23 dB recorded.
- The wooden strikes follow the idea of modelling a noisy remainder
  alongside the tones in Serra and Smith, [Spectral Modeling Synthesis](https://mtg.upf.edu/node/251),
  Computer Music Journal 14(4), 1990. A burst of seeded noise drives a
  broad resonance at the stick. Its low frequencies drive a second
  band at the body. The bands move with Tune and fade within the hit.
  Pair I has more contact and a stronger tone near 1845 Hz. Pair II
  keeps its clear pitch. Check whether enough of the tap carries
  through. The loud second pair still starts brighter than its take.
- The block trades a high partial for a short knock at 1109 Hz.
  The two close ringing tones fade sooner. Below 1200 Hz the median
  share of total power in the first 14 ms rose from −29 to −12 dB.
  The takes reach −16 dB. For the two forte takes the model is still
  4 to 5 dB too loud at 40 to 60 ms.

## After the second listening round

Brylie preferred the new block. The sticks still sounded metallic and
the muted cowbell lacked both the clack and the weight behind it.
High needed a stronger attack and a longer taper. I left Low, the
open cowbell and the block alone and measured shorter windows.

Here each figure is the share of the window's power in the named band,
in dB, for the strongest hit. Each row uses a Hann window.

| Hit | Time (ms) | Band (Hz) | Take | Second listen | Third listen |
|---|---|---|---:|---:|---:|
| Cowbell muted | 0 to 4 | 7000 to 16000 | −5.4 | −59.7 | −2.5 |
| Cowbell muted | 44 to 110 | Below 640 | −11.3 | −17.6 | −11.3 |
| Claves I | 44 to 110 | 2700 to 4000 | −9.2 | −28.3 | −12.8 |
| Claves II | 44 to 110 | 2700 to 4000 | −13.0 | −40.6 | −16.3 |
| High | 44 to 110 | 4000 to 5400 | −6.5 | −19.3 | −7.9 |

The sticks and these two bell sounds now have a fast tap over a
quieter, longer burst. The high bell's main mode lasts 0.85 s and the
4792 Hz tone rings longer. The stopped cowbell admits more of the
low pair. The clack can now overshoot. In the first 4 ms of Claves II
the band above 7 kHz up to 16 kHz reaches −9.7 dB against −18.7 dB
recorded. At this point the high bell was weak between 2700 and 4000 Hz.

## A tone that grows as the bell fades

Brylie picked out a high ring coming through late in the two softer
agogô hits. I tracked tones through 24 ms Hann windows. In the soft
take, 3280 Hz rose by about 3 dB in the first 30 ms. At 210 ms it was
8 dB above the low tone. In the medium hit a nearby tone at 3282 Hz
rose by 2 dB and later stood out against the low tone. Neither
behaviour was clear at full strength.

Two modes at one frequency start nearly in opposition. The one
moving against the other dies out first. Their sum grows before it
fades. The two frequencies on High are 3280 and 6860 Hz. They receive
less energy with increasing velocity and none at full strength.
The model's 3280 Hz tone rises about 3 dB between windows starting at
0 and 20 ms. At 210 ms it leads the low tone by 6 dB for the soft hit
and 1 dB for medium.

Open Cowbell has a shorter swell at 2334 and 4145 Hz. The recorded
4145 Hz tone gains about 2 dB over the first 10 ms of the medium hit.
The model adds roughly 3 dB in the first 20 ms. The two pairs get
less force as Mute rises. A fully stopped hit retains the previous
response.

The sticks sounded metallic in the third comparison. The current
fit lowers the contact band and shortens the upper tones for all of
Pair II and the stronger hits on I. It preserves the soft hit on I.
This costs brightness. At full strength the first pair starts at
2287 Hz against 3049 Hz measured. Listen for whether the trade works.

## Levels across pitches and sample rates

At very low lab pitches the noise peaks could overload the output.
The stick stays within its two octaves as the modes move further.
Its force bends smoothly above 0.26 towards 0.37. The ringing modes
stay linear. Interpolating a common noise stream keeps the brief
attack similar across host rates.

These comparisons use the same takes as the fit. On the fourth comparison,
Brylie called the results "sufficient for the current round".

## Checks in the lab

The solo scenes cover each selector and touch. The group scene is
`bells-and-wood.scene`. At three tunings per body the default voices
stayed within 0.2 cents at 44.1, 48 and 96 kHz. Across these rates the measured
octave bands differed by at most 0.9 dB. All four passed 20 seconds of
random notes and control changes without reaching the lab limit.

In one local release run with compilation in progress, 64 lab players
used 7.60% of real time for Agogô, 4.16% for Cowbell and Claves and
4.17% for Woodblock. This measures the players alone. Against main,
only timings changed on the existing instruments.
