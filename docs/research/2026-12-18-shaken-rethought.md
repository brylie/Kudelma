# Shaken Instruments, Thought Again From the Parts

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-18.
- **Question:** why do the shaker, the tambourine, and the sleigh bells not sound like the instruments, and what must a model of them have?
- **Follows:** [Shaken and scraped instruments](2026-12-15-shaken-and-scraped.md).

Do not update this snapshot later; write a new one.

## What was heard

The maintainer listened on 2026-12-18. The güiro is good and the maracas are nearly right. The rest is not:

- **Shaker:** a metallic ring, like a tambourine. After a first change, puffs of noise, and not peas in a hollow gourd.
- **Tambourine:** glass beads in a glass, and its tap a jar lid. After a first change, a rainstick. It should be a wooden ring with small flat metal discs, several of which an impact on the frame or the skin excites.
- **Sleigh bells:** close, but too low. A sleigh bell is a hollow metal ball the size of a walnut with a loose ball inside, and several are tied together.

The first change only moved the numbers of the model: wider bands for the shaker, four short tones for each hit of a jingle, higher bells. So the fault is in the model and not in its numbers.

## What the model has, and what the instruments have

The model is one energy for all beads, hits at random moments, and each hit wakes a few short modes (Cook, see below). That is fine sand in a tube. None of the three is that:

| Instrument | What it is | What the model lacks |
|---|---|---|
| Gourd with peas | Some tens of peas that fly across together and land on the far wall | The peas as a mass that arrives, and single peas that are heard |
| Tambourine | Pairs of thin metal discs, loose on pins in a wooden ring | A disc that rings with dozens of tones at once, and a pair that rattles |
| Sleigh bells | A few bells, each with its tones and a pellet of its own | Bells that are each one thing, and a pellet that bounces |

## What was read

Read by a search of the open literature on 2026-12-18. No source code of any audio software was opened, and no recording was fetched. A source that was only seen in a summary is marked so.

### Grains in a shaken box

