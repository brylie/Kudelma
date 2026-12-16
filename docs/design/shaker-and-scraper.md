# Shaker and Scraper Specification

Instruments made of many small hits: maracas, shaker, tambourine, sleigh bells, and güiro. A hand that moves plays them.

- **Kind:** living specification.
- **Status:** Agreed by Brylie, 2026-12-16. No module is built yet.
- **Catalogue entry:** MT-ACOUS-08. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [Shaken and scraped instruments](../research/2026-12-15-shaken-and-scraped.md).
- **Advice taken:** the module designer's, 2026-12-15.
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
| Velocity | Input | How hard the stroke of the gate is. On the güiro, it also presses the stick harder. | 1 |
| Audio | Output | The sound, one channel for each voice | |

There is no Pitch, as none of these plays a note.

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Maracas, Shaker, Tambourine, Sleigh bells, Güiro | Maracas | Which one plays |
| Beads | 0 to 100% | 50% | How many seeds, jingles, or bells. Hidden for the güiro. |
| Settling | 0.3 to 4 | 1 | How long they go on after a stroke. Hidden for the güiro. |
| Notches | 2 to 12 mm | 5 mm | How far apart the notches are. Shown for the güiro. |
| Stroke | 0.1 to 2 m/s | 0.6 m/s | How fast the gate moves the stick. Shown for the güiro. |
| Size | 0.6 to 1.6 | 1 | A bigger one is lower |
| Ring | 0.3 to 3 | 1 | How long each hit rings |
| Softness | 0 to 100% | 0% | Duller hits |

### Rules

1. **Motion and Gate add up.** Either plays alone.
2. **A still hand is silent,** wherever it is.
3. **The hits are random and repeat exactly.** The same patch gives the same sound every time.
4. **Each voice has its own hits,** so several sound like several players.

### Face

The hand's place from side to side, with the beads as dots that fly when it turns and settle after. On the güiro, the stick over its notches.

## Recipe

Random hits that share one energy (P. R. Cook, 1997), and a stick that each notch knocks once (K. van den Doel and others, 2001).

## Acceptance criteria

- [ ] Each instrument meets the [limits](physical-instruments.md#limits), the pitch limit aside.
- [ ] An LFO on Motion plays it with no gate, and a still one is silent.
- [ ] A keyboard alone plays it.
- [ ] Output is the same for every block size and every run.

## Out of scope

Rattles with a ritual use, such as the sistrum. Rainsticks, ratchets, and washboards may come later.
