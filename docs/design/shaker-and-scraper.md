# Shaker and Scraper Specification

Instruments made of many small hits: maracas, shaker, tambourine, sleigh bells, and güiro. A hand that moves plays them.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2026-12-16.
- **Code:** `crates/loom-modules/src/acoustic/shaker.rs`; the algorithm in `crates/loom-dsp/src/shaken.rs`.
- **Catalogue entry:** MT-ACOUS-08. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [Shaken and scraped instruments](../research/2026-12-15-shaken-and-scraped.md).
- **Advice taken:** the module designer's, 2026-12-15.
- **Background:** [How struck things ring](../learn/how-struck-things-ring.md).
- **Related:** [physical instruments](physical-instruments.md), [module faces](module-faces.md), [modulation](modulation.md).

## Goal

An LFO is a hand that shakes a maraca. Make it faster, and the maraca is louder. The same LFO draws a stick over a güiro. Nothing is recorded.

## Name and ID

Shaker and Scraper, `loom.acoustic.shaker-and-scraper`, in the category Acoustic.

## Behaviour

### Ports

| Port | Kind | What it does | Unpatched |
|---|---|---|---|
| Motion | Input | Where the hand is, from -1 to 1. Turning it sharply throws the beads. On the güiro, its way is the stick's way. | Still |
| Gate | Input | A rising edge is one stroke, and its end is the lighter one back. On the güiro, the stick moves while the gate is on. | Silent |
| Velocity | Input | How hard the stroke of the gate is: louder, brighter, and sharper. On the tambourine, a strong one meets the palm. On the güiro, it presses the stick harder. | 1 |
| Out | Output | The sound, one channel for each voice | |

There is no Pitch, as none of these plays a note.

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Maracas, Shaker, Tambourine, Sleigh bells, Güiro | Maracas | Which one plays |
| Beads | 0 to 100% | 50% | How many seeds, jingles, or bells. 50% is the instrument's usual number. Hidden for the güiro. |
| Settling | 0.3 to 4 | 1 | How long they go on after a stroke. Hidden for the güiro. |
| Notches | 2 to 12 mm | 5 mm | How far apart the notches are. Shown for the güiro. |
| Stroke | 0.1 to 2 m/s | 0.6 m/s | How fast the gate moves the stick. Shown for the güiro. |
| Size | 0.6 to 1.6 | 1 | A bigger one is lower |
| Ring | 0.3 to 3 | 1 | How long each hit rings |
| Hardness | 0 to 100% | 50% | Soft beads or a soft stick give dull hits, and hard ones bright hits. 50% is the instrument's usual one. |
| Seed | 1 to 65535 | 1 | Picks the hits. Each voice draws its own from it. |

### Rules

1. **Motion and Gate add up.** Either plays alone.
2. **A still hand is silent,** wherever it is.
3. **The hits are random and repeat exactly.** The same patch gives the same sound every time.
4. **Each voice has its own hits,** so several sound like several players.
5. **A new Instrument plays at once,** and what rang fades in a few milliseconds. *Why not at the next stroke, as on a drum:* a hand that moves has no stroke to wait for.

6. **An accent differs in tone, not only in loudness.** A bead that hits faster wakes more of the high tones, as if it touched the shell for a shorter time. The beads of a strong throw land together, so its start is sharper. This is our own assumption, and so is how much, as no measurement was found. *Why:* these instruments play a pulse of light strokes with a strong one among them. If the strong one is only louder, the rhythm is flat.
7. **A light stroke of the tambourine is a shake in the air, and a strong one meets the palm.** The skin and the wooden rim grow with the cube of Velocity, and the jingles only as Velocity does. So there is no switch between the two, and Velocity alone plays a rhythm of shakes and smacks. Motion never wakes the skin.

### Face

The shell, from side to side with the hand, over a line that is its way. Its beads are dots: they lie at the foot, fly as high as their energy, and settle after. A few stand for many, and there are more when Beads is higher. On the güiro, the stick over its notches, with a dot where it knocks, and the notches stand closer as Notches does.

The words at the top right are how long the beads take to settle, "Settles 140 ms", or how long a stroke over all the notches lasts, "Stroke 417 ms". There is no handle.

## Recipe

Random hits that share one energy, and a stick that each notch knocks once. These were read: P. R. Cook and S. Lakatos, "Using DSP-based parametric physical synthesis models to study human sound perception", *Proc. WASPAA*, 2003, for the hits; and K. van den Doel, P. G. Kry, and D. K. Pai, "FoleyAutomatic: physically-based sound effects for interactive simulation and animation", *Proc. SIGGRAPH*, 2001, for the notches. The paper that first gave the hits, P. R. Cook, *Computer Music Journal* 21(3), 1997, was not opened.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits), the pitch limit aside. No setting brings it to the limit of a sample (`extremes_stay_in_range`).
- [x] An LFO on Motion plays it with no gate, and a still one is silent.
- [x] A keyboard alone plays it.
- [x] A hard stroke is brighter and sharper than a light one (`an_accent_is_brighter`, `an_accent_is_sharper`), and wakes the skin and the rim of the tambourine (`a_strong_stroke_meets_the_palm`).
- [x] Output is the same for every block size and every run.

## Out of scope

Rattles with a ritual use, such as the sistrum. Rainsticks, ratchets, and washboards may come later.
