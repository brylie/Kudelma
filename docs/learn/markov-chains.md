# Markov chains

How a table of "what followed what" can play a melody that sounds like the one it learned from but never quite repeats, and why counting moves is all it takes to fill the table. For musicians and developers who are new to generative melody.

- **Kind:** explainer.
- **Used by:** [Generators specification](../design/generators.md#markov-mt-seq-10).
- **Code:** the module `loom.seq.markov` in [`crates/loom-modules/src/gate/markov.rs`](../../crates/loom-modules/src/gate/markov.rs), and the table `loom_dsp::markov::Chain` in [`crates/loom-dsp/src/markov.rs`](../../crates/loom-dsp/src/markov.rs).

## The idea

Play a short line: C, D, E, C, D, G, C. Now write down, for each note, which note came next:

| After | Came next |
|---|---|
| C | D, D |
| D | E, G |
| E | C |
| G | C |

To make a new line, start on C and look at its row. C was always followed by D, so play D. D was followed by E once and G once, so toss a coin. Say E. E was always followed by C. And so on.

The new line only ever makes moves the old line made, and it makes them about as often. So it keeps the character of the old line: its steps, its leaps, its home note. But the coin tosses send it a different way each time, so it never quite repeats.

This is a first-order Markov chain, named after Andrey Markov, who studied chains of chance events in 1906. "First order" means the next note depends only on the note now, not on the notes before it.

## Counting is learning

The table needs chances: after D, how likely is E? The simplest answer is to count. If D was followed by E three times and by G once, then E gets 3 out of 4 and G gets 1 out of 4. T. W. Anderson and L. A. Goodman showed in 1957 that this ratio is the best estimate from what was heard ("Statistical Inference about Markov Chains", *Annals of Mathematical Statistics* 28).

So learning is adding one to a count each time a note follows another. The more you play, the closer the chances come to your habits.

## Picking a note

To pick from a row, line up its moves one after another, each as long as its count: E takes 3 places and G takes 1. Pick a place at random, with every place equally likely. E is under 3 of the 4 places, so it comes up 3 times in 4. Randomness that is the same every time the patch opens comes from a seed ([repeatable randomness](repeatable-randomness.md)).

## What the table cannot do

- **It has no memory past one note.** A phrase that rises for four notes and then falls can turn round after any note, because each move only knows the note before it. Longer phrases need a higher order, which looks at two or more notes back. Its table grows fast.
- **A note with no move out** has nothing to pick. Markov plays it again until a reset or a Clear.
- **It only knows notes it heard.** It never invents a note, so a line taught in a key stays in that key.

## In LoomDSP

The module **Markov** learns while **Learn** is on: each note on its `played` gate adds one move from the note before. It plays a pick on each step of the bar or a clock. What it learns is not saved yet: closing or reopening the patch, or Panic, clears it. Open the example `markov-learner.ron` to hear it learn from the built-in Changing melody.

C. Ames surveys the use of Markov chains for melody in "The Markov Process as a Compositional Model: A Survey and Tutorial" (*Leonardo* 22, 1989).
