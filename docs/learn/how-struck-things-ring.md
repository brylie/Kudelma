# How struck things ring

Why a bar, a bell, and a drum sound so different, though one idea describes all three. [Bars](../modules/core.acoustic.bars.md), [Bells](../modules/core.acoustic.bells.md), [Tom](../modules/core.acoustic.tom.md), and each hit of [Shaker](../modules/core.acoustic.shaker.md) are built on it.

## A struck thing has modes

Strike a bar and let it ring. It does not bend in any way it likes. It swings in a few shapes, and each shape has one frequency of its own. Such a shape is a **mode**. The sound is the sum of the modes, and each is a plain sine that dies away.

So a module needs three numbers for each mode: how high it is, how loud it starts, and how long it rings. That is **modal synthesis**. There is no recording in it, only a short table for each instrument.

## The ratios tell what it is

A string's modes are nearly 1, 2, 3, 4 times the lowest. The ear joins them into one note. Other things are not so tidy:

- **A plain bar** has modes at about 1, 2.76, and 5.40. The ear hears them as a clang. The maker of a marimba cuts an arch under each bar until the second mode is at 4, two octaves up, and then it sounds like a note.
- **A round skin** has modes at about 1, 1.59, 2.14, and 2.30. That is why most drums have no clear pitch. In a timpani the air in the kettle moves some of them to nearly 1, 1.5, and 2 times the strongest one, and a note appears.
- **A tubular bell** has no mode at the note we hear. The ear finds it from three higher ones that are nearly 2, 3, and 4 times it.

## Where you hit it

Every mode has places that stand still. Hit a bar there, and that mode gets nothing. In the middle of a bar, every second mode stands still, so the sound is rounder. At its end all of them move, so the sound is bright. A skin hit in the middle wakes only the round modes, and near the rim it wakes many. That is the **Position** control.

## What you hit it with

A mallet touches the bar for a short time, perhaps a thousandth of a second. A mode that swings many times while the mallet is still there gets pushed both ways, and the pushes cancel. So a soft mallet, which stays longer, wakes only the low modes. A hard one is off at once and wakes the high ones too. A faster strike is also a shorter one. That is why a loud note is brighter, and why **Hardness** and **Velocity** both change the colour.

## When the air joins in

On [Hand Chimes](../modules/core.acoustic.hand-chimes.md) a clapper hits a fork. The air in a tube takes a few swings to build up a strong note. Try middle C and listen for the low tone swelling after the tap. A [Balafon](../modules/core.acoustic.balafon.md) has gourds below its wooden keys. The air in each gourd reinforces the note. A thin membrane can buzz along with it.

On [Tubular Glockenspiel](../modules/core.acoustic.tubular-glockenspiel.md) the mallet strikes the tube itself. The metal bends like a bar, so where you strike it changes the sound.

## Pairs that beat

No bell is perfectly round. So a mode is really two, a little apart, and they drift in and out of step. You hear a slow swell, the beat. That is the **Beats** control.

## A skin that falls in pitch

A hard blow pulls a skin tighter for a moment, and a tighter skin is higher. As the swing dies, the pitch falls back. A soft stroke hardly stretches it. That is the **Pitch drop** control.

## Shortening the whole stroke

A [snare](../modules/core.acoustic.snare.md) has two sounds. The stick sets the skin moving, and wires bounce against the lower head. Stopping the skin alone changes the balance. Turn down **Decay** to fade both sounds together. A short attack lets the stick through. A longer one softens it.

For [Hat](../modules/core.acoustic.hat.md), try a long decay. Open the plates for one hit and close them before the next beat. Contact between the plates takes energy out of the metal. This lets you stop the stroke with your foot or a cable while the envelope still has time to run.

## A hand on a bass drum

Strike a bass drum and wait. Its low note can carry on for several seconds. The higher sounds die away at different speeds. Many of the upper modes lie so close together that it is hard to pick out a single tone. Four bands of noise can stand for that part of the sound. Each gets its energy from the strike and fades on its own.

Try **Ring** at 3 for a long tail. While the drum rings, turn up **Damp**. A hand takes energy out of the skin. Lifting it again lets what is left ring on. Leave Damp halfway up for the next stroke. The lowest mode can barely move, so a shorter thump near twice its frequency stands out.

## A rising tone in a fading note

Play the high bell on [Agogô](../modules/core.acoustic.agogo.md) at a third of full **Velocity**. Listen for a high ringing tone that comes forward as the lower note fades. Two motions at the same frequency start by working against each other. One fades faster, so for a moment you hear more as the two cancel less. Play at full strength and compare.

The [wood and metal percussion specification](../design/drum.md#wood-and-metal-percussion) describes how the controls shape the stroke. The [percussion code](https://github.com/brylie/Kudelma/blob/main/crates/kudelma-dsp/src/percussion.rs) shows how the two motions combine.

## Where the stick lands

Try [Woodblock](../modules/core.acoustic.woodblock.md) with **Variation** at zero. The two strongest vibrations start in opposite directions. As one moves a little faster, they start to add together. Listen for a hollow swell just after contact. Move **Position** towards the edge. The stick now puts more energy into the high, short tones.

On [Claves](../modules/core.acoustic.claves.md) the contact itself makes a short noise. Listen for it around the clear note. The stick and the wood underneath pick out broad bands of that noise. They fade while the narrower ringing tones are still sounding. Try both pairs with the same rhythm.

On [Cowbell](../modules/core.acoustic.cowbell.md), hold **Mute** up before a hit. The low tones hardly start and you hear the bright tap of the stick. Raise Mute after a hit instead. The hand takes energy out of the ringing bell. Lifting the hand again leaves only the energy still in the bell.

## Many small hits

A maraca holds hundreds of seeds. Nobody needs to follow each one. Together they hold some energy, which the hand puts in and which dies away. Each hit comes at a random moment, and is as strong as the energy that is left. Each hit wakes the shell's few short modes. Many of them in a second make the rush that we hear.

## In Kudelma

The shared code is `ring::Ring`, where each mode is a point that turns round a circle and shrinks ([DSP algorithms](../design/dsp-algorithms.md)). To hear bare modes with knobs for each, try the [Resonant Body](../modules/core.acoustic.resonant-body.md).

## Further reading

- T. D. Rossing, "Acoustics of percussion instruments: Recent progress", *Acoustical Science and Technology* 22(3), 2001.
- T. D. Rossing, J. Yoo, and A. Morrison, "Acoustics of percussion instruments: An update", *Acoustical Science and Technology* 25(6), 2004.
- H. Fletcher and I. G. Bassett, "Some experiments with the bass drum", *Journal of the Acoustical Society of America* 64(6), 1978.
- X. Serra and J. O. Smith, [Spectral Modeling Synthesis](https://mtg.upf.edu/node/251), *Computer Music Journal* 14(4), 1990.
