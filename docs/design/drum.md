# Drum Specification

A skin that is struck, calculated as it is played: timpani, tom, bass drum, snare drum, frame drum, and hand drum.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2026-12-16.
- **Catalogue entry:** MT-ACOUS-07. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [Drums](../research/2026-12-15-drums.md).
- **Advice taken:** the module designer's, 2026-12-15.
- **Background:** [How struck things ring](../learn/how-struck-things-ring.md).
- **Related:** [physical instruments](physical-instruments.md), [module faces](module-faces.md), [modulation](modulation.md).
- **Code:** `crates/loom-modules/src/acoustic/drum.rs`; the algorithm in `crates/loom-dsp/src/skins.rs`.

## Goal

A trigger plays a tom, and a hard one makes it fall in pitch. A random source moves the stick over the skin, so no two strokes are alike. Nothing is recorded.

## Name and ID

Drum, `loom.acoustic.drum`, in the category Acoustic.

## Behaviour

### Ports

| Port | Kind | What it does | Unpatched |
|---|---|---|---|
| Pitch | Input | The tuning of the skin, followed while it rings, as a timpani's pedal does | The instrument's usual note |
| Gate | Input | A rising edge strikes | Silent |
| Velocity | Input | How hard: louder, brighter, and a deeper fall of pitch | 1 |
| Out | Output | The sound, one channel for each voice | |

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Timpani, Tom, Bass drum, Snare drum, Frame drum, Hand drum | Tom | Which skin plays |
| Hardness | 0 to 100% | 50% | From felt to wood, or from the palm to the fingers. 50% is the usual one. |
| Position | 0 to 100% | 50% | Where it is struck: 0% at the rim, 100% in the middle. 50% is the instrument's usual place. |
| Pitch drop | 0 to 3 | 1 | How far a hard stroke falls, as a multiple of the real drum's fall |
| Ring | 0.2 to 3 | 1 | How long the main tone rings, as a multiple of its usual time. On bass drum, turn up to 3 for the long concert tail. |
| Damp | 0 to 100% | 0% | A hand on the skin. On bass drum, halfway gives a short, muffled stroke. Fully up stops the ring. |
| Snares | 0 to 100% | 60% | How loud the wires are. Shown for the snare drum. |
| Snare tension | 0 to 100% | 40% | Tighter wires need a harder stroke, and stop sooner. Shown for the snare drum. |
| Seed | 1 to 65535 | 1 | Picks the upper ring of the bass drum or the sound of the snare wires. Shown for these two drums. Each voice has its own repeatable pattern. |

### Rules

1. **Controls are relative to the instrument,** so a new Instrument moves no knob.
2. **Instrument, Hardness, and Position act at the next stroke.** The others act at once, with no click.
3. **The note is the pitch the drum settles on.** A hard stroke starts above it.
4. **A stroke takes half of what rings first,** so a roll builds up a little and stays bounded.
5. **There is no list of techniques.** A slap is a hard hand near the rim, and a bass stroke is a soft one in the middle.
6. **The gate's end does nothing.** Damp stops a drum.
7. **Pitch is a switched input.** With no cable, each drum plays its own usual note, and what rings keeps its note until the next stroke. *Why:* one number cannot be the usual note of a bass drum and of a hand drum, and a drum with no tuning cable has to sound like itself. A cable tunes it in the usual way, so a timpani plays a melody.
8. **The hand drum is a mix of two measured drums,** so it carries no tradition's name.
9. **Ring and Damp do different jobs.** Ring sets the free decay. Damp takes energy from what is already ringing. On bass drum, a hand in place at the next stroke also weakens the lowest mode and brings out a thump near twice the note. Moving the hand after the blow never changes the pitch or brings back lost energy.
10. **The same seed repeats the same performance.** It picks the fine detail of the snare wires and the upper ring of the bass drum. Changing it leaves the skin ringing.

### Face

