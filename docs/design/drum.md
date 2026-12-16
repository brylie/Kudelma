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
| Ring | 0.2 to 3 | 1 | How long it rings, as a multiple of the real one's time |
| Damp | 0 to 100% | 0% | A hand on the skin |
| Snares | 0 to 100% | 60% | How loud the wires are. Shown for the snare drum. |
| Snare tension | 0 to 100% | 40% | Tighter wires need a harder stroke, and stop sooner. Shown for the snare drum. |
| Seed | 1 to 65535 | 1 | Picks the noise of the wires, so each voice and each run can be told apart. Shown for the snare drum. |

### Rules

1. **Controls are relative to the instrument,** so a new Instrument moves no knob.
2. **Instrument, Hardness, and Position act at the next stroke.** The others act at once, with no click.
3. **The note is the pitch the drum settles on.** A hard stroke starts above it.
4. **A stroke takes half of what rings first,** so a roll builds up a little and stays bounded.
5. **There is no list of techniques.** A slap is a hard hand near the rim, and a bass stroke is a soft one in the middle.
6. **The gate's end does nothing.** Damp stops a drum.
7. **Pitch is a switched input.** With no cable, each drum plays its own usual note, and what rings keeps its note until the next stroke. *Why:* one number cannot be the usual note of a bass drum and of a hand drum, and a drum with no tuning cable has to sound like itself. A cable tunes it in the usual way, so a timpani plays a melody.
8. **The hand drum is a mix of two measured drums,** so it carries no tradition's name.

### Face

The skin from above, at a slant. A dot is Position, and drags from the rim to the middle. Rings spread from it as far as the skin swings, up to the rim, and shrink back as the sound dies. On the snare drum, two lines below are the wires, and they grow thick when they rattle. The words at the top right are how long the skin rings, with Ring and Damp counted in ([the body form](module-faces.md#the-body-form)).

## Recipe

Modal synthesis of a round skin with measured modes, and one shared fall of pitch. These were read: H. Fletcher and I. G. Bassett, "Some experiments with the bass drum", *JASA* 64(6), 1978, for the fall; and S. Dahl, "Spectral changes in the tom-tom related to striking force", *TMH-QPSR* 38(1), 1997, for the tom.

The standard texts on the skin (P. M. Morse, 1948) and on modal synthesis (J. M. Adrien, 1991) were not opened. A test checks the skin's numbers. The [evidence](../research/2026-12-15-drums.md#sources) names the source of each drum's numbers.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits), with the pitch read once it has settled. One small miss is known: at 96 kHz one octave of the snare drum differs by 2.3 dB, where the lab proposes 1.5 dB. *Why:* its wires are noise, which differs from rate to rate.
- [x] A hard stroke falls in pitch, and a soft one hardly does.
- [x] A very soft stroke on the snare drum does not rattle the wires.
- [x] An LFO on any control that acts at once makes no click.
- [x] Output is the same for every block size and every run.

## Out of scope

Rim shots and the sound of the shell alone, brushes, rubbed drums, the tabla's loaded skin, cymbals, and gongs. Sacred drums are not made.
