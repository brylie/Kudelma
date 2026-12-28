# How a breath becomes a note

Blow a steady stream of air through a clarinet. The pressure in your mouth changes slowly. The pressure just inside the mouthpiece rises and falls hundreds of times a second. What makes it pulse?

## Two jobs for the same pressure

The tip of a thin strip of cane, the reed, leaves a gap at the mouthpiece. The difference in pressure across the gap pushes air through it. It also bends the reed towards the mouthpiece. Blow harder and the air moves faster through a smaller hole.

Imagine turning up the pressure very slowly. Call the pressure that would just shut the gap 100%.

- At first the extra speed matters more. More pressure gives more flow.
- Near a third of the closing pressure the flow reaches a peak.
- Beyond that, closing the gap matters more. More pressure gives *less* flow.

The simple model gets that peak by multiplying the gap left, `1 − p`, by the speed, which goes as `√p`. The product peaks at `p = 1/3`. A real tube loses some of the sound on the way round, so the player needs a little more pressure to start a note.

## The tube keeps time

Send a small rise of pressure down the tube. At an open end some sound escapes. A fall of pressure travels back. At the reed this changes the pressure difference across the gap, which changes the flow again. On the falling side of the flow curve the player can put energy back into the wave each time it returns.

The returning wave has the opposite sign. It takes two round trips to get back to the start. If one round trip takes 2 milliseconds, a whole cycle takes 4 milliseconds. That is 250 cycles per second, or 250 Hz.

Three times that frequency also fits. In one trip the wave goes through one and a half cycles, so it still changes sign. Twice the frequency goes through one whole cycle and comes back the wrong way. This helps explain why low clarinet notes have such strong odd harmonics. The shape of the bore matters. A reed on a widening bore can give a very different balance.

## Three different times

The tube sets the pitch. The tongue shapes the start of each note. The lungs set the length of the phrase. You can play several notes on one breath. You can also keep one key down long enough to need a second breath.

In the [instrument lab](../dev/commands.md#the-instrument-lab), choose Clarinet and hold a key. Try Breath at 25%, 50% and 110%, then go back to 50%. The reed can start and stop even though the key stays down. Now try the [tongue scene](../../crates/kudelma-lab/scenes/clarinet-tongue.scene). Compare the short dips between the first four notes with the longer gap in the last note.

The [clarinet study](../research/2026-12-28-clarinets.md) gives the sources and compares the model with recordings.
