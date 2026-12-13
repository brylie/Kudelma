# ADR-0081: A module does its job once; more come from copies or a sub-patch

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related requirements:** FR-LIB-12 to FR-LIB-15, FR-LIB-24, FR-ENCAP-10
- **Builds on:** [ADR-0017](0017-primitives-traits-and-abstractions.md) (small modules do one job each), [ADR-0072](0072-math-modules-are-single-purpose.md) (math modules are single-purpose)
- **Related decisions:** [ADR-0040](0040-stack-copies-and-mode-modules-are-implied.md) (stack copies), [ADR-0043](0043-unpatched-means-normalled.md) (normals)
- **Evidence:** [Built-in copies in the module library](../research/2026-12-12-built-in-copies-audit.md), a dated audit of every module on `main`

## Context

Some modules hold their job several times over. Chance had four lanes: four trigger inputs, four chance knobs, and eight outputs, where one lane is the whole job. Clock has three extra gates, each with its own ratio and swing. Mixer and Stereo Mixer have four inputs, each with its own level and mute.

ADR-0017 says a primitive has one job, and ADR-0072 applied that to math modules. Neither says what to do when a module repeats one job side by side. So each module chose for itself, and the count it chose (four, eight) became a limit the player cannot change.

LoomDSP already has two ways to get more than one of something:

- **Copies.** Place the module again, or copy and paste it. A copy costs one tile.
- **Sub-patches.** A stack runs N copies of its inside (ADR-0040), and an abstraction ships a familiar device as an open patch (FR-LIB-24). Euclidean rings is four Euclidean Rhythm modules on one phase, in a built-in sub-patch.

On 2026-12-12, after asking for Chance to shrink to one input and two outputs, Brylie stated the principle: prefer single-purpose modules, and use several of them, or encapsulation, for higher-order uses.

### Words used here

A **built-in copy** is a set of ports and parameters that repeats inside one module and does the same job, on its own input or towards its own output, beside the other sets. Chance's `trigger2`, `chance2`, `a2`, and `b2` are one built-in copy.

"Lane" has other meanings in LoomDSP: values over song time (ADR-0077) and a row of steps in a grid editor. This decision uses "built-in copy" so the rule does not depend on the word. A module with several such lanes, each doing the same job towards its own output, has built-in copies, and the test below applies to it.

## Options considered

1. **Leave it to each module.** No breaking changes. The library keeps two ways to get more of a job, a fixed count stays a hidden limit, and tiles grow to fit copies most patches do not use.
2. **One job per module, with no exceptions.** Simple to state. But some modules exist because their parts act on one another: a set of phases that pull one another, a set of outputs that read one shared phase at fixed offsets, a mixer whose job is the sum. Splitting those breaks the job itself.
3. **One job per primitive as the default, with exceptions and additions.** A primitive does its job once. A module holds several parts only where the parts work together by design, and says why.

## Decision

Option 3.

1. **A primitive does its job once.** This is the default. A built-in primitive has no built-in copies, and the one-copy primitive always exists. A player who needs the job twice places a second module, or a sub-patch in stack mode.
2. **The test.** Would N copies of a one-copy version, fed the same inputs, give the same outputs? If yes, the module has built-in copies, and rule 1 applies.
3. **Exceptions are where the parts work together by design.** A module may hold several parts when they share state, when logic runs across them, or when one shared phase ties them together and that tie is the point of the module. Its spec states the exception and the reason. "It saves a tile" is not a reason.
4. **A multi-lane module can be added on top of the primitives.** It earns its place when its lanes work together in a way copies or a sub-patch cannot easily give: lanes with their own length and direction under one clock, polymeter, relations between lanes, or one editor over all lanes. It is an addition to the collection and never replaces the primitive. It gets its own catalogue entry, which says why copies are not enough, in the entry or in a short ADR. The expected example is a multi-lane sequencer: for now the sequencer has one lane, and a multi-lane sequencer may return later as such an addition.
5. **Voices belong to polyphonic cables.** A module that plays several notes or values at once does it on the voices of one cable ([polyphony](../design/polyphony.md)), never on numbered ports.
6. **Higher-order uses ship as abstractions** where copies are enough. A familiar device built from several copies of a job ships as a built-in sub-patch, as Euclidean rings does, so a player can open it and change the count.

The rule does not cover these, because they are not copies of one job:

- **Many inputs to one result.** A sum, a choice, or a logic function over several inputs is one job: Mixer's sum, Selector's pick, Logic's vote.
- **One state read out on many ports.** Step Select's gates, Phase Split's parts, Shift Register's stages, Voice Split's voices, a filter's responses, and Crossover's bands read one state, so a copy would not have it.
- **Repeats inside the sound that end in one output.** Delay taps and Filter Bank bands share one buffer or one input and one output, and are set by one rule.

**Confirmed exceptions,** by the same test. LFO's `out90`, `out180`, and `out270` read one phase at fixed offsets, and that set of offsets is the point of them. Coupled Phases' four phases pull one another forward, so copies could not do the job.

Brylie's principle, 2026-12-12; accepted by Brylie on 2026-12-12. Which other modules change, and when, is decided per module from the audit.

## Consequences

- **A smaller tile for most modules.** A module shows one copy of its controls, so the tile fits what most patches use.
- **No hidden limit.** The count is how many modules the player places, not a number chosen when the module was written.
- **More tiles in some patches.** A patch that used four lanes of Chance now places four Chance modules. Where a set of copies is a common device, it ships as an abstraction (rule 6), which is one tile on the canvas.
- **Breaking, per module.** A module the audit names as having built-in copies changes only if its own decision picks a change, in its own pull request, with every patch, test, and reference render updated, during the early alpha (AGENTS.md, Project stage). LFO and Coupled Phases are confirmed exceptions and do not change. This decision changes no module by itself.
- **Specs agreed before this decision are looked at again before they are built.** The audit names the Multi-lane sequencer (four lanes) and Automation (eight lanes per module). Changing them before they are built costs no patches. The sequencer is built with one lane first (rule 4); its spec and catalogue entry change before it is built. FR-LIB-14 asks for a one-lane sequencer and polymeter from copies, and leaves a multi-lane module to a later addition.
- **Normals between copies go away.** ADR-0043 lists "Chance lanes: a lane follows the lane above" as a module-specific normal. Once Chance has one lane, that entry no longer applies. ADR-0043 stays as written, since accepted ADRs are frozen; the normals explainer and the Chance spec change with the module.
- **The catalogue checks it.** The catalogue's rules for adding a type point to this decision next to the merge rule.

## Prior art

Hardware modular systems sell both single and multiple versions of the same circuit, because panel space and price push towards packing several into one module. A software patch has no panel cost for a second copy, so that reason does not hold here. Max and Pure Data build repeated structure from copies of small objects inside abstractions, which is the model rule 6 follows. We take the idea, not the designs ([ADR-0018](0018-clean-room-module-development.md)).
