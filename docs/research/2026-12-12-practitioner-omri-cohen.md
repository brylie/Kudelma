# Practitioner Snapshot: Omri Cohen, Generative Ambient Patching

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on `main` after #1136 merged. Sources were read on this date.
- **Used by:** [Lens card: generative, voice by voice](2026-12-12-lens-generative-voice-by-voice.md), the first practitioner review.
- **Persona and use cases:** Ilmari, UC8 and UC12 in [personas and use cases](../product/personas-and-use-cases.md).

This is the pilot of a practitioner review. Our module reviews ask whether each module is right. A practitioner review asks whether the module collection lets someone with a real practice make what they make, quickly and live, and teach it. This snapshot records one practice from public sources, in our own words. The [lens card](2026-12-12-lens-generative-voice-by-voice.md) turns it into questions a reviewer can answer. Do not update this snapshot later; write a new one.

Omri Cohen is an ambient musician and a teacher of modular synthesis, mostly in a software modular environment. We chose this practice because self-playing, generative systems are a main LoomDSP user story, and because the teaching is public and large.

## How to use this document

- It names a person, products, and third-party modules as facts. Only research snapshots may do that (ADR-0018). The lens card and anything built from it use LoomDSP's own vocabulary.
- It records **techniques and habits**, never a patch recipe. Challenge patches built later start from a technique in the card, not from any one video. We do not recreate signature patches.
- Every claim carries one of three marks:
  - **[S] Stated:** a source says it in words.
  - **[O] Observed:** read from the order and titles of a video's chapters. Checkable, but it is our reading.
  - **† Unverified:** from a search summary, or a guess from a module's name. Needs a check before anything rests on it.

## Method

- Read one long interview ([S1]) and the teacher's own pages ([S2], [S3]).
- Read the description and chapter list of ten generative or ambient videos, from a blog that reposts them with the uploader named ([V1] to [V10]). The chapter lists are short facts; we did not copy descriptions.
- Sorted what the sources show into: what is made, techniques, how a patch grows, how the teaching runs, and tools.

**Limits.**

- Nobody watched the videos. Everything marked [O] comes from chapter titles and their order, not from what is said or heard in them.
- The paid courses could not be read: the course page returned only its title. The course outline below is from a search summary and is marked †.
- One video page in the search results ("stereo 4 voice generative chords", December 2025) was by another maker and is left out.
- No source covers what the learner is left to discover, or live performance beyond a page that lists live streams with no content. The card does not make claims on either; its live questions come from Ilmari and UC3, not from this practitioner.
- Module roles guessed from third-party module names are marked † and are not used in the card.

## What they make

- Ambient and experimental music, which the teacher calls cinematic sonic explorations [S1]. Long, slow pieces built from repeating sequences and a lot of reverb [S1].
- One release of piano pieces; the rest is modular [S1].
- Composes mainly inside the software modular, used as a complete system; sometimes adds an outside synth or an acoustic instrument [S1].

## Techniques they return to

1. **Reverb on everything** [S1]. Reverb is part of the composition, not a last step: the interview names it as a habit while patching, and again when mixing hardware recordings.
2. **Listening to repeating sequences while patching** [S1]. The piece grows while it already plays.
3. **A chord source drives several voices** [O, V6, V7]. Chords come first, then each voice takes a different job from the same harmony: chords on an oscillator, an arpeggio, a bass, random notes, noise.
4. **A quantiser early** [O, V1]. In the self-playing build, the quantiser arrives right after the first voice makes notes, so every later voice is in key.
5. **Slow structure from counting and comparing** [O, V1]. Counters and a comparator change the chords and bring voices in, instead of a hand-written song form.
6. **The sound drives the control** [O, V4, V9]. An envelope follower and a slope detector read one voice and turn it into control for others, in place of a random source.
7. **Shift registers for related variation** [O, V4, V8]. One changing value feeds several voices, each a step behind the last, so the parts differ but belong together. A "four levels of chord progressions" video climbs from a note sequencer to a shift register as its last level [O, V8].
8. **A drone as the floor** [S V10; O V2]. One ambient piece is described as starting from a drone and textures, with voices added slowly [V10]. A beginner build ends with a bass drone [V2].
9. **Texture late, noise as a voice** [O, V1, V5, V6]. Noise appears near the end of several builds as its own voice ("noise swirls", "texture with noise").
10. **Bursts and ratchets as accents** [O, V1, V3, V5]. Short bursts of notes, or ratcheted hits, sit over the slow parts.
11. **Fading out and letting it play** [O, V1]. A self-playing build ends with a chapter on fading things out and one on letting it play.
12. **Fixed setups** [S1]. The teacher likes fixed systems, including ones shaped by hardware limits, and maps chosen controls of a fixed chain to one control surface.

## How a patch grows over a session

