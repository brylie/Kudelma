# Physical Modelling of Acoustic Instruments: Models, Costs, and Coverage

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-15, on main after PR 1241.
- **Question:** can LoomDSP play a wide range of acoustic instruments from models, with no recorded audio, in real time, and many at once? Which models cover which instruments, what do they cost, and what do playing techniques need?
- **Used by:** nothing yet. It is evidence for a later decision record and specification. Decisions go there, not here.

Do not update this snapshot later; write a new one.

## Method

- The maintainer supplied a list of instruments and playing techniques (General MIDI 1 and 2, orchestral, folk, regional, and historical instruments). It is used here as a coverage check. The outline is ours: it sorts by how the sound is made.
- Published theory was searched for each kind of instrument. [Sources](#sources) says how far each one was checked.
- Small prototypes of a struck bar, a plucked string, a bowed string, a reed with a cylinder, and a shaker were written from published structures and first principles, then checked for pitch and timed. No other project's source code was opened ([ADR-0018](../adr/0018-clean-room-module-development.md)). The program is [2026-12-15-physical-modelling-spike.rs](2026-12-15-physical-modelling-spike.rs), and its first lines say how to run it. It uses Rust's standard library and our own `loom-dsp`, and nothing else.
- A [second round](#a-second-round) added a flute, brass, struck solids, and a drum, and a page that plays them live. Its code is in [2026-12-15-physical-modelling-lab](2026-12-15-physical-modelling-lab/README.md).
- Two ideas in the bowed prototype come from general knowledge, with no source opened for them: solving friction against the string's wave, and remembering whether the string sticks or slips. A specification must find and cite their sources.
- One search result summarised another project's flute code in a sentence. Its page was not opened. The flute prototype does not use the curve that sentence named.

**Limits.**

- Listening was informal. The maintainer heard the first five sounds and liked them very much. Nothing was compared with a recording, and nobody else listened.
- The friction curve, the string's impedance, and the instrument body in the prototypes are our own values. Their bow forces in newtons cannot be compared with a real violin's.
- Aliasing was not measured.
- Free reeds, gongs, pianos, and voices were not prototyped.
- The timings are inner loops with steady controls, on a busy machine (load average about 44 on 10 cores). They leave out the graph, modulation, and the player's gestures.

## Summary

1. **The models are cheap. The rest of the patch is likely to cost more.** The best time of a bowed string with a body was 22 ns a frame, 0.1% of real time on an M1 Pro. A module run in the 96-module reference patch costs about 7 ns a frame, so a voice built from many modules costs more than its string.
2. **A few mechanisms cover most of the list.** About a dozen exciters and resonators, combined, reach most of the acoustic instruments.
3. **The difficulty is in the playing.** A bowed string needs speed, force, and position that move together. In the prototype, a range of light bow forces kept a note going but could not start one.
4. **Most playing techniques are gestures or settings, not new models.** Some swap the exciter, such as pizzicato.
5. **The bow-driven-by-an-LFO idea works,** best when bow force follows bow speed.
6. **Gongs, cymbals, steel pans, and the voice are the hard cases.**

## Choosing a method

| Method | How it works | Fits | Evidence here |
|---|---|---|---|
| Digital waveguide | Delay lines carry waves along a string or tube. Losses sit in one filter. | Strings, cylindrical and conical tubes | Prototyped: 7 to 57 ns a frame |
| Modal | A sum of decaying sines | Bars, bells, plates, drums, bodies | Built (`loom_dsp::modal`): 25 ns for 32 modes |
| Finite differences | The wave equation solved on a grid | Detailed tubes, valves, nonlinear plates | Read: one trumpet took 0.857 s for 1 s of sound at 44.1 kHz, on a 2013-class laptop CPU with vector code [4] |
| Statistical | Random hits in a cloud that dies away, through a few resonances | Shakers, scrapers, rain | Prototyped: 9 ns |

Finite differences give the most physical detail, but the trumpet above used 86% of real time alone. The authors say themselves that waveguides are more efficient [4]. Waveguides and modes are the methods that leave room for many instruments at once.

## Coverage by mechanism

**Evidence** says what stands behind each row. *Prototyped*: built and measured here. *Read*: from a text that was opened. *Search*: seen only in search results, to be read before any specification.

| Mechanism | Instruments from the list | Model | What it needs beyond today | Evidence |
|---|---|---|---|---|
| Struck or plucked solids | Marimba, xylophone, vibraphone, glockenspiel, celesta, tubular and church bells, kalimba, mbira, balafon, gamelan keys, stone chimes, woodblock, triangle | Modal | Tuned mode sets for each body, a mallet with hardness, damping by hand | Prototyped |
| Plucked strings | Guitars, harps, lutes, oud, koto, guzheng, pipa, kora, banjo, harpsichord, pizzicato | Waveguide, one loop | Stiffness, a body, pick and finger types, bends | Prototyped |
| Buzzing bridges | Sitar, tanpura, the hurdy-gurdy's trompette | Plucked or bowed string with a string that touches its bridge | A contact model | Search |
| Struck strings | Piano, fortepiano, clavichord, cimbalom, santur, yangqin | Waveguide with a hammer | A hammer, two or three strings per note, sympathetic ringing | Search |
| Bowed strings | Violin family, erhu, sarangi, viola da gamba, nyckelharpa, hurdy-gurdy wheel | Two waveguide segments with friction between them | The friction junction, a body, bow gestures | Prototyped |
| Bowed solids | Bowed vibraphone and crotales, glass armonica, waterphone | Modal with friction | The same friction, on modes | None |
| Single reeds, cylinder | Clarinets | Waveguide with a reed | Reed, register changes, tone holes, noise | Prototyped |
| Reeds, cone | Saxophones, oboe, bassoon, shawm, shehnai, bagpipe chanters | As above with a cone | A cone needs a more complex mouthpiece join [1] | Read |
| Lips | Trumpet, horn, trombone, tuba, didgeridoo, alphorn, carnyx | Waveguide with a lip resonator | Lips, bell, mutes, the bright edge of loud notes | Read, prototyped |
| Air jets | Flutes, recorder, shakuhachi, ney, pan flute, flue organ pipes | Waveguide with a delayed jet | The jet, breath noise, overblowing | Search, prototyped |
| Free reeds | Accordion, harmonica, sheng, harmonium | Reed that sets its own pitch | A free reed, a hand or mouth cavity | Search |
| Drums | Timpani, toms, taiko, congas, djembe, frame drums, tabla | Modal membrane | Air loading, pitch that falls after a hard hit, hand strokes, snares | Built in part, prototyped |
| Nonlinear metal | Gongs, tam-tam, cymbals, steel pans | Modes that pass energy to each other | Mode coupling | Search |
| Shaken and scraped | Maracas, shekere, cabasa, sleigh bells, guiro, rainstick | Statistical | A scrape that follows a movement | Prototyped |
| Voices | Choir, solo voices, konnakol | Source and formants | Vowels, consonants, words | None |
| Electric and electronic | Electric guitars and basses, electric pianos, drawbar organ, theremin, leads, pads | A string or tine with a pickup, or ordinary synthesis | A pickup; the rest is patching | None |

Sound effects such as applause or a helicopter are patches, not instruments, and are left out.

## What the prototypes show

### Pitch

Four pitches from 130.81 to 880 Hz, at 48 kHz:

| Model | Worst error |
|---|---:|
| Plucked string | 0.1 cents |
| Bowed string | 2.6 cents |
| Bowed string at twice the rate | 1.4 cents |
| Reed and cylinder | 5.9 cents |

The error grows with pitch. A finished model would correct it.

### The reed speaks at the right pressure

Mouth pressure is measured so that 1 closes the reed. The model is silent at 0.33 and sounds at 0.36. Theory for this kind of model puts the threshold near one third when losses are small, a figure recalled and not checked in a source here.

### A bowed note is harder to start than to hold

A steady bowed note has one slip in each period. This is the string's normal motion, called Helmholtz motion. At 220 Hz and a bow speed of 0.2 m/s, these bow forces gave it. The right column starts from a steady note at 0.8 N and position 0.11, then moves there over half a second. Position is the bow's distance from the bridge as a share of the string.

| Position | Force that started the note from rest (N) | Force that kept it going (N) |
|---:|---|---|
| 0.03 | none of them | 6.4 |
| 0.05 | 3.2 | 0.8 to 3.2 |
| 0.08 | 1.6 to 3.2 | 0.4 to 1.6 |
| 0.11 | 0.8 to 1.6 | 0.1 to 1.6 |
| 0.15 | 0.2 to 1.6 | 0.1 to 0.8 |
| 0.20 | 0.2 to 0.4 | 0.1 to 0.4 |

Forces from 0.02 to 6.4 N were tested, each about twice the last. The lightest force that keeps a note is up to eight times below the lightest that starts it, at position 0.11. A 2026 preprint reports the same split in a more detailed model, with a much larger gap of about 30 to 110 times [5]. Force also has to rise as the bow nears the bridge, as Schelleng's limits say (search only [9]).

This is why a plain note-on sounds poor: an attack needs its own gesture.

### An LFO as the bow

The LFO set the bow speed at 196 Hz, peaking at 0.3 m/s, so the bow turned twice per cycle. The table gives the share of 50 ms windows in steady motion at pitch. Windows with a turn in them are left out.

| LFO rate | Force fixed at 0.5 N | Force follows speed, 0.05 to 0.6 N |
|---:|---:|---:|
| 0.25 Hz | 87% | 97% |
| 0.5 Hz | 83% | 95% |
| 1 Hz | 70% | 89% |
| 2 Hz | 73% | 80% |
| 4 Hz | 38% | 55% |

The string recovers after each turn. At 4 Hz each stroke lasts 125 ms, and much of it is attack. Whether that sounds good is a listening question.

### Cost

Apple M1 Pro, 48 kHz, one thread, release build. One frame lasts 20,833 ns. The best of 400 runs is given, since other work on the machine only adds time.

| Model | ns a frame | Share of real time |
|---|---:|---:|
| Modal, 32 modes, today's `loom_dsp::modal` | 25.3 | 0.12% |
| Modal, 32 modes, 32-bit and laid out for vector code | 8.9 | 0.04% |
| Plucked string | 7.5 | 0.04% |
| Plucked string with a 24-mode body | 15.6 | 0.08% |
| Bowed string | 13.2 | 0.06% |
| Bowed string with a 24-mode body | 21.8 | 0.10% |
| The same, string at twice the rate, no rate-change filters | 35.4 | 0.17% |
| Reed and cylinder, solved in four steps | 56.8 | 0.27% |
| Shaker, four resonances | 9.1 | 0.04% |
| 50 voices (24 bowed, 12 reeds, 6 plucked, 8 modal), sharing 8 bodies | 955 | 4.6% |

**The 50 voices are a floor, not the cost of an orchestra.** The large reference patch takes 489.4 µs for 553 module runs in 128 frames ([layered polysynth](../benchmarks/2026-11-16-polysynth-large.md)), or 6.9 ns for each run and frame, with the modules' own work included. If each of 50 voices also ran 10 such modules for gestures and modulation, that would add about 3,450 ns a frame, or 17%. With the models, the total is about 21%, near the 25% that NFR-PERF-01 allows a reference patch. This is arithmetic, not a measurement.

Other limits that matter for an orchestra:

- A cable carries at most 16 voices ([polyphony](../design/polyphony.md), rule 1), so an orchestra is many modules.
- One audio thread runs the whole graph ([ADR-0001](../adr/0001-lock-free-control-audio-boundary.md)).
- Memory is small: the prototype bowed string holds 32 KB of delay lines.

### A second round

Eight instruments in one program, each with four controls that can move at any time.

| Model | Worst pitch error, 110 to 880 Hz | ns a frame |
|---|---:|---:|
| Bowed string, with body | 2.0 cents | 38 |
| Plucked string, with body | 0.1 cents | 36 |
| Reed and cylinder | 7.3 cents | 33 |
| Flute | 4.7 cents | 26 |
| Brass | 11.6 cents | 27 |
| Struck bar | 0.1 cents | 23 |
| Drum | not measured | 27 |
| Shaker | no pitch | 28 |

The strings cost about twice the first round, because every control is smoothed and every setting is worked out at each frame.

- **Many copies.** Four bowed voices with bodies took 0.8% of real time, 16 took 3.4%, and 64 took 13.5%. Each holds about 33 KB. This still leaves out the graph.
- **Wrong settings play wrong notes, as on the real instrument.** The flute jumps to its octave when the jet length leaves a narrow range. The first brass settings played about 250 cents sharp, and a scan of 120 settings found 14 that stayed within 40 cents at four pitches. Tuning tools matter as much as the model.
- **Random controls for 20 s** gave no infinite or missing values. Four of the eight reached the safety limit of 4.0 at times, so levels need work.
- The bell's partials and the body are round numbers from general knowledge, not measurements.

## Playing techniques

### What a bow stroke is

Bow force, bow speed, and the distance from the bridge shape the sound through time [2][3]. Two studies measured players and turned strokes into curves:

- Demoucron models short strokes with a few sine segments each. Peak force in sautillé goes from about 0.5 N when soft to more than 3 N when loud. In a fast martelé the force drops from about 1.5 N to under 0.5 N within the stroke: the bow pinches the string first, then lets go [2].
- Changing a few numbers turns one stroke into a related one, such as martelé into flying staccato [2].
- Maestre models détaché, legato, staccato, and saltato as short chains of curves for the three controls, and draws new ones from a score [3].

So a technique can be a small set of curve settings, at least for the bow. The same may hold for breath and lips, but no source for that was read.

### The eight categories, as controls

The maintainer's list sorts techniques into eight groups. Each maps to a different part of a model:

| Category | Mostly changes |
|---|---|
| Sustains | The gesture: attack, level, vibrato, release |
| Transitions and legato | The gesture and the pitch, with the resonator still ringing |
| Shorts and attacks | The gesture |
| Mutes and colours | A setting: bow or pluck position, a mute filter, the body, damping |
| Tremolos, rolls, ornaments | Repeated gestures or pitch patterns |
| Plucked, struck, strummed | The exciter, and the order of several strings |
| Extended and mechanical effects | Added noises, or a different regime of the same model |
| Continuous expression | Inputs the player holds: pressure, speed, position, pitch |

The last group has a start in LoomDSP: each voice already has pitch with bend, gate, velocity, pressure, and timbre ([polyphony](../design/polyphony.md), rule 28).

Three things do not fit one voice:

- **Strings share an instrument.** Strumming, fret position, and one note per string need a layer that knows about all the strings.
- **Sections.** A section is many players who differ slightly. Running a model for each is one way; a few voices with an ensemble effect is cheaper. Neither was tested.
- **Sympathetic ringing.** Piano pedals, sitar, and viola d'amore types need strings that excite each other.

## What limits the structure

- **A bow and its string cannot be two modules.** Each reacts to the other within a sample. A cable loop adds a one-sample delay and runs one frame at a time ([ADR-0002](../adr/0002-graph-execution-and-feedback.md)). The same holds for reed and bore, and for lips and bore. This fits the exception in [ADR-0081](../adr/0081-a-module-does-its-job-once.md) for parts that work together by design.
- **A body can be its own module.** In the prototypes the sound passes one way from string to body. Plucked and struck strings can even swap the order of string and body, because both are close to linear [1]. A bowed string cannot, because friction depends on the string's motion (our inference).
- **Oversampling adds latency** through its filters, and no Quality level may add latency until #538 ([ADR-0074](../adr/0074-quality-standard-is-todays-sound.md)). Whether friction and reeds alias enough to need it is unknown.
- **Names collide.** `loom.phys` and the [physical systems catalogue](../product/module-catalogue/physical-systems.md) already mean pendulums and bouncing balls.

## Data and rights

- **Body data.** An archive of bridge measurements from more than 60 guitars is published under CC BY 4.0 [8]. The record was seen, not the files. No open set for violins was confirmed.
- **Copyright.** Copyright covers how something is written, not the idea or the equation. We may build a published method in our own code. We may not copy or closely follow someone's code, text, figures, presets, or data without a licence. Our code should be an independent work, not a derivative one: a derivative work needs the owner's permission. [ADR-0018](../adr/0018-clean-room-module-development.md) covers this part.
- **Recordings may be measured.** Harmonics, envelopes, and decay times are facts about a sound. But a sample library's terms can forbid this use, so the safe sources are our own recordings and ones with an open licence.
- **Patents are a separate risk.** A patent covers the method itself. Working clean-room does not avoid one, and a published paper may describe a patented method. The rule proposed beside this snapshot is [ADR-0087](../adr/0087-build-from-published-methods-free-of-known-patents.md).
- **Age lowers the risk.** A patent usually lasts about 20 years from filing, so a method published well before 2006 is the safer choice. A newer patent can still cover an improvement or a combination. See the table below.
- **What was checked.** Google Patents lists the two main waveguide patents, US 4,984,276 and US 5,212,334, as expired, and also US 7,534,953 on reed synthesis (expired 2025-07-18). Google calls its status "an assumption". These are three US numbers, not a patent search, and nothing here is legal advice.
- **Names and traditions.** The list holds instruments with living, some sacred, traditions, and a few terms that are dated or offensive. Names, tunings, and techniques need sources from the traditions themselves before they reach a module or a preset.

| Method | Published | Patent caution |
|---|---|---|
| Plucked string loop, friction and reed junctions, modal synthesis | Early 1980s or before, as recalled | Lower |
| Waveguides, commuted synthesis, statistical shakers | 1986 to 1997 | Lower. The two waveguide patents checked are listed as expired |
| Curves for bow strokes drawn from measured players | 2009 to 2010 | Check first |
| Real-time tanpura bridge, friction with bristle memory, real-time gongs | 2016 to 2023 | Check first |

## Open questions

For a decision record:

1. Do coupled models and instrument data live in a new crate, for example `loom-physical`, or in `loom-dsp`? [ADR-0035](../adr/0035-pure-dsp-algorithms-in-loom-dsp.md) puts every pure algorithm in `loom-dsp` today.
2. Does "no samples" allow small tables of measured modes?
3. Which modules does a player see: one per mechanism, or one per instrument family?
4. Where does the gesture layer live, and how does a technique reach it: a select list, a key switch, a cable, or all three?

For more research:

5. Do the prototypes sound convincing? This comes first, and needs more ears.
6. How much do friction and reed models alias?
7. What do breath and lip gestures look like, as measured?
8. Can a light mode-coupling model give a believable gong?
9. How is realism judged: which recordings, which listeners, which test?
10. What does a whole voice cost inside the engine?

The bowed string is the most useful next test. It has the hardest gestures of the prototyped models, and question 10 can be answered with it.

## Sources

**Read**: the text was opened, at least in the parts named. **Search**: only a search result or summary was seen. Nothing above rests on a Search source unless it says so.

1. J. O. Smith, *Physical Audio Signal Processing*, online edition, CCRMA, Stanford University. https://ccrma.stanford.edu/~jos/pasp/. **Read** by a research agent: the pages on the bowed string, the bow-string junction, single reeds, brasses, lips, and commuted synthesis.
2. M. Demoucron, "The Violinist's Bestiary: Characterizing Bowing Parameters of Technical Bow Strokes", *Proc. Second Vienna Talk*, 2010. **Read**.
3. E. Maestre, "Data-Driven Statistical Modeling of Violin Bowing Gesture Parameter Contours", Universitat Pompeu Fabra, 2009. https://mtg.upf.edu/node/1396. **Read** in part: the abstract, the introduction, and sections 2 and 4.2.
4. R. L. Harrison, S. Bilbao, J. Perry, and T. Wishart, "An Environment for Physical Modeling of Articulated Brass Instruments", *Computer Music Journal*, vol. 39, no. 5, pp. 80-95. https://doi.org/10.1162/COMJ_a_00332. **Read** in part: the introduction, the section on the C port with table 1, and the conclusion, in the accepted manuscript.
5. H. Beigi and G. Conneely, "Learned Bow Control on a Measured Bowed-String Model", arXiv:2609.14990, 2026. Preprint. **Read**: the abstract only.
6. L. Millot, "A proposal for a minimal model of free reed", arXiv:2401.01606. **Read**: the abstract only.
7. V. Välimäki, J. Pakarinen, C. Erkut, and M. Karjalainen, "Discrete-time modelling of musical instruments", *Reports on Progress in Physics*, vol. 69, pp. 1-78, 2006. **Search**. The review to read first before a specification.
8. R. Mores, "Archive for the acoustical documentation of classical Spanish guitars, flamenco guitars and romantic guitars from private and public collections: bridge mobility", HAW Hamburg, 2021. https://doi.org/10.5281/zenodo.4604576. **Read**: the repository record only.
9. Schelleng's bow force limits, as described on CCRMA and McGill course pages. **Search**.
10. M. Ducceschi and C. Touzé on nonlinear plates (DAFx-15), S. Bilbao and others on real-time gongs (DAFx23), and M. Monteil, O. Thomas, and C. Touzé on steel pans (*Applied Acoustics*, 2015). **Search**.
11. P. R. Cook on physically informed percussion models, 1997. **Search**.
12. J. O. Smith and S. A. Van Duyne, "Commuted Piano Synthesis", *Proc. ICMC*, 1995. **Search**.
13. M. van Walstijn, J. Bridges, and S. Mehes on a real-time tanpura model (DAFx-16). **Search**.
14. S. Willemsen, S. Bilbao, and S. Serafin, "Real-Time Implementation of an Elasto-Plastic Friction Model using Finite-Difference Schemes" (DAFx 2019). **Search**: it reports one bowed string under 6% of a CPU.