Sack, Heckel, Kollmer, Zimber, and Pöschel, "Energy Dissipation in Driven Granular Matter in the Absence of Gravity", 2013 ([arXiv:1305.1011](https://arxiv.org/abs/1305.1011)). Steel beads of 4 mm, 239 to 507 of them, in boxes of 50 and 100 mm, shaken at 1 to 5 Hz, and filmed.

- Above a threshold the grains move as one mass. The wall that drives them gathers them into a layer. The layer leaves the wall when the box is fastest, crosses the gap, and lands on the far wall. So there is one landing for each half of a shake.
- The threshold is an amplitude of the gap divided by π, where the gap is the length of the box less the thickness of the layer.
- Below it, a few grains touch the walls at random moments.
- The energy lost in a cycle goes with the mass times the square of the wall's speed.

It is a box without gravity, and not a maraca. Our own estimate from it: a gourd with 5 to 6 cm of gap has its threshold near 2 cm, so a usual shake gives two short dense landings in a cycle, and a small movement of the wrist gives a thin patter.

No measurement of a real maraca was found: no spectrum, no ring time of the shell, no number or size of seeds, no wall thickness. One museum gives a gourd rattle of 27.3 by 14.5 by 7.5 cm with a wooden handle ([Penn Museum NA1709](https://collections.penn.museum/collections/object/15533)).

### A jingle of a tambourine

- **What it is:** sheet brass or nickel silver, about 5 cm across, shaped like a small cymbal with its rim turned up. Pairs hang loosely on a wire pin in an oval slot, 4 to 20 pairs. Held flat, the jingles stop each other and sound short and dry. Held upright they ring longer, and players often hold it at 40 to 50 degrees. The head is not tuned, and the jingles cover its pitch ([Vienna Symphonic Library Academy, "Tambourine"](https://www.vsl.co.at/academy/percussion/tambourine): a page on the instrument and how it is played. Only its description is used).
- **Its tones:** a thin round plate with a free edge has tones at `λ² / (2π a²) · √(E h² / (12 ρ (1 − ν²)))`, for the radius `a` and the thickness `h`. We solved the condition of a free edge ourselves, for a Poisson's ratio of 1/3 ([the script](2026-12-18-shaken-rethought-plate.py)). It gives `λ²` of 5.251, 9.076, 12.22, 20.52, 21.49, 33.01, 35.24, 38.51, 46.74, and 52.91 for the ten lowest shapes, and 22 shapes up to 123.3. Five of these are printed in A. W. Leissa, *Vibration of Plates*, 1969, tables 2.5 and 2.6, as 5.253, 9.084, 12.23, 20.52, and 35.25 (as quoted by Dong and Liu in [arXiv:2610.29194](https://arxiv.org/html/2610.29194); Leissa itself was not read). Ours are within 0.1% of them.
- **The ratios** to the lowest are 1.73, 2.33, 3.91, 4.09, 6.29, 6.71, 7.33, 8.90, 10.08, and on to 23.5. No two are in tune with each other.
- **Our own estimate:** a flat brass disc of 25 mm radius and 0.5 mm thickness has its lowest tones near 0.7, 1.2, 1.6, and 2.7 kHz, and its 22nd near 16 kHz. The thickness is assumed. The brightness of a jingle is these many high tones together, and not its lowest one. A disc this small also sends out little of what is low: it is as wide as a wavelength at about 2 kHz.
- **A dish is stiffer than a plate.** A shallow shell twice as high as it is thick has a lowest tone about twice the flat plate's (T. D. Rossing and N. H. Fletcher, "Nonlinear vibrations in plates and gongs", *JASA* 73(1), 1983). That is for a held edge, and not a free one.
- **How long one rings:** struck copper rounds held at the centre fall to 1/e in 0.14 to 0.18 s at 5.8 to 6.8 kHz (Dong and Liu). A jingle that touches its pair rings for less. How much less was not found.
- **How hard the touch is:** two small metal parts that meet at 0.5 m/s touch for some tens of microseconds, by Hertz's law of contact (the formula as in Brilliantov and others, *Phys. Rev. E* 53, 1996). So a touch wakes every tone up to and past 10 kHz alike. Our own estimate, and thin discs bend, so it is rough.

Not found: a measured spectrum of a jingle, which parts meet (disc and disc, disc and pin, disc and slot), and how many times in one stroke.

### A pellet bell

- **What it is:** sheet metal bent into a ball, or two halves joined, with a cut across it and a ball or a short rod inside. Cast ones have been made since about 1400 (Wikipedia, "Jingle bell" and "Crotal bell").
- **Measured bells:** eight old pellet bells and copies of them, shaken (Mühlhans, Foramitti, and Pomberger, *Journal of Music Archaeology* 2, 2024). A cast bronze bell of 28 mm and 18 g sounds from 2 to 20 kHz, strongest at 4.5 kHz. Cast bells of 34.5 to 39 mm begin at 0.9 to 2.1 kHz. Thin sheet copies begin at 1.2 to 2.0 kHz. Thick cast copies of 38 to 39 mm begin at 6.8 to 7.7 kHz. These are ranges, and not lists of tones.
- **Thickness counts as much as size.** Our own estimate: a closed brass ball of 30 mm cannot stretch below about 27 kHz, so what is heard is the wall bending, which the cut allows. Bending goes with the thickness over the square of the radius.
- **The pellet:** a pellet bell is hit 20 to 30 times a second when shaken, and a bell with a clapper 5 to 10 times (the same paper).
- **A ball that bounces:** a steel bead of 8 mm on glass keeps 0.94 of its speed at each bounce, whatever its speed, so each flight is 0.94 times as long as the last (Chastaing, Bertin, and Géminard, [arXiv:1405.3482](https://arxiv.org/abs/1405.3482)). That is a plate under gravity, and not a ball in a bell. Our own reading: each crossing of the bell is one strong hit and then a chatter that grows faster and weaker.

Not found: the tones of a ball with a cut, how long a bell rings, and what a pellet that rests on the wall takes away.

### The model we have

P. R. Cook and S. Lakatos, "Using DSP-Based Parametric Physical Synthesis Models to Study Human Sound Perception", *Proc. WASPAA*, 2003, read in full. Beans in a ball were worked out one by one first. From that came the short form: one energy that dies away, hits at random moments that come sooner with more beans, and each hit a short burst through fixed filters. For a tambourine and for sleigh bells there are more filters, and each hit moves them a little at random (Cook, in *The Sonification Handbook*, chapter 9). The 1997 paper in *Computer Music Journal* was not found to read, so none of its numbers are used.

So the short form was made for many beans in a shell. The few loud parts of a tambourine and of sleigh bells are the place where it is weakest.

## Recordings that may be measured

No recording was fetched. These are single instruments that their pages are said to give to everyone. They would be measured only: no sound of them goes into the repository, and a table of numbers names its source.

The terms below are as the search reported them. **Each page is read again before anything is fetched,** and the maintainer agrees to each fetch.

| Where | What | Terms, as reported |
|---|---|---|
| [University of Iowa Electronic Music Studios](https://theremin.music.uiowa.edu/MIS-Pitches-2012/MISTambourines2012.html) | Three tambourines in a room without echo: hit, shake roll, thumb roll, finger roll | "may be downloaded and used for any projects, without restrictions" |
| Wikimedia Commons, `Maracas.ogg` | Maracas | Public domain |
| Wikimedia Commons, `Headless tambourine.wav` | A tambourine without a head, 14 s | CC0 |
| Wikimedia Commons, `Sleigh bells.wav` | Sleigh bells | CC0 |
| Wikimedia Commons, `Audio Zill small 1.mp3` and `2.mp3` | One cymbal of 7 cm | CC0 |

Freesound has single strokes of each under CC0 as well. It gives files to an account only, so they are left out here.

Not found with free terms: a strike on the frame alone, one jingle alone, one pellet bell alone.

What they would settle: where the tones of a jingle and of a bell lie and how long each rings, how many touches a stroke has and over what time, and how the forward and the back stroke of a gourd differ.

## What a new model must have

1. **Things that are each one thing.** A tambourine is some pairs of jingles, and a set of sleigh bells is some bells. Each has its own tones, a little apart from the next one's, and its own loose part. A hit belongs to one of them.
2. **Many tones for each thing.** A jingle needs its 20 or so tones up to 10 kHz and past it, in the ratios of a plate. A bell needs its few strong ones and what lies above. Sixteen modes for a whole instrument cannot hold that.
3. **Loose parts that move as bodies.** A pellet, a jingle on its pin, and a pea each fly across a gap when the frame moves, land, and bounce with less speed each time. So a stroke is a strong hit and a rattle after it, and not hits at random moments. The frame's own movement decides when.
4. **Peas that arrive together.** In a gourd the peas land within a short time of each other, and each pea is one click on the shell. Few enough peas are worked out one by one.
5. **A hit on the frame reaches everything.** A palm on the head or a knock on the ring throws every jingle at once.

Each of these is plain mechanics: bodies in a gap, and plates and shells that ring. The modes are those of [the ring](../design/physical-instruments.md) the other instruments use.

## A first sketch

[The sketch](2026-12-18-shaken-rethought-sketch.py) is a script, and not the engine. It makes one clip for each instrument: a light shake, a roll, four full strokes, four light ones, and a pattern with accents. **Nobody has listened yet,** so these numbers say what the sketch does, and not that it is right.

**How it works.** The frame's speed is given, sample by sample. Each loose body has a gap, and keeps its own speed while the frame's changes. At a wall it bounces with a share of its speed, and below a least speed it rests. Its weight pulls it to one wall. Each bounce wakes the tones of that body alone, as hard as it was fast, and takes some of what rang there. A slow bounce wakes less of what is high. A full stroke stops on the palm in 2 ms, and a light one in the air in 30 ms.

| | Tambourine | Sleigh bells | Gourd |
|---|---|---|---|
| Loose bodies | 8 pairs of jingles | 12 pellets | 40 peas |
| Gap | 6 mm | 16 mm | 45 mm |
| Speed kept at a bounce | 0.45 | 0.55 | 0.2, and uneven |
| Tones | 11 for each pair, from a plate's ratios, lowest 0.9 kHz | 5 for each bell, lowest 2.7 to 4.0 kHz | 6 short ones of one shell, 1.4 to 9 kHz |
| Time to fall 60 dB | 0.30 s at 3 kHz, less above | 0.5 s at 3.3 kHz, less above | 5 to 18 ms |
| Bounces in one full stroke | 14 in 10 ms, then 38 more in 140 ms | 13 in 10 ms, then 73 more in 360 ms | 15 in 10 ms, then 97 more in 240 ms |
| A full stroke falls 20 and 40 dB in | 45 and 140 ms | 185 and 385 ms | 50 and 165 ms |
| Middle of its spectrum, in the pattern | 4.2 kHz | 4.4 kHz | 2.8 kHz |

Every number of the table's first five rows is our own, but the plate's ratios.

Two things the sketch taught:

- **Bodies that are alike land in the same sample.** Forty peas with one weight and one path all came down at once, as one loud click. Real peas go along different lines in a round shell and land on each other. So each body feels its own share of the shake and of its weight, and a pea's bounce is uneven.
- **The gap sets how loud a shake can be.** A body cannot gather more speed than the frame gives it across its gap. So jingles with 6 mm are soft in a light shake and loud in a stroke that stops, and peas with 45 mm are loudest in a roll.

## What it may cost

The lab's report on today's engine, with other work running: a shaken instrument of 16 modes takes 0.12 to 0.13% of real time for one copy, and a drum of 32 modes 0.15%. So a mode is about 0.0015%, and the rest is the hand and the reading of settings. The limit is 0.25% a copy when 64 play.

| Instrument | Modes | Estimate for one copy |
|---|---:|---:|
| Tambourine: 8 pairs of 11 tones, and 3 of the skin | 91 | 0.22 to 0.25% |
| Sleigh bells: 12 bells of 5 tones | 60 | 0.18 to 0.20% |
| Gourd: one shell of 6 tones, and 40 peas | 6 | under 0.15% |

The tambourine is at the limit. Bodies that have come to rest need not be worked out, but a roll keeps all of them awake, so the worst case stays. This is to be measured on the engine, and not taken from the estimate.

The bodies move in every sample, so the output is the same for any block size. Their paths use only sums, products, and comparisons, so they come out the same on every machine.

## After the first listening: measured against recordings

The maintainer listened to the first sketch on 2026-12-18: closer, and the parts can be heard, but all three sound like small plastic toys. They asked for full-size instruments as musicians play them, and agreed to the fetching of the recordings listed above. The licence of each page was read again first: the University of Iowa page says its recordings "may be downloaded and used for any projects, without restrictions", and the Commons files are CC0 or public domain. No sound of them is kept in the repository.

**The instruments at full size.** A concert tambourine has a shell of bent hardwood, 25 to 35 cm across and 5 to 7 cm deep, a calfskin head, and up to 34 hammered jingles of about 5 cm in nickel silver, bronze, or brass (Vienna Symphonic Library Academy; Grover Pro Percussion's pages on its tambourines and jingles, for sizes and metals alone). Harness bells are cast in one piece of brass or bronze round the pellet of iron, from 29 mm (size 1) over 38 mm (size 4) and 51 mm (size 8) to 64 mm (size 12). Each is pinned fast to a leather strap, which bends with the horse. Bronze ones ring for several seconds (Classic Bells, reference pages of a restorer). A maraca's head is 7 to 10 cm across and only partly filled (Wikipedia, "Maraca"; "Maracas" in *How Products Are Made*). No thickness, weight, pitch, or ring time was found in print.

**What the recordings say.** Level in bands, compared with the strongest band, and the time one stroke takes to fall.

| | Below 3 kHz | 4 to 6 kHz | 6 to 10 kHz | 10 to 18 kHz | Falls 20 and 40 dB in |
|---|---|---|---|---|---|
| Three tambourines, one loud hit each (Iowa) | -14 to -30 dB | -5 to -12 | 0 to -19 | 0 to -14 | 135 to 185 ms, 375 to 420 ms |
| First sketch of the tambourine | -7 to -19 | -1 to -7 | -2 to -4 | -7 to -24 | 45 ms, 140 ms |
| Sleigh bells (Commons) | -8 near 2 kHz, else under -28 | -9 | -3 to -13 | 0 near 10 kHz, -5 near 16 kHz | 195 ms, 860 ms |
| First sketch of the bells | 0 to -4 from 2 to 4 kHz | -5 | -8 to -10 | -16 to -41 | 185 ms, 385 ms |
| Maracas (Commons) | under -30 | -5 to -8 | 0 | -7 to -30 | |
| First sketch of the gourd | 0 to -11 | -3 to -12 | -6 to -12 | -17 to -27 | |

So the toy was in the numbers: the sketches had most of their sound from 1.5 to 5 kHz and ended early. The real instruments have little below 4 kHz, most from 5 to 18 kHz, and ring two to three times as long. The single cymbal of 7 cm rings in pairs of tones a few hertz apart (2607 and 2631 Hz, 6205 and 6229 Hz), which beat.

**The second sketch** follows that. Its jingles sound a plate's tones from the fifth up, 16 for a pair, loudest above 7 kHz, and fall 60 dB in 0.6 s at 8 kHz. Its bells have tones in the groups of the recording, fall in 1.3 s, and each follows the hand late by 4 to 34 ms, as on a strap that bends. Its shell has tones from 3.3 to 12.5 kHz. Measured on one full stroke: the tambourine is within 4 dB of its strongest band from 5 to 16 kHz and 36 dB down at 2 kHz, the bells have groups near 2, 4 to 8, and 10 to 14 kHz, and the gourd is strongest from 4 to 8 kHz but still has 8 to 15 dB too much below 3 kHz. **Nobody has listened to the second sketch yet.**

## Open

- Whether the sketches sound like the instruments. Only a listener can say.
- The numbers the literature lacks, above. The recordings may give them.
- Whether 11 tones for a pair of jingles are enough. A real pair has about 40 below 16 kHz.
- Which instrument the Shaker is: a gourd with peas, as the listener described it, or the metal tube with shot it was built as. The maracas are a gourd already.
- Whether the maracas, which were nearly right, move to the new model or stay.
