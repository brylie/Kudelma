# Bars and Bells Specification

Struck bars, bells, bowls, and tines that are calculated as they are played: marimba, vibraphone, tubular bells, kalimba, and more.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2026-12-16.
- **Catalogue entry:** MT-ACOUS-01. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [Struck bars and bells](../research/2026-12-15-struck-bars-and-bells.md).
- **Advice taken:** the module designer's, 2026-12-15. The face and the icon are drawn on the design board, under "Acoustic instruments, stage A".
- **Background:** [How struck things ring](../learn/how-struck-things-ring.md).
- **Related:** [physical instruments](physical-instruments.md), [module faces](module-faces.md), [modulation](modulation.md).

## Goal

A keyboard plays a marimba, and it sounds even from the lowest bar to the highest. An LFO changes the mallet. A slow random source moves the place that is hit. Nothing is recorded.

## Name and ID

| What | Value |
|---|---|
| Name | Bars and Bells |
| ID | `loom.acoustic.bars-and-bells` |
| Category | Acoustic, a new one, in the Sources family |

`loom.acoustic.*` is the prefix of every calculated instrument. *Why:* `phys` already means moving bodies such as springs. *Why this name:* it says what rings. "Mallets" names the tool, and a kalimba has none.

## Behaviour

### Ports

| Port | Kind | What it does | Unpatched |
|---|---|---|---|
| Pitch | Input | The note, read when it is struck | Middle C |
| Gate | Input | A rising edge strikes. With Let ring off, its end damps. | Silent |
| Velocity | Input | How fast the mallet lands: louder and brighter | 1 |
| Out | Output | The sound, one channel for each voice | |

Any output can be assigned to any control, so the controls have no inputs of their own.

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Marimba, Xylophone, Vibraphone, Glockenspiel, Tubular bells, Singing bowl, Kalimba, Celesta | Marimba | Which table of numbers plays |
| Hardness | 0 to 100% | 50% | The mallet, from soft yarn to hard plastic. On a kalimba, from the flesh of the thumb to the nail. 50% is the instrument's usual one. |
| Position | 0 to 100% | 84% | Where it is hit. 100% is the middle of the bar, 0% its end. Shown for bars only. |
| Ring | 0.2 to 3 | 1 | How long it rings, as a multiple of the real one's time |
| Damp | 0 to 100% | 0% | A mallet or a hand left on it. At 100% only a dead stroke is left. |
| Resonator | 0 to 100% | 100% | How far the tube under the bar is open. Shown for the marimba, the xylophone, and the vibraphone. |
| Beats | 0 to 4 Hz | 1 Hz | How fast a bell's pairs of modes beat. Shown for the tubular bells and the singing bowl. |
| Let ring | Off, On | On | On: a note rings out. Off: it stops when the gate ends. |

### Rules

1. **Controls are relative to the instrument.** *Why:* a new Instrument then moves no knob, and sounds right at the defaults. Position is the one exception: it is the true place on the bar. *Why:* every bar has the same end and the same middle, so one number means the same place on each.
2. **A control that an instrument does not have is hidden** (ADR-0030).
3. **A new Instrument, Pitch, Hardness, or Position acts at the next strike.** The other controls act at once, with no click. *Why:* a bar that rings cannot become another bar.
4. **A strike adds to what rings, and takes half of it first.** *Why:* the mallet rests on the moving bar. So a roll builds up a little, and stays bounded.
5. **Every note is equally loud at the defaults,** to the ear and over the instrument's range. Notes outside that range still play.
6. **Techniques are the controls,** with no list: a damped stroke is Damp, mallets are Hardness, a roll is repeated gates, and a pedal is Let ring.
7. **The vibraphone's motor is an LFO assigned to Resonator.** *Why:* the real motor opens and shuts the tubes. An example patch shows it.
8. **The numbers of an instrument** are partials, ring times, touch times, and tubes, each with its source in the code.

### Face

The body and the place it is hit. A line is the bar, the tube, the bowl, or the tine. A band around it shows how far it swings, and shrinks as the note dies. A dot is Position, and drags. The ring time is shown in seconds. It is the time that is heard, with Ring, Damp, and the tube counted in. With reduced motion the band steps four times a second. With many voices it shows voice 1, as every face does ([one voice](module-faces.md#one-voice)). The drawing is the [body form](module-faces.md#the-body-form).

## Recipe

Modal synthesis, a raised-cosine touch whose time follows Hertz's law of contact, the shapes of a free bar, and loudness evened with the K-weighting of ITU-R BS.1770. The ratios of the marimba's modes are from T. D. Rossing, J. Yoo, and A. Morrison, "Acoustics of percussion instruments: An update", *Acoust. Sci. & Tech.* 25(6), 2004, which was read.

The methods are older, and their first texts were not opened: J. M. Adrien, 1991, for modal synthesis, H. Hertz, 1882, for the contact, and P. M. Morse, 1948, for the bar. Our own tests check what rests on them. The [evidence](../research/2026-12-15-struck-bars-and-bells.md#sources) names the source of each instrument's numbers.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits). Measured by `loom-lab report`, which plays the same code; the numbers are in the [evidence](../research/2026-12-15-struck-bars-and-bells.md).
- [x] A keyboard alone plays it, and velocity changes loudness and brightness (`velocity_is_loudness_and_brightness`).
- [x] An LFO from 1 to 10 Hz on any control that acts at once makes no click. A jump, which is faster, makes none (`a_jump_makes_no_click`).
- [x] A choice of Instrument moves no other control, and waits for the strike (`some_controls_wait_for_the_strike`).
- [x] Output is the same for every block size and every run (`any_block_size_plays_the_same`).

## Out of scope

Twisting modes, bowed bars (MT-ACOUS-12), gongs and cymbals (MT-ACOUS-13), and sympathetic ringing between bars.
