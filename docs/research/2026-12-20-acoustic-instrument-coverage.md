# Acoustic instrument coverage and reference gaps

**Research snapshot, 2026-12-20.** This maps the instruments named in the
local VCSL 1.2.2 RC audio archive and the main Iowa Musical Instrument Samples catalogue against
LoomDSP at [f77e010](https://github.com/brylie/LoomDSP/commit/f77e0104232be646a3a9ad1893e799c6ef3b7fe3).
It is evidence and a proposed plan, not an agreed specification or a claim
that the present sounds match their acoustic counterparts. This pass reads
catalogues, repository code and local archive metadata. It adds no new
listening or acoustic measurements. Changes made after that commit are not
assessed.

The musician's goal is to play a broad collection of convincing instruments
without downloading a sample library or sampled instrument. The model and
its normal playing controls must stand on their own. Reference recordings
are optional developer inputs for research and evaluation. They do not ship
as model data or become a runtime dependency.

## Start here

- [What exists and what is missing](#what-exists-and-what-is-missing)
- [Source-to-model inventory](2026-12-20-acoustic-source-coverage.csv)
- [Every existing solo and section choice](2026-12-20-acoustic-voice-coverage.csv)
- [How to reach parity](#how-to-reach-parity)
- [How to decide when a voice is ready](#how-to-decide-when-a-voice-is-ready)

## What exists and what is missing

[Instrument progress](../product/instrument-progress.md) is the living record
of Built, Compared, Refined and Accepted states, listening notes and the next
work. This research snapshot maps source names and existing selectors at one
revision. Its `named` and `related` labels describe identity, not progress
states or evidence of acceptance. Update the living record when a voice or
its evidence changes, rather than maintaining a second status in these CSVs.

The [family catalogue](../product/module-catalogue/acoustic-instruments.md)
contains 15 acoustic families. Five have playable family modules. Reeds,
flutes and brass are planned. The other seven are ideas. The detailed
[instrument catalogue](../product/instrument-catalogue.md) gives examples
and techniques to explore, not a promise that all are implemented. The
current five families expose 31 named solo choices and six choices in the
string section. A choice being available does not mean that its sound,
range, articulations or playing response are complete.

| Family | Current state | Work to make the family useful |
|---|---|---|
| Bars and bells | Eight solo choices | Independent ringing notes, restrikes and damping. Preserve the marimba's soft wooden sound and clean bells. |
| Plucked strings | Six solo choices | Retain the liked nylon and steel voices. Improve overlap, body, release and repeated touch without flattening their differences. |
| Bowed strings | Six solo and six section choices | Continuous stored energy across real bow turns, convincing attacks and body, phrasing, independent section players and named-instrument differences. |
| Drums | Six solo choices | Separate stick, hand, beater and mallet gestures. Preserve the current tom as a creative voice. Give concert bass drum and kick distinct goals. |
| Shaken and scraped | Five solo choices | Natural motion, contacts and decay. Remove the unwanted güiro grunt while preserving the rhythm musicians liked. |
| Reeds, flutes and brass | Planned | New breath, contact, bore and gesture models. Iowa covers orchestral examples. VCSL adds recorders, ocarinas, saxophones and a didgeridoo. |
| Struck strings | Idea | Independent strings, hammer behavior, dampers, pedal and sympathetic response for piano and relatives. |
| Free reeds and organ pipes | Idea | Separate reed and pipe behavior, wind, multiple notes and an economical instrument-level voice policy. |
| Buzzing and sympathetic strings | Idea | Instrument-specific buzzing, drone and sympathetic energy. Do not equate this with a plain pluck. |
| Rubbed solids | Idea | Sustained contact with a ringing object, with a clear release and controllable gesture. VCSL includes wine glasses. |
| Gongs, cymbals and steel pans | Idea | Metallic, level-dependent response and damping. Both collections include cymbal or gong material. Do not treat a bell as an equivalent. |
| Voices | Idea | Breath, vocal source and a controllable vocal tract. Neither collection establishes the complete singer or choir target. |
| Electric strings and tines | Idea | String or tine, pickup and player response, with an appropriate signal chain. VCSL's synthesizer recordings are not proof of an acoustic electric piano. |

Iowa's own [catalogue](https://theremin.music.uiowa.edu/mis.html) is useful
for orchestral winds, brass, strings and percussion. The inspected Iowa
[guitar page](https://theremin.music.uiowa.edu/MISguitar.html) also lists
scales on individual strings. Verify the string material and segment those
scales before treating them as isolated note targets. The
[hand percussion page](https://theremin.music.uiowa.edu/MIS-Pitches-2012/MISHandPercussion2012.html)
separately lists woodblocks, granite blocks, claves, güiro, castanets and
triangles. These are not interchangeable with the xylophone voice.

## How to read the inventories

The [source inventory](2026-12-20-acoustic-source-coverage.csv) is
source-first. It has one row for every one of the 104 audio folders in the
local VCSL archive, containing 4,231 files in total. A group is the first
three directory levels under the archive root. These are folder and file
counts, not counts of distinct instruments. They include variants,
legacy sets and synthesized sounds. The archive SHA-256 was
`d7bd399a124ad36f40233a1288c1ec2499567d67ae34745b1c9c107fbe081698`.
The 35 Iowa rows map the main named catalogue groups and the checked hand
percussion groups. They are **not** a file-level audit of every Iowa page,
technique or found object. Both inventories are a dated snapshot. A source
not identified here is not proof that no recording exists.

The `relation` column distinguishes a named LoomDSP choice, a related but
not equivalent choice, a missing named choice, an unresolved target, and a
synthesizer source outside the present acoustic catalogue. For example,
VCSL's mbiras are not renamed kalimbas and a generic hand drum is not a
verified conga. A matching name is a starting point for evaluation, not a
realism rating. Decide separately whether legacy variants need their own
musical targets. Some collection items are toys or effects, so full source
coverage requires an explicit product decision for each, rather than a
blanket promise to reproduce every file.

The [reverse inventory](2026-12-20-acoustic-voice-coverage.csv) has one
row for each of the 31 solo and six section choices, with current reference
candidates and tour IDs. The tour's manifests currently provide selected
references for 17 of the 31 solo names. That number counts names, not
adequate coverage of range or technique. The six section rows do not claim
that a solo take is an ensemble target. The remaining cases need source
selection, gestures, player recordings or all three. Iowa's bowed examples
are isolated strokes. They do not establish where a bow changes direction.

VCSL's [publisher](https://versilian-studios.com/vcsl/) describes the sample
collection as CC0 and its coverage as a starting point with varying numbers
of articulations and layers. Its room, microphone and processing are not
established for each selected take. Do not call it anechoic. Iowa grants
use of its recordings on its [site](https://theremin.music.uiowa.edu/mis.html)
and describes an anechoic chamber for all but piano. Individual pages can
state formats that differ from the overview. Check the actual file, headers,
terms, pitch, recording and technique before a comparison. Iowa's grant is
not a CC0 dedication. The publisher's demo compositions are separate from
its sample collection. The [reference plan](2026-12-19-acoustic-reference-plan.md)
covers provenance and permissions in more detail.

## How to reach parity

1. **Fix confidence in what already exists.** Follow the current
   [instrument progress priorities](../product/instrument-progress.md#what-comes-next),
   which identify drums, violin and glockenspiel from the available
   comparisons. A single spectral measure and take do not settle realism or
   musical importance. Include the user's bow-turn and phrasing concerns.
   Make finite bow reversals continuous without erasing the turn. Compare
   solo strings at several pitches, dynamics and gestures, including a real
   held turn. Compare a section against a permissioned ensemble. Address
   thin or reed-like tone, scratch and static bow pressure independently.
   Preserve deliberate articulation and existing expression controls.
2. **Finish shared note and gesture behavior.** Give separately struck bars
   their own decays and handle a same-object restrike, damping and bounded
   voice stealing. Improve attack and release across the plucked and drum
   families. Test the first gate, repeated notes, overlap and note-off. Keep
   the positive marimba, guitar, bell and snare sounds as regression cases.
3. **Expand references for current voices.** Add only a small, audited set
   per instrument and gesture to the existing
   [developer tour](../dev/acoustic-review.md). Prioritize Iowa xylophone,
   guitar string crossings and VCSL timpani and tubular bells. Add suitable
   erhu, viola da gamba, guitar, cultural and ensemble recordings only when
   the precise identity, terms and playing gesture are verified. No sample
   collection is needed to play LoomDSP.
4. **Build one absent musical family at a time.** Use the existing
   [instrument catalogue stages](../product/instrument-catalogue.md#the-order)
   as a starting proposal, revisited against musician priorities. An early
   wind prototype could use Iowa clarinet and flute as separate held-out
   evaluation sources. Piano, harpsichord, free reeds, organ and cymbals
   require their own state and gestures. A common abstraction must not hide
   a missing family behind a related voice.
5. **Expand named instruments only when they earn their names.** Decide
   whether the need is a default, a shared-family variant, a new contact or
   body, or a new solver. Check local names, tunings, technique and cultural
   context with knowledgeable players. A family selector is not a substitute
   for an intuitive first sound and instrument-specific controls.

The [listening review](2026-12-19-acoustic-instrument-listening-review.md)
records the user's and reviewer's earlier impressions at its older baseline.
Do not treat its scores as measurements of this commit. In particular, the
user liked the musical character of the nylon and steel guitars, the soft
marimba and the clean voices in Eight Bells. The living progress page records
the later accepted marimba work in #1308. Protect those sounds even when an
exposed-note comparison suggests further work. A shared improvement only
transfers where its state and behavior are actually shared.

## How to decide when a voice is ready

A parity claim is per instrument and per playing context. It is not a single
spectral distance or a catalogue checkbox. Agree and record the intended
range, sounding pitch, controls, instrument identity and first-gate sound.
Use several independently recorded permitted examples where possible. Keep
players, pitches, velocities and gestures aside during development, freeze
settings, then try the held-out material. Compare one reusable setting with
the stock setting. Per-note fits are diagnostic ceilings, not presets or
proof of a general model.

Listen to exposed notes, repeated and overlapping notes, varied registers,
soft and hard attacks, sustains, releases and short musical phrases. Test
bow changes, damping, pedal or breath where the instrument calls for them.
Use blind level-matched listening to assess both acoustic resemblance and
whether a musician would compose with the sound. Retain the original levels,
attacks and tails for measurements. A sample's recorded room, playing
technique and microphone are part of the comparison. A short isolated sample
cannot validate connected gestures, instrument mechanics or ensemble blend.

Use the existing tour, scenes and analysis tools to inspect time, pitch,
transients, partials, noise, decay and state changes. Report the window,
units, uncertainty and counterexamples. Keep measurements non-reconstructive
and preserve provenance and permission. Make decisions by listening and by
feature ablation, not an arbitrary spectral score. Test block-size
invariance, deterministic seeds, sample rates, bounded worst-case CPU and
memory, no audio-thread allocation and playable latency under the actual
[physical instruments specification](../design/physical-instruments.md).
Compare whole musical phrases as well as dry voices.

The [clean-room decision](../adr/0018-clean-room-module-development.md) and
[patent decision](../adr/0087-build-from-published-methods-free-of-known-patents.md)
apply throughout. Recordings are evidence for listening and analysis, not a
source of copied implementation code, preset tables or reconstructable
sample-derived synthesis assets. A published theory or independently
written algorithm is not patent clearance. Document provenance and review
new methods and combinations before implementation.

## Next audit work

Check each Iowa percussion and found-object page, including its subgroups,
before describing that collection as exhaustively inventoried. Inspect the
selected VCSL files' actual pitches, gestures and recording conditions.
Expand the source inventory when a newer archive or another licensed
collection is deliberately added. Record a reproducible status per instrument
and technique, including its last tested LoomDSP revision, reference identity,
listening evidence and what remains unknown. This keeps future improvements
separate from the historical review and prevents a named selector from being
mistaken for completed parity.