The skin from above, at a slant. A dot is Position, and drags from the rim to the middle. Rings spread from it as far as the skin swings, up to the rim, and shrink back as the sound dies. On the snare drum, two lines below are the wires, and they grow thick when they rattle. The words at the top right are how long the skin rings, with Ring and Damp counted in ([the body form](module-faces.md#the-body-form)).

## Recipe

The low modes of the round skin each have a pitch, a level and a time to fall by 60 dB. A hard blow stretches the skin and raises these pitches together. See H. Fletcher and I. G. Bassett, "Some experiments with the bass drum", *JASA* 64(6), 1978, figure 1 and tables II and III, and S. Dahl, "Spectral changes in the tom-tom related to striking force", *TMH-QPSR* 38(1), 1997.

On tom, bass drum and snare drum, a few short tones stand for clusters of higher modes. They follow the tuning cable but stay still during the fall. Sweeping each through the fall would give one clear sliding note where the recording has many close tones. The tom has a short strong mode at 1.75 times the note.

On the bass drum, four bands of seeded noise stand for the close modes that keep ringing after the blow. Each fades at its own rate. The mallet excites them and a hand stops them with the skin. The room is separate. The idea of adding filtered noise to tones comes from X. Serra and J. O. Smith, [Spectral Modeling Synthesis](https://mtg.upf.edu/node/251), 1990. The band levels and decay times are our own fit to VCSL Bass Drum 2. The muffled stroke is our own fit to VCSL Bass Drum 1.

At 40 Hz, the lowest mode of the bass drum takes four seconds to fall by 60 dB. Ring at 3 gives twelve seconds. At half Damp, the thump near 84 Hz grows as two short modes start in opposite directions and one dies away first. Only the next strike takes this shape. The hand also takes energy from every mode and band already ringing.

The snare wires leave the skin only above a threshold. Their return takes time, so the stick speaks before the rattle. The wires can keep moving after the skin falls below the threshold. Tighter wires land sooner and need more movement to lift them.

The standard texts on the skin (P. M. Morse, 1948) and on modal synthesis (J. M. Adrien, 1991) were not opened. A test checks the skin's numbers. The [evidence](../research/2026-12-15-drums.md#sources) names the source of each drum's numbers.

### Strikes against recordings

The fitted levels, times and mallet settings are our own fit to the left channel of these [VCSL](https://versilian-studios.com/vcsl/) 1.2.2-RC recordings (CC0), measured in 2026. A second take checks the fit where there is one. The labels for strength belong to the recordings. They give an order, not an exact velocity.

| Drum | Takes used for the fit | What sets the numbers |
|---|---|---|
| Tom | Tom 1, high, stick, v2 to v4, rr1 | The short thump over the note and the change in the blow from soft to hard |
| Bass drum, open | Bass Drum 2, ff, mf1, mp1 | The strength of the low modes, the spread of peaks in each octave and how the octaves die away |
| Bass drum, hand on the skin | Bass Drum 1, v3, v5, v7, rr1 | The strong thump and the fall in level after it |
| Snare drum | Snare Drum, Modern 1, HitSN v3, v6 and v9 and HitNS v2 and v6, rr1 | The skin with the wires off, then the delay, colour and decay of the rattle with the wires on |

The four bands on the open bass drum centre on 350, 700, 1400 and 2800 Hz at the usual tuning. They take 1.65, 0.80, 0.51 and 0.25 seconds to fall by 60 dB at Ring 1. Their centres follow the pitch cable. Their times scale with the square root of Ring, so the extra time at the top of the control goes mainly to the low note.

The dry model leaves out the room. A room can keep high frequencies in a recording after the instrument itself has stopped making them. The [tour](../dev/acoustic-review.md#play-a-build) compares a dry voice with the recording as it stands.

The review tour compares Bass Drum 1 with Damp at 50% and Bass Drum 2 with Ring at 3. Other controls keep their defaults. The usual bass drum has no hand on the skin and a shorter free ring than the concert drum.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits), with the pitch read once it has settled. The [lab](instrument-lab.md) measures the octave levels at 44.1 and 96 kHz against 48 kHz. The largest differences are 1.1 dB for the snare, 1.0 dB for the bass drum and 0.6 dB for the tom.
- [x] A hard stroke falls in pitch, and a soft one hardly does.
- [x] A very soft stroke on the snare drum does not rattle the wires.
- [x] A hand halfway on the bass drum brings out the thump. Ring at 3 keeps more of the low note after two seconds than Ring at 1.
- [x] An LFO on any control that acts at once makes no click.
- [x] Output is the same for every block size and every run.

## Out of scope

Rim shots and the sound of the shell alone, brushes, rubbed drums, the tabla's loaded skin, cymbals, and gongs. Sacred drums are not made.
