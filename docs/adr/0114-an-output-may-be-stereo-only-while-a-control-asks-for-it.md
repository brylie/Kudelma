# ADR-0114: An output may be stereo only while a control asks for it

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related requirements:** FR-SIG-07 (stereo only where a source makes it), FR-GRAPH-01, NFR-RT-01
- **Supersedes:** [ADR-0020](0020-inferred-channel-count.md) in part: "An output either has as many channels as its module runs (`PerChannel`) or is always stereo (`Stereo`)." There is now a third kind. Everything else in it still holds.
- **Relies on:** [ADR-0022](0022-copies-take-state-from-the-running-instance.md)
- **Decided by:** Brylie, 2026-12-28.
- **Specification:** [stereo.md, An output that opens](../design/stereo.md#an-output-that-opens), and [oscillators.md, Unison](../design/oscillators.md#unison)

## Context

The Oscillator can play up to 8 copies of its wave. Spread between left and right, they sound wide. A new knob, Stereo, sets how far. It starts at 0, and at 0 the sound is mono, as it is now.

The engine works out which cables are stereo when it compiles the patch, before any sound runs. Most modules after a stereo cable then run twice, once for each side, and cost about twice as much. Today an output cannot follow a knob. If the Oscillator declared a stereo output, every patch with an Oscillator would pay for two sides, also with Unison at 1.

Three things in the engine today shape the answer:

- **From mono to stereo is made to be seamless.** Each new right side takes over the state of the left at the swap (ADR-0022).
- **From stereo to mono is not.** The right side is dropped. Where the two sides still differ, as in the tail of a reverb or a filter that still rings, the right side jumps to the left one.
- **A knob that changes the compiled patch takes whole numbers only, and gives up MIDI and modulation.** Stereo needs all three: a smooth range, MIDI, and modulation. MIDI and Scenes also move a knob on the audio thread, which cannot compile.

## Options considered

1. **The Oscillator is always stereo.** Simple, with no new idea in the engine. Every patch with an Oscillator pays for it.
2. **A second output, for stereo only.** Nothing new in the engine either, and only a patch that uses it pays. But the player must move the cable to hear the knob do anything, and on every other Oscillator the port does nothing.
3. **A switch, Mono or Stereo, beside the amount.** The switch alone changes the compiled patch. It is clear, but it is one more control, and the amount does nothing until the switch is on.
4. **A separate stereo Oscillator module.** Two modules for one job, and a player must swap one for the other.
5. **The output is stereo while its amount can be above 0.** The player turns one knob. The engine needs a new kind of output.

## Decision

Option 5, with six rules.

1. **An output may name a control that makes it stereo.** The descriptor says `Channels::StereoWhen("stereo")`. Any module may use it. It is the author's promise that the two sides are the same, bit for bit, while the control is at its lowest.
2. **The output is stereo while that control can be above its lowest value.** That is so when the knob is above it, or when an assignment, a MIDI mapping, or a Scene can move the knob. *Why "can":* these three move it on the audio thread, often many times a second. The patch is then ready before the first move, and never compiles again because of them.
3. **Once stereo, it stays stereo until the patch is opened again,** also with the knob back at 0. The sides are then equal, so it sounds mono. *Why:* the way back is the one that can be heard. Staying also means that a knob that rests near 0 cannot switch the patch back and forth. The price is that the modules after it keep running twice until then.
4. **The patch file does not change.** Whether a cable is stereo still follows from the patch. A patch saved with the knob at 0, and nothing that can move it, opens in mono.
5. **With the control at its lowest, a patch sounds the same whether its cable is open or not.** A few modules play a stereo cable at another level than a mono one: Pan and the Stereo Mixer pan a mono cable and balance a stereo one, which is 3 dB louder at the centre. When a cable is stereo only because a control opened an output, they keep the level of a mono one, on each side. This follows from the patch alone, not from what happened before: the cable's width comes from such outputs and from nothing else. Where a source that is always stereo joins in, the cable is an ordinary stereo one, before and after. In the same way, a module that runs twice only because a control opened an output keeps reading the mean of an ordinary stereo cable at its other inputs, such as a filter's cutoff. *The price:* the two sides of such a cable act as their mean there, also with the knob up. *Why:* the first turn of the knob would otherwise make the sound jump, and a patch saved at 0 would open quieter than it was left.
6. **The Oscillator's Stereo starts at 0.** *Why:* nobody pays without asking. Above 0, rule 2 would make every Oscillator stereo.

## Consequences

- **A patch that leaves Stereo alone costs what it does now.** It compiles to the same schedule.
- **One compile, at one moment:** when a hand first turns the knob up from 0, or when the first assignment, MIDI mapping, or Scene that can move it is added. The Oscillator plays on in mono until the new schedule is in, a short moment later, and then opens smoothly from there.
- **A module after it with random values of its own,** such as noise, gives each side its own values (stereo rule 15). So a patch where Stereo was opened and closed can differ a little from the same patch opened fresh. An export always starts from the patch file, so it is the same every time.
- **The registry checks the name,** and that the module has no input that makes it run once for each side, as for any stereo output.
- **Stereo on its own decides, not Unison.** With Unison at 1 and Stereo up, the output is stereo with two equal sides, and costs as much. *Why:* a second condition would add a second moment to compile.
- **A module that tells a mono cable from a stereo one** must ask which kind of stereo it is, when its level depends on it. A test runs every module on both and fails on any difference.

The proofs of these rules are the acceptance criteria of the specification. They ran on a stand-in source before the Oscillator had the knob. The first run found the jump in level that rule 5 now prevents.
