# ADR-0092: A patch file names a choice, and never gives its place in the list

- **Status:** Accepted
- **Date:** 2026-12-17
- **Refines:** [ADR-0008](0008-patch-format-ron.md) (the patch format) and [ADR-0075](0075-one-set-of-rules-for-module-ids-categories-and-names.md), which left the values a patch file saves to a later decision.
- **Specification:** [Port and parameter text](../design/port-and-parameter-text.md#choices-go-by-name)

## Context

A parameter with named choices, such as an LFO's Shape, is a whole number in the engine. A patch file wrote that number, which is the choice's place in the list. So a list could only ever grow at its end: a new choice in the middle, or a better order, made every saved patch mean something else, with no error. The [module audit](../research/2026-12-06-module-audit.md) ranked this first of its findings (A-01), and the bowed strings met it as soon as their techniques were put in an order a player expects.

A place in a list also says nothing to a person who reads the file or compares two versions of it.

## Options considered

1. **Keep the number, and fix the order of every list for good.** Nothing to build. Every list then keeps its first order, good or bad, and a list that breaks the rule does it silently.
2. **Write a separate, hidden key for each choice.** A choice could then be shown under a new name with no effect on files. It adds a second name to every choice of every module, which no player sees and which can drift from the one shown.
3. **Write the name the player sees.** One name, already in the descriptor. A file reads as the module looks. Showing another name breaks the files that use the old one.

## Decision

Option 3. A patch file writes each choice as its name in quotes, everywhere a file holds a parameter's value: on a module, on the tile of a sub-patch that exposes it, and in what a slot keeps. A toggle is a choice of "Off" and "On". The engine still plays a number.

- A name the list does not have stops the patch from loading, and the message says which module, parameter, and choices are meant. A wrong choice is never guessed.
- A number on a parameter with choices is refused in the same way.
- Two choices of one list never have the same name. The registry checks it.

## Consequences

- A list can be put in another order, and a choice can be added anywhere, and every patch still means what it meant.
- A choice that is renamed or removed stops old patches from loading. That is allowed before the first release. From then on, a renamed choice needs a migration, or the old name kept as one that files may still use.
- Patches saved before this decision do not load. `scripts/name_choices.py` rewrites them, with the lists as they were.
- Control ranges, a sub-patch's spread, modulation depths, and MIDI ranges stay numbers, because they are spans and not choices. A range on a parameter with choices therefore still goes by the order of its list.
