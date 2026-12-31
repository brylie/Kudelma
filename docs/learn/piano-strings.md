# Why a piano note changes as it rings

Play [the same short chord three times](../../crates/kudelma-lab/scenes/piano-pedals.scene) in the [instrument lab](../design/instrument-lab.md#playing). Listen just after the fingers lift. First the bass stops quickly. The second time a trace of it stays. The third time it can keep ringing for seconds. All three blows have the same strength.

## What one key sets moving

The lowest note of the chord is A2, 110 Hz. One string can bend as a whole, in halves, in thirds and in many shorter sections. Each of these patterns is called a **mode**. Each has a frequency and a rate at which it loses energy. The sound at a mode's frequency is a **partial**.

Real piano wire resists bending. It takes more force to make short bends. This pushes the high partials sharp. Compare the first motions of A2, before allowing for other wires.

| Mode | Perfectly flexible string | Grand in the lab | Upright in the lab |
| --- | ---: | ---: | ---: |
| 1 | 110 Hz | 110 Hz | 110 Hz |
| 4 | 440 Hz | 440.35 Hz | 440.52 Hz |
| 7 | 770 Hz | 771.96 Hz | 772.93 Hz |

The model uses a stiffness number $B$ for each key. If the lowest partial is $f_1$, partial $n$ has frequency

$$f_n = n f_1 \sqrt{\frac{1+B n^2}{1+B}}.$$

The denominator keeps A2 at 110 Hz for either piano. The shorter scale of the upright has a larger $B$ here. [The hammer and string calculations](../../crates/kudelma-lab/src/piano/hammer.rs) use 0.000106 for this grand key and 0.000159 for this upright key. These are choices for these two instruments.

## Why a fast blow sounds brighter

A hammer presses felt against the wire. The more the felt compresses, the harder it gets to push it further. A fast hammer compresses it more and bounces away sooner. A long push averages over the fastest back and forth motions. A short one can set those modes moving more strongly. Raising the volume of a quiet note leaves this balance unchanged.

The contact point matters too. Try touching a skipping rope in the middle while two people turn it in two loops. The middle hardly moves. A hammer there would put little energy into that pattern. Where the hammer strikes a piano string, some patterns have a nearly still point, called a **node**. Those partials start weaker than their neighbours.

## Why one fade misses the sound

In the middle of a piano several strings share one key and one wooden bridge. When they pull together, they move the bridge and the soundboard easily. The sound comes out strongly and that motion loses energy quickly. When they pull against each other, less energy escapes. A quieter motion can outlast the first sound. A single wire can also vibrate in two directions.

Small differences in frequency change how the motions add. Two contributions at 440 and 440.5 Hz that start together oppose each other after one second and line up again after two. The other partials have their own timing. In a [spectrum](reading-a-spectrum.md), follow the second and third partials relative to the whole note. A single volume envelope cannot make one rise while the other falls.

## Bending a ringing note

The lab lets a player do something extra with a pitch wheel. Strike a key twice, then move the wheel. Both blows still contribute to the sound. The [strings](../../crates/kudelma-lab/src/piano/strings.rs) change speed together, each from its own pitch and position. Resetting them to the same starting point would cause a jump.

A digital recording needs more than two samples per cycle to tell a high tone from a lower one. As a partial approaches half the sample rate, the model fades it out. It keeps losing energy while it is out of earshot. Bringing the wheel back can reveal the rest of that vibration.

## Catching the tail with a pedal

The sustain pedal lifts felt dampers away from the strings. A key release still reaches the piano. At half travel the felt can brush the wire. Near a node it catches less of that mode. With the dampers clear, the moving bridge also makes other strings vibrate. This is called **sympathetic resonance**.

Try lifting a finger, waiting a moment and then pressing the pedal. The damper has already taken some energy away. The pedal can save what remains. Turning a volume control back up could bring back energy that the strings have already lost.

The soft pedal works at the start of the note. On the grand it moves the action sideways. In a group of three wires the hammer can miss one and the felt can touch at a less worn spot. On the upright the hammer starts closer, with less room to gain speed. Try changing the soft pedal during a held note, then repeat the key.

## Go further

- [Two pianos](../../crates/kudelma-lab/scenes/two-pianos.scene) lets the two instruments take turns with the same three notes, then play together.
- [The piano measurements](../research/2027-01-01-pianos.md) give the sources, the differences from recorded instruments and the limits of these sketches.
- [ADR-0087](../adr/0087-build-from-published-methods-free-of-known-patents.md) explains why the lab starts from published methods.
