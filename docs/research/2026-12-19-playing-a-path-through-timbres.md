# Playing a path through timbres

Research proposal, 2026-12-19. No live control or patch format is agreed here.

A player likes the start of one violin stroke and the settled sound of
another. Could they sketch a way between them, try it on a held note,
then call it back from a foot switch? The musical goal is to keep playing
the same string while the hand moves. A recording of the hand movement
would be editable like other automation.

## What we can already hear

The [offline sound map](../dev/acoustic-review.md#explore-the-sound-map)
plays one pre-rendered example at a time. Switch between measured sound
and the actual controls used to produce it. Two different hand positions
may land at almost the same sound coordinates. A recording has no known
position on the control surface. The diagnostic makes no attempt to play
a path, infer a missing technique or produce a new instrument.

The conceptual starting point is Gerard Roma, Anna Xambó, Owen Green and
Pierre Alexandre Tremblay (2021),
[A General Framework for Visualization of Sound Collections in Musical Interfaces](https://doi.org/10.3390/app112411926).
Sections 3.5 to 3.7 separate the choice of coordinates, placement and
lookup. In [section 6.3](https://mdpi-res.com/d_attachment/applsci/applsci-11-11926/article_deploy/applsci-11-11926-v2.pdf#page=18)
a trajectory selects nearby items in a recorded collection. The question
for LoomDSP is how to perform a continuous gesture on a running model.
There would be no collection of external recordings in the synthesizer.

## A small experiment for a musician

1. **Find a sound.** Render an original phrase offline with one instrument,
   a stated register and a modest grid of safe controls. Let the player
   hear each setting in context. Label what changes, for example bow weight
   and distance from the bridge. Keep the two visible control values even
   when a sound-based view is open.
2. **Make a gesture.** Start in control coordinates. Choose anchors,
   times in beats and a duration. Draw a path or enter the same ordered
   anchors in a keyboard-accessible list. Let the player audition a point,
   move it by small steps, change the transition time, undo and stop.
   A screen reader should announce the position, units and any boundary.
3. **Play one note through it.** A MIDI button or foot switch could start,
   hold or stop the gesture. A continuous controller could move through it.
   Keep note-on and retrigger separate from movement. On a bow, listen for
   the existing string motion and body decay through a change in contact.
   On a marimba, choose mallet hardness for the next strike. Moving the
   hand after a hit must not strike the bar again or erase its tail.
4. **Keep the performance.** Store the timed controls and their units,
   instrument and mapping version. Let the player edit and replay them
   without the picture or analysis data. Make manual takeover explicit
   and return smoothly to hand control. Changing a map later must not
   silently change the music.

## Where a map can mislead

A straight line in two measurements says little about the route a hand
can take. A violin with more scratch and one with stronger harmonics
can have the same high-band share. A held stroke and a fresh attack
have different initial conditions. Pitch, touch, mic and the choice of
windows can all change the apparent neighbourhood. Distance on a screen
also depends on the scale of each axis.

Start with named axes and listen to intermediate settings. Only connect
points inside a verified playable region of the same model and technique.
Leave holes where a stable path is unknown. A control limit may depend on
other controls. A different string, mallet type, instrument family or
articulation may require an explicit choice at a note boundary. Do not
interpolate identifiers. Later nonlinear projections would need tests of
which neighbours survive, how the layout changes with new data and whether
a safe way back to actual controls exists. An attractive cluster does not
supply that inverse.

## How to decide whether to build it

- Compare a hand-played gesture, a few explicit automation points and
  the proposed path using the same notes, timing and gain. Randomise the
  order, hide labels and ask players separately what they can distinguish,
  what they prefer and whether they could play it again. Repeat on unheard
  pitches and velocities. Try a held note and deliberate retriggers.
- Keep measurement, layout, path validation and storage off the audio
  thread. Bound the number and rate of events. Preallocate the playback
  state, smooth continuous controls in sample time and define ordering at
  simultaneous gates. No searching a collection, allocation, locks, I/O
  or hidden lookahead in playback. Check identical seeded renders at block
  sizes 1, 77 and 512, test supported rates, rapid recall and cancellation,
  then measure worst-case cost with sections and ringing tails. Use the
  [physical instrument constraints](../design/physical-instruments.md#limits).
- Apply [ADR-0018](../adr/0018-clean-room-module-development.md) and
  [ADR-0087](../adr/0087-build-from-published-methods-free-of-known-patents.md).
  The article provides questions to investigate.
  Design independently and document each proposed method, source and year.
  Review newer or uncertain methods and combinations, including inverse
  mapping and gesture playback, before adoption. Record what was checked
  and refer unresolved concerns to Brylie and qualified review. Independent
  work and publication dates do not settle patent rights.
