# Drum Specification

A skin that is struck, calculated as it is played: timpani, tom, bass drum, snare drum, frame drum, and hand drum.

- **Kind:** living specification.
- **Status:** Agreed by Brylie, 2026-12-16. No module is built yet.
- **Catalogue entry:** MT-ACOUS-07. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [Drums](../research/2026-12-15-drums.md).
- **Advice taken:** the module designer's, 2026-12-15.
- **Related:** [physical instruments](physical-instruments.md), [module faces](module-faces.md), [modulation](modulation.md).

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
| Audio | Output | The sound, one channel for each voice | |

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Timpani, Tom, Bass drum, Snare drum, Frame drum, Hand drum | Tom | Which skin plays |
| Hardness | 0 to 100% | 50% | From felt to wood, or from the palm to the fingers. 50% is the usual one. |
| Position | 0 to 100% | The instrument's usual place | Where it is struck: 0% at the rim, 100% in the middle |
| Pitch drop | 0 to 3 | 1 | How far a hard stroke falls, beside the real drum |
| Ring | 0.2 to 3 | 1 | How long it rings, beside the real one |
| Damp | 0 to 100% | 0% | A hand on the skin |
| Snares | 0 to 100% | 60% | How loud the wires are. Shown for the snare drum. |
| Snare tension | 0 to 100% | 40% | Tighter wires need a harder stroke, and stop sooner. Shown for the snare drum. |

### Rules

1. **Controls are relative to the instrument,** so a new Instrument moves no knob.
2. **Hardness and Position act at the next stroke.** The others act at once, with no click.
3. **The note is the pitch the drum settles on.** A hard stroke starts above it.
4. **A stroke takes half of what rings first,** so a roll builds up a little and stays bounded.
5. **There is no list of techniques.** A slap is a hard hand near the rim, and a bass stroke is a soft one in the middle.
6. **The gate's end does nothing.** Damp stops a drum.
7. **The hand drum is a mix of two measured drums,** so it carries no tradition's name.

### Face

The skin from above. A dot is Position, and drags from the rim to the middle. Rings spread from it, and fade with the sound. On the snare drum, lines below show when the wires rattle.

## Recipe

Modal synthesis of a round skin (P. M. Morse, 1948; J. M. Adrien, 1991) with measured modes, and one shared fall of pitch (N. H. Fletcher and H. Bassett, 1978).

## Acceptance criteria

- [ ] Each instrument meets the [limits](physical-instruments.md#limits), with the pitch read once it has settled.
- [ ] A hard stroke falls in pitch, and a soft one hardly does.
- [ ] A very soft stroke on the snare drum does not rattle the wires.
- [ ] An LFO on any control that acts at once makes no click.
- [ ] Output is the same for every block size and every run.

## Out of scope

Rim shots and the sound of the shell alone, brushes, rubbed drums, the tabla's loaded skin, cymbals, and gongs. Sacred drums are not made.
