# Bow force and the release of a plucked string

The [earlier measurements](../design/bowed-string.md#against-recordings)
show a problem with playing a swell. The bow changes the level much
more than the balance of the partials. The recordings cover only loud
bowing. They cannot tell us the size of the change to make.

## Bow

[E. Schoonderwaldt (2009), abstract](https://dael.euracoustics.org/landing_pages/aaua/64871.html)
reports that force had the largest effect on spectral centroid in a
bowing machine. Speed and position helped determine the available force.
Kudelma already computes a force limit from both. The new response uses
the force relative to that of a usual stroke, before the correction for
short periods. The correction would cancel in the ratio.

A softer corner in the bridge wave means less high frequency power.
Use the existing 900 Hz low pass outside the string loop so no extra
delay enters the tuning. The amount is our choice. At half force the
output mixes in 41% of that low pass. At full force the direct sound
passes unchanged. The mix follows with an 8 ms time constant, so a moving
control changes the colour of the sounding note. This is a model of the
spectral change. It does not simulate the geometry of the corner.

Using the same reference for every technique made a high harmonic
too quiet. A violin at 330 Hz peaked at 0.027 against the lower bound
of 0.03 in `everything_sounds_and_ends`. The two harmonics now use
their own usual force. A finger pluck has no bow force response.

## Pluck

[D. Chadefaux and others (2012), abstract](https://pubmed.ncbi.nlm.nih.gov/22280707/)
describe how both displacement and velocity enter the release of a
harp string. One player could repeat a gesture closely. Keep the
pluck position, pull and pitch repeatable. Vary only the grain of the
short contact noise. Draw one seed per sounding normal release with a
body. Reset repeats the whole run.

Nylon guitar and harp keep their measured responses. For the other
four, try a short rise of the board and a second decay over the existing
body modes. A steel string keeps its early motion longer than the skin
under the kora bridge. The harder picks favour the higher band of the
rub. These are hypotheses for listening. The times and levels are
estimates. No other instrument's recording stood in for these four.

## Playing check

At 48 kHz, play the same key twice on each named module at velocities
0.35 and 1. Use a constant for Velocity and a MIDI note for Gate and
Pitch. Measure the root mean square of the first difference divided
by that of the sound. Multiplying the whole note by a gain leaves this
ratio unchanged. A higher ratio gives more weight to high frequencies.
It is not the spectral centroid used to compare with the recordings.

| Instrument | MIDI key | Light | Firm |
|---|---|---|---|
| Nylon Guitar | 55 | 0.0312 | 0.0338 |
| Steel Guitar | 52 | 0.0567 | 0.0662 |
| Harp | 62 | 0.0572 | 0.0628 |
| Lute | 60 | 0.0656 | 0.0744 |
| Koto | 62 | 0.1171 | 0.1239 |
| Kora | 60 | 0.0637 | 0.0696 |
| Violin | 69 | 0.0907 | 0.1320 |
| Viola | 60 | 0.0841 | 0.1137 |
| Cello | 48 | 0.0472 | 0.0592 |
| Double Bass | 40 | 0.0511 | 0.0617 |
| Viola da Gamba | 50 | 0.0461 | 0.0542 |
| Erhu | 69 | 0.1197 | 0.1580 |

The windows are 5 to 75 ms for plucks and 250 to 500 ms for the bow.
These are single notes in each register. The check measures the
direction of the change. It cannot say whether the change is enough.

For listening, compare soft and firm keys, then move Weight on a held
bow. Try the two one-tune string tours for register changes and
Pizzicato and Bow to compare the solo violin against a section.

## Tuning and headroom

The release build of `kudelma-lab report` played the 12 solo instruments
and the four kinds of String Section. At 48 kHz it measured each test note
at two strengths. The other rates are the report's checks at 44.1 and
96 kHz. These are the largest absolute pitch errors, in cents.

| Players | Test notes | 48 kHz | Other rates |
|---|---:|---:|---:|
| Plucked | 37 | 0.66 | 0.65 |
| Solo bowed | 42 | 2.37 | 3.76 |
| Sections | 28 | 4.11 | 4.75 |

The table rounds up to the next hundredth. The top violin note still
differs by 5.0 dB in the octave at 2 kHz at 96 kHz, as in the
[bowed string measurements](../design/bowed-string.md#acceptance-criteria).
The random controls ran for 20 seconds on each of the 16 models.
All samples were finite and none reached the limit of 1.
