# The Viola: Techniques

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-16.
- **Question:** can one calculated viola play long, joined, short, and coloured notes, and change between them while it plays?
- **Follows:** [The viola, one good long note](2026-12-16-viola.md).
- **Covers:** step B2 of the [instrument catalogue](../product/instrument-catalogue.md#the-order).

Do not update this snapshot later; write a new one.

## Method

The code is in `crates/loom-lab/src/sketch/fiddles.rs`. The numbers are from its tests and from `loom-lab report`, `sweep`, and `render`. Release build, Apple M1 Pro, other work running. `viola-techniques.scene` plays the same four notes in each technique.

**Nobody has listened yet.** Good numbers do not prove a good sound.

## The techniques

A technique is a choice in a list. A note picks it up when it starts and keeps it to its end. So a change during a note is never heard in that note.

| Name | What the bow or the hand does |
|---|---|
| Long | One stroke for as long as the note is held |
| Joined | The bow goes on for 80 ms after the note, so the next one takes it over |
| Hammered | A heavy, fast start that lets go at once, over 160 ms (*martelé*) |
| Bounced | The bow falls on the string, springs off after 90 ms, and lets it ring (*spiccato*) |
| Trembling | The bow goes there and back 6.5 times a second (*tremolo*) |
| Harmonic | A finger touches the middle of the string, and it sounds an octave up |
| Plucked | A finger rests on the string for 6 ms, pulls it, and lets go (*pizzicato*) |

Hammered and bounced strokes are always played to their end, however short the key is down.

**Colours** are controls of their own, so each works with every technique:

- **Place:** near the bridge or over the fingerboard.
- **Mute:** a weight on the bridge. It is one low-pass filter at 900 Hz after the body.
- **Roughness of the hair:** the friction varies at random while the hair slides. The noise comes in pulses, one for each slip.

**Vibrato** is not a control. It is a slow wave on the pitch, which a patch already makes.

## Results

| What | Result | Limit |
|---|---|---|
| Pitch of long, joined, bounced, harmonic, and plucked notes, 131 to 880 Hz, at 44.1, 48, and 96 kHz | within 5 cents, and the harmonic sounds up to 1,760 Hz | 5 cents |
| Pitch, the seven notes of the report | within 2.6 cents | 5 cents |
| Time to speak, long notes | 5 to 55 ms | 100 ms from middle C up |
| Softest to loudest note, long | 0.8 dB | 6 dB, as proposed |
| At 44.1 and 96 kHz, long | within 2.5 cents, and 1.0 dB in each octave | 5 cents, and 1.5 dB as proposed |
| Random controls for 20 s | peak 0.77 | 1 |
| One voice, 64 voices | 0.26% and 10.3% of real time | 0.3% and 16% |
| Memory of one | 17 KB | 64 KB |

- **Vibrato** of 30 cents at 5.5 Hz comes out as 22 to 35 cents each way.
- **The mute** takes 3.5 dB from a note at 220 Hz, and halves its brightness (the mean frequency).
- **Rough hair** at its highest puts noise about 26 dB below a note at 220 Hz, within 2 dB at the three sample rates. The pitch moves by less than 5 cents.
- **Place is a weak colour.** Without hair noise, the brightness of a note at 220 Hz goes from 1,180 to 1,288 Hz as the bow moves from 20% to 5% of the string. The level rises by 5 dB on the way.

## What was learned

1. **A finger must stop the string before it plucks.** Without that, fast plucks piled up to more than three times the first one's peak.
2. **A bow cannot come nearer the bridge than a few samples.** Above 1,300 Hz, at 44.1 kHz, the weight was worked out for a place the bow could not reach, and notes were up to 53 cents flat. The bow now stops 4 samples from the bridge, and the weight follows.
3. **A string that rings by itself is not late.** The shortening that corrects a bowed note made a plucked one up to 47 cents sharp. It now goes when the bow does.
4. **Tremolo needs a faster arm.** At Guettler's clean start, a low string has not settled before the bow turns. The arm now gains at least 30 m/s². Low strings then have a rougher start at each turn, and the pitch of the lowest notes cannot be measured.
5. **Too much roughness ends the note.** When the friction varied by half, the tone broke up, and sooner at a high sample rate. The control now stops at a quarter.

**Numbers of our own:** the length and shape of each stroke, the speed of the tremolo, the frequency of the mute, the pull and the touch of the finger, and the range of the roughness.

## Not done

- No comparison with a recording, so nobody can say yet how near each technique is to a real one.
- A hammered note is up to 10 cents flat while its weight changes. It is not held long enough to be steady.
- The bow's bounce is a curve. It is not worked out from the spring of the stick.
- Velocity changes only the level. How hard a note is played should also change its stroke, and that belongs in the family's specification.
- Each viola draws the same random numbers for its hair. A section needs a different start for each player (step B4).
- Playing with the wood, and behind the bridge.

## Sources

**Read by a research agent** for [the physical modelling snapshot](2026-12-15-physical-modelling.md): M. Demoucron, "The Violinist's Bestiary", *Proc. Second Vienna Talk*, 2010. It describes short strokes as small curves of speed and force. The curves here are our own.

**Named but not opened:** C. Chafe, "Pulsed noise in self-sustained oscillations of musical instruments", *ICASSP*, 1990. That a weight on the bridge passes less of what is fast is textbook mechanics.

**Patents.** A short search, from summaries of the patents and not from their claims:

- **Pulsed bow noise** is in US 5,157,216 (C. Chafe, issued in 1992), which is past its 20 years.
- **Bow weight and speed shaped by a note's envelope** are in US 5,428,185 (issued in 1995), also past its 20 years.
- **Strokes drawn as small curves** were published in 2010, so a later patent was looked for. None was found. The patent offices' own databases were not searched.
