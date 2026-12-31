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

Put a second wave in the tube coming the other way. When two crests meet, the pressure rises. The two pushes on the air are in opposite directions. They can cancel even when the pressure is high. This is why a change in the balance of pressure and flow can change the [colour of the note](../research/2026-12-29-moving-wind-harmonics.md#clarinets).

## Three different times

The tube sets the pitch. The tongue shapes the start of each note. The lungs set the length of the phrase. You can play several notes on one breath. You can also keep one key down long enough to need a second breath.

In a patch, add [Clarinet](../design/wind-instruments.md#clarinet-and-bass-clarinet). Give it Pitch, Gate and Velocity from the keyboard. Send Out to the speakers and Breath to a Scope. Hold a low note and watch the line climb. Play it harder and the line climbs faster. Each time the player takes a breath, Turn sends a trigger. To let two players breathe together, send one slow rising ramp to both Lungs inputs. Keep their gates high and listen for the pause in the last tenth of the ramp.

Try a different timing. Leave the clarinet on Turns and connect its Breath output to a second player's Lungs. The second player breathes in while the clarinet spends the last tenth of its air. When the clarinet runs out, its Breath returns to zero. The second player can now sound while the clarinet takes a breath.

In the [instrument lab](../dev/commands.md#the-instrument-lab), choose Clarinet and hold a key. Try Pressure at 25%, 50% and 110%, then go back to 50%. The reed can start and stop even though the key stays down. Now try the [tongue scene](../../crates/kudelma-lab/scenes/clarinet-tongue.scene). Compare the short dips between the first four notes with the longer gap in the last note.

Try the [four players](../../crates/kudelma-lab/scenes/clarinet-players.scene). Two start together on one pitch. Each has a slightly different stream of air. Let the same scene play twice. You get the same two players back. Change the seed to hear a different pair. Near the end of the scene four players hold a chord. The louder one runs out of air first.

Hold a low note on the tuba. Listen for two changes in its level. The player eases off after the first push. Within that slow fall, the air still quivers. Try the same key with Air supply set to Endless. The slow fall goes away. The [held notes study](../research/2026-12-29-held-wind-notes.md) shows how to measure the two changes separately.

The [clarinet study](../research/2026-12-28-clarinets.md) gives the sources and compares the model with recordings.

## What changes on a held note

Play the [trumpet](../../crates/kudelma-lab/scenes/trumpet.scene) and stop at the two middle Cs. Listen first for the volume of each note, then for the moment when its edge comes through. The body and the edge can grow at different speeds.

A note contains many vibrations. The fifth harmonic of middle C runs at about 1,308 Hz. The ninth is near 2,355 Hz. Each meets a wave coming back down the tube. When a crest meets another crest they add. When it meets a trough they partly cancel. The two harmonics can meet the returning wave at different points in their cycles. A small change at the lips can bring one forward while the other recedes.

To see this, compare each harmonic with the whole sound at the same instant. If you turn the volume knob both levels move by the same amount in decibels. Their difference holds still. When that difference moves, the tone itself is changing. The [wind study](../research/2026-12-29-moving-wind-harmonics.md) gives a way to check it.

### Can two harmonics move separately?

Try the [six long clarinet notes](../../crates/kudelma-lab/scenes/clarinet-holds.scene). At eight seconds the bass clarinet plays E2 again with more air. Wait until the start has passed. Follow the sound near 412 Hz, then the sound near 577 Hz. They are the fifth and seventh harmonics of the same low E.

Imagine a filter that lifts one by 2 dB every time it lifts the other by 1 dB. The colour changes, yet the two traces would look the same on different scales. Try comparing moments when the whole note is equally loud. Does the fifth still tell you how strong the seventh will be? The [clarinet study](../research/2026-12-30-held-clarinets.md) shows how to check this even when the level keeps changing.

### When brightness pulls the pitch

Compare the two clarinets in [nine swells](../../crates/kudelma-lab/scenes/wind-swells.scene). The B flat starts at 15 seconds and the bass at 20. Both players keep the key down. Listen as the note grows quieter and the edge fades. Then follow the edge as it comes back.

A filter can change when a crest reaches your ear. A fixed delay leaves the time between crests alone. If the delay grows, each crest arrives a little later than the last one did. They are farther apart and the pitch falls. A shrinking delay can pull it sharp.

On the bass clarinet the filter that brings up the high harmonics can do this as the player blows harder. An [all-pass filter](phasing-and-flanging.md#3-phasing-a-copy-turned-by-all-pass-stages) can move the crests without favouring one harmonic over another. In the [bass study](../research/2026-12-29-breath-and-harmonics.md#keep-the-bottom-of-the-swell-in-tune) the two filters work together to keep the first harmonic in time while the others gain and lose strength.

## What the air can do

Try one key in the [instrument lab](../dev/commands.md#the-instrument-lab). Hold a C and raise the breath. The shape of the air that rings explains three different answers.

### An open pipe

The lips send a thin jet of air across a hole. When the jet moves, a little more air goes inside the flute or outside it. A wave returns up the pipe and moves the jet again. The jet takes time to cross the hole. Send it across faster and it can keep up with a wave that repeats twice as fast. C jumps to the next C. This is called **overblowing**.

Listen to the two low Cs from 14 seconds in the [flute scene](../../crates/kudelma-lab/scenes/flute.scene). On the second C the player pulses the air about five times a second. The pitch moves a little. Each pulse brings out more of the higher harmonics too. This change of colour is part of flute **vibrato**. Try the two high As that follow. How much does their colour change?

At 25 seconds the player holds low C and changes the aim of the jet. When the edge cuts the jet down the middle, each half of a cycle is much like the other with the flow reversed. This leaves little of the even harmonics. Aim to one side and the two halves differ. Listen for the sound one octave above the low C as it comes forward and fades again.

Try a strong low C with Vibrato at zero. Listen for the G that rings an octave and a fifth above the C. That is the third harmonic. A small change in where the jet meets the edge can let the G grow while the C an octave above the note fades. Even a player trying to hold still can change the mix in this way.

Think of air crossing the edge in a narrow stream or a wider one. In the wider stream, some air arrives a little earlier and some a little later. Over that time the low C has barely changed. A high harmonic can already have turned back. Part of it cancels out. Listen for the upper ring changing while the body holds steady. Some air misses the edge and you hear it as a faint hiss.

On a recorder the windway aims the jet for you. The thumb can leave a small leak in the pipe. This makes the lower note harder to keep going. Try it without changing the breath.

### A closed foot

Each pipe of a pan flute has a closed foot. Air moves freely at the rim, but it must stop at the foot. The lowest wave that fits is a quarter of a wave long. The next one that fits takes three quarters. The pipe can jump to three times the frequency. From C that gives the G above the next C. Tip the rim away and the note bends down.

Try a low B with a little more air. Before the pipe jumps you can hear a higher ring. As the jet catches the rim it feeds more energy into the fifth and seventh harmonics.

The player can keep the rim still and pulse the breath. As more of the air enters the pipe, the note grows louder and the pitch moves a little. Try the last two Gs in the [pan flute scene](../../crates/kudelma-lab/scenes/pan-flute.scene). The first has a little unsteady air. On the second the player adds a regular pulse. This is breath vibrato.

### An air pocket

Imagine air in the holes moving like a light piston. Air inside the ocarina gives a little and pushes back like a spring. The two together have one strong rate of vibration. This is a **Helmholtz resonance**. It also makes an empty bottle sing when you blow across its mouth.

More open area lets that air move faster. Partly closing a hole lowers the pitch. Moving a finger in and out gives a gentle dip on each turn. Pushing more air through the windway can raise the pitch, without the jump the flute makes.

Listen through the middle of a note too. A steady finger can leave a little movement in the volume as the stream of air catches more or less of the edge. That is different from the hiss of air escaping at the mouth. The [air jet study](../research/2026-12-28-air-jets.md) measures both.

Try the [last two Cs on the ocarina](../../crates/kudelma-lab/scenes/ocarina.scene), at 22 and 26 seconds. Both have the same key strength and almost the same average level. On the first, the stream wanders and more air escapes. On the second the player holds it steady. Try lowering Wind noise on the first C. Can you still hear the changes in volume?

## A cone and a pair of reeds

Imagine a cone so long and narrow that you can play it like a pipe. Its first standing wave fits half a wavelength between the point and the wide end. Cut off the point to put in the reed. The piece you cut away matters. The smaller its share of the whole length, the shorter the pressure pulse can be. A short pulse carries many high harmonics. The widest end and the open finger holes decide how much of each reaches the room.

On an oboe, two blades of cane move towards one another. On a saxophone, one blade moves towards the mouthpiece. Both instruments open out like a cone. Yet rolling an oboe reed between the lips changes how the blades meet. On a saxophone the lower lip can cushion the blade, giving the softer, airier note called **subtone**. Try the same low E twice in the [alto saxophone scene](../../crates/kudelma-lab/scenes/alto-sax.scene).

The bassoon has a curved tube called the **bocal** between its two blades and the main bore. Pull it out a little. You add the same length to every note. An extra centimetre is a bigger share of a short tube than of a long one. The high notes drop more in pitch. The [bassoon scene](../../crates/kudelma-lab/scenes/bassoon.scene) also shows how a short puff through a vent can help a note start in its upper register.

The Armenian duduk also has two blades. Its bore is a cylinder. On a soft low note, nearly all the energy goes into the first harmonic. Cover a hole slowly and you can hear pitches between two keys. In a pair of duduks one player often holds a continuous note, the *dam*, while the other moves around it. Try the [two players](../../crates/kudelma-lab/scenes/duduk.scene) from nine seconds in.

Hold a note on [Tenor Saxophone](../modules/core.acoustic.tenor-sax.md) or play the [tenor scene](../../crates/kudelma-lab/scenes/tenor-sax.scene). Leave Jaw vibrato at zero. Listen for changes in the bright edge of the note as the lower sound carries on. A reed can open quickly and close more slowly. Changing the shape of one pulse changes the mix of harmonics, even if the next pulse arrives right on time. The air in the player's mouth also has resonances. The tongue moves them across the [higher harmonics](../research/2026-12-29-moving-wind-harmonics.md#saxophones).

The [reed study](../research/2026-12-28-cones-and-reeds.md) compares their sounds with recordings and gives the sources.

## Lips and a bell

Try buzzing your lips. The air pushes them apart. They come back together and cut off the flow. Put a long tube in front of them. A wave travels to the bell and a part of it comes back. With the right timing it helps the next puff. That is why a bugle can pick out several notes on one length of tube. Move between two of them without tonguing again. This is a **lip slur**.

A low C on the [tuba](../../crates/kudelma-lab/scenes/tuba.scene) repeats about 65 times a second. Slur down to **pedal C** and the puffs come half as often. Very little of the sound at 33 Hz makes it out of the bell. The other harmonics still repeat together about 33 times a second. Listen for that low note at the start of the scene and again in the slur after 15 seconds.

### How the edge catches up

Try the [slow swell](../../crates/kudelma-lab/scenes/trumpet-swell.scene). Then hold middle C on [Trumpet](../modules/core.acoustic.trumpet.md). Set Breath length to Endless. Lower Pressure to 40%, then bring it back to 60% with the key still down. Listen for the upper ring as the note grows.

The lip takes a little time to build up a vibration. As the opening widens, the air can flow freely for more of each cycle. The short interruption as the lips meet becomes sharper. A sharper pulse can set higher harmonics ringing. The wave also changes as it travels towards the bell. The crest gains a little on the part ahead of it. Both changes can happen again in the middle of a note.

On middle C, the fourth harmonic lies near 1,047 Hz and the sixth near 1,570 Hz. A strong resonance lies between them. When it moves up a little, the sixth comes closer to its peak and the fourth moves further away. That can change the colour of the note even as the pitch stays steady.

Try a much smaller change in the [pressure scene](../../crates/kudelma-lab/scenes/trumpet-pressure.scene). On that strong note the sixteenth harmonic moves about four times as far in decibels as the second in step with the pressure. The [trumpet study](../research/2026-12-29-trumpet-pressure.md) shows how to measure it.

### The same breath on different instruments

Try [nine swells](../../crates/kudelma-lab/scenes/wind-swells.scene). Each player holds one key for just over four seconds. The pressure rises, falls and rises again. Listen for which part of the sound comes back first.

The horn starts on G3. As the player brings the sound back up, the lowest harmonic falls about 3 dB and the sixth gains about 10 dB. At five seconds the trombone starts on F3. On the same rise the second harmonic stays nearly level. The thirteenth, near 2,270 Hz, gains about 8 dB. Listen for the bright edge returning without a second tongue stroke.

At twenty seconds try the bass clarinet. The third harmonic gives the note much of its weight. The ninth can take another tenth of a second to catch up. On the tenor saxophone at 35 seconds, listen for the third harmonic to come closer to the second, then fall back. The [breath study](../research/2026-12-29-breath-and-harmonics.md) follows these changes on the same keys.

### Why put a slide on a trumpet?

A valve sends air through an extra loop. The first valve on a [trumpet](../../crates/kudelma-lab/scenes/trumpet.scene) adds enough pipe to lower a note by a whole tone. Try it when the third valve is already down. The extra pipe is now a smaller share of the total. The note comes out sharp. The player pulls out a slide on the third valve to make up the difference. Compare the notes at 16.7 and 18.6 seconds.

A tuba player has another way to do it. From C, the fourth valve gives G below. Add the first valve to get close to F. Take the first valve out and press a longer fifth valve in its place to bring the F into tune. Try it on [Tuba](../modules/core.acoustic.tuba.md) or listen from ten seconds into the [tuba scene](../../crates/kudelma-lab/scenes/tuba.scene).

On the [trombone](../../crates/kudelma-lab/scenes/trombone.scene) the player can reach every pitch along the slide. Pull out a centimetre and both sides of the U get a centimetre longer. Press the trigger for a longer tube. Each centimetre now changes the pitch by less.

Try middle C once gently and once with a strong puff. Listen for how much stronger the high ring is beside the low sound on the second note. Part of that change happens as the wave travels. On the way down the long tube, a high pressure crest can catch up with the start of the wave. The steeper front carries more high harmonics. The [trombone study](../research/2026-12-29-moving-wind-harmonics.md#what-changes-in-the-long-slide) shows how the lab estimates the difference.

### A hand in the bell

The bell lets some of the wave out and sends the rest back towards the lips. Put a hand in the [French horn](../../crates/kudelma-lab/scenes/horn.scene) and the wave comes back differently. Cupping the hand lowers the pitch of a given resonance. Near the end of the movement a narrow gap lets through a bright buzz. Listen from 13 seconds in. Try the hand and the lip slur separately, then together.

The [brass study](../research/2026-12-28-lips-and-bells.md) compares the four instruments with recordings and gives the sources.