- **One voice at a time** [O, V1, V3, V5, V6, V9]. Most builds with chapters are split into numbered voices: "first voice", "second voice", up to five. Each chapter adds one musical role.
- **Chapters are named by musical role** [O]: chords, arp, bass, sequence, texture, drone. Module names appear inside the role, not in its place.
- **The first sound comes fast** [O]. Introductions run from 15 seconds to about 90 seconds before the first voice is patched.
- **Control comes before most voices** [O, V5]. One build sets up a "first function" before the first voice and a "second function" before the bass, so modulation exists before the sound that uses it. The "functions" are likely the channels of a function generator†.
- **Harmony before ornament** [O, V2, V6]. A random sequence, then harmony, then the drone [V2]; chords, then arp, bass, random notes, noise [V6].
- **Processing joins as its own step** [O, V3]. A pitch-shifted delay gets its own chapter between voices.
- **The patch is heard all the time** [S1]. Patching and listening are the same activity.

## How they teach

- **Teaching to learn** [S1]. The teacher started making videos to learn the material, and says teaching is the best way to learn.
- **Less, so it can be digested** [S1]. They cut from three to five videos a week, because viewers had no time to take everything in.
- **A glossary of building blocks** [S2]. "New to Modular?" is 47 short videos, about three hours, described as a glossary in video form: envelopes, oscillators, quantisers, then ring modulation, FM, and shift registers. Reference to dip into, not a sequence.
- **Basics, then practice** [S1]. One course teaches synthesis basics; a second builds patches and shows several approaches to each.
- **A course outline**†. A search summary describes a 40-video course in four groups of ten, from a simple subtractive voice through sequencing and sound design to generative patching with looping functions, randomness, and probability. Not checked against the page.
- **Build from scratch, on camera** [O]. Most generative videos are titled "from scratch" and build the whole patch in 20 to 40 minutes.
- **Levels** [O, V8]. One video teaches a topic as four levels, each a new approach to the same musical goal.
- **The patch is shared** [S, V5, V6]. Finished patches are published for download, so the learner can open the result and take it apart.

## Tools

- A software modular environment, used since 2017, as the main instrument [S1]. Chosen partly because it is free, so every learner has the same setup [S1].
- A DAW for multitrack recording and mixing of hardware [S1]. Hardware modules bought after using them in software [S1]. Rack and hardware are now kept apart, because the hybrid setup became too much [S1].
- Co-designed several third-party modules, including a granular sampler, an audio slicer, a delay and looper, and a control-mapping module for fixed setups [S1].

## What this means for LoomDSP

These are pointers for the lens card, not findings. Findings come from the challenge patches.

- The practice rests on catalogue families we already have: quantise, chord, arpeggiator, shift register, counter, compare, envelope follower, random, noise, reverb, delay, mixer. The review is whether they combine quickly, not whether they exist.
- "Reverb on everything" and "one voice at a time" make mixing and send effects central. A patch of five voices into one reverb should be quick to build.
- "Control before the voice" and "the sound drives the control" test normals (ADR-0043) and the meaning of unpatched inputs.
- "Let it play" and "fade out" test long-form behaviour: UC8 and UC12.
- "Patches shared for the learner to open" tests our help pages, module faces, and example patches as teaching material.

## Sources

Read on 2026-12-12. Video pages are reposts on a blog that embeds the uploader's video and its description; the uploader was confirmed on each.

- [S1] Peter Kirn, "Featured Artist: Omri Cohen", VCV News. <https://vcvrack.com/news/Featured-Artist-Omri-Cohen>
- [S2] Omri Cohen, "New to Modular?". <https://omricohen-music.com/index.php/2019/09/05/new-to-modular/>
- [S3] Omri Cohen, author page and post list. <https://omricohen-music.com/index.php/author/omricohen/>
- [V1] "Let's build a self-playing generative ambient patch", 2023-02. <https://www.matrixsynth.com/2023/02/lets-build-self-playing-generative.html>
- [V2] "Beginner-friendly generative ambient patch from scratch", 2025-01. <https://www.matrixsynth.com/2025/01/beginner-friendly-generative-ambient.html>
- [V3] "Generative ambient from scratch", 2024-07. <https://www.matrixsynth.com/2024/07/generative-ambient-from-scratch.html>
- [V4] "Let nature take control over your patch", 2024-02. <https://www.matrixsynth.com/2024/02/let-nature-take-control-over-your-patch.html>
- [V5] "Generative patch from scratch" with a function generator, 2021-08. <https://www.matrixsynth.com/2021/08/generative-patch-from-scratch-with.html>
- [V6] "Generative chord progressions made easy", 2022-03. <https://www.matrixsynth.com/2022/03/generative-chord-progressions-made-easy.html>
- [V7] "Generative patch from scratch" with a polyphonic sequence, 2025-09. <https://www.matrixsynth.com/2025/09/generative-ambient-patch-from-scratch.html>
- [V8] "4 levels of chord progressions", 2021-10. <https://www.matrixsynth.com/2021/10/4-levels-of-chord-progressions.html>
- [V9] "Generative patch from scratch" with an FM voice, 2021-11. <https://www.matrixsynth.com/2021/11/generative-patch-from-scratch-with.html>
- [V10] "Ambient with VCV Rack", 2024-03. <https://www.matrixsynth.com/2024/03/ambient-with-vcv-rack.html>
- † Course outline from a search summary of <https://omricohen.gumroad.com/l/practicalmodular>; the page itself returned only its title.
