# ADR-0083: Send and receive are cables resolved when the graph compiles

- **Status:** Accepted
- **Date:** 2026-12-13
- **Related requirements:** FR-LIB-30, FR-GRAPH-02. Catalogue: MT-ROUTE-05.
- **Builds on:** [ADR-0002](0002-graph-execution-and-feedback.md) (the graph compiles into a schedule; loops break with a one-sample delay), [ADR-0014](0014-modulation-without-cables.md) (every hidden link is easy to find)
- **Related decisions:** [ADR-0032](0032-module-data-in-typed-slots.md) (data slots), [ADR-0043](0043-unpatched-means-normalled.md) (normals)
- **Specification:** [routing.md, Send and receive](../design/routing.md#send-and-receive-mt-route-05)

## Context

MT-ROUTE-05 asks to pass a signal by name, without a cable. One clock or one bus then reaches many far places without a web of cables, which live players asked for (UC2, UC3).

A link you cannot see makes a patch harder to read. ADR-0014 weighed the same risk for modulation and made "every hidden link is easy to find" a hard requirement. So this decision is about where a named link lives, and how it stays visible.

Two facts about the code shape the answer:

- The control thread compiles the graph into a schedule, and the audio thread only runs it (ADR-0002). The order of modules, loop breaks, cable fades, stereo widths, and voice counts all come from the cables the compiler sees.
- A live edit between two modules goes straight to the controller's graph and its compiler. The patch flattener runs when a patch loads, and when an edit touches a sub-patch port. So a link resolved only by the flattener would miss a Receive added in the app, or a Send renamed there.

## Options considered

1. **Do not build it.** No hidden routing at all. But no fan-out by name either.
2. **A named link the flattener turns into cables.** Right when a patch loads, wrong after a live edit, for the reason above.
3. **A named link the compiler turns into cables.** Send and Receive stay ordinary modules in the graph. The control thread resolves each link when the graph compiles.
4. **A run-time bus.** A Send writes a shared buffer and a Receive reads it. A Receive that runs before its Send reads the last block, so the sound depends on the buffer size. ADR-0002 rejects that. Ordering them correctly is option 3 with an extra copy.
5. **A folded cable on the canvas.** A real cable drawn as two labelled stubs. Nothing is hidden, but it is a canvas feature, and fan-out still needs a cable per destination.

## Decision

Option 3.

1. **Two modules.** `loom.route.send` has one input, `in`, and no outputs. `loom.route.receive` has no inputs and one output, `out`. Each has a `name`, a Text data slot. Both are ordinary modules in the graph, so they have a tile, an inspector, undo, and a saved place in the patch, like any module.
2. **The compiler resolves the link.** Before the control thread compiles a graph, it makes a wired copy of it. In that copy, each cable out of a Receive starts at the output that feeds its Send's `in`, and so does each assignment whose source is a Receive. The Send and the Receive keep no cables in the copy. The compiler, the stereo and voice inference, and the cable fades see only that copy. The audio thread never knows a link was there.
3. **One level.** A Receive matches the Send of the same name on the same level of the patch: the top level, one sub-patch, or one copy of a stack. A link never crosses a sub-patch boundary, as ADR-0014 rules for assignments. To cross, use the sub-patch's ports.
4. **An unmatched Receive plays its normal.** With no Send of its name on its level, or a Send with nothing at its `in`, the Receive runs and outputs 0, and says so. A chain of links (a Receive into a Send) is followed. A loop of links carries nothing.
5. **One Send per name.** Where two Sends on one level share a name, as a hand-edited file can make, the one with the lowest id is the Send, and the other says so on its tile.
6. **Every link is shown.** Both tiles show the name. The Receive's tile and hover text name its Send or say that it has none. The Send's tile counts its Receives. A screen reader hears the same words.

## Consequences

- **No engine code.** Scheduling, loop breaks, the 5 ms fade on a changed source (live patching, rule 9), stereo widths, voices, determinism, and block-size invariance all follow from cables. A new Receive, a renamed Send, and a deleted Send are cable changes, and fade as one.
- **A loop through a link is a real loop.** The compiler breaks it as any loop.
- **A cost per commit, only with links.** The wired copy is made only when the graph holds a Receive, on the control thread.
- **Each module knows its level.** A graph node gains a scope: the instances it is inside. Loading a patch and every commit in the app set it from the patch's own paths, so the compiler matches names on one level only.
- **A new data kind is shared.** The name is a Text slot, LoomDSP's one text kind. Text is a label, never parsed or run ([ADR-0086](0086-no-module-evaluates-typed-formulas-or-code.md)).
- **Renaming follows.** Renaming a Send renames the Receives that matched it, in the same undo step, so a rename never breaks a link.

## Prior art

Many modular environments pass a signal by name between a pair of objects, and many hardware mixers have send and return buses. LoomDSP takes only the idea of a named pair. The rules above come from ADR-0002 and ADR-0014.

Agreed by the navigator on 2026-12-13, who chose option 3 after the flattener's limits came to light.
