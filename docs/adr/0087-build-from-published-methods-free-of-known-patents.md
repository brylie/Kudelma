# ADR-0087: Build from published methods that are free of known patents

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related requirements:** NFR-OSS-01
- **Related decisions:** [ADR-0006](0006-dependency-and-licence-policy.md) (dependencies and licences), [ADR-0018](0018-clean-room-module-development.md) (clean room), [ADR-0035](0035-pure-dsp-algorithms-in-loom-dsp.md) (algorithms cite their sources)
- **Evidence:** [Physical modelling of acoustic instruments](../research/2026-12-15-physical-modelling.md#data-and-rights)

## Context

LoomDSP is a gift: anyone may use it, change it, and build plugins and music with it. A gift should not bring its users a legal problem they cannot see.

ADR-0018 keeps other people's code, text, and designs out of LoomDSP. That covers copyright. It does not cover patents. A patent protects a method, so independent work can still infringe it, and a published paper may describe a patented method.

This matters more now. Modelled instruments draw on decades of research, some of it patented, and recent work is the most likely to be under a live patent.

A patent usually lasts about 20 years from its filing date. So a method that was published long ago is usually free, though a later patent can cover an improvement to it.

## Options considered

1. **Clean room only, as today.** No extra work. It leaves the patent risk unseen.
2. **Only methods older than 20 years.** Simple and safest. It shuts out recent open research for good, even where nobody claims a patent.
3. **Older methods first, with a check for newer ones.** Most work needs only a date and a source. A newer method costs a check.
4. **A full patent search for every algorithm.** The most certain. The project cannot afford it, and even a full search proves nothing.

## Decision

Option 3. **LoomDSP is an independent implementation of published methods, with sources cited, and it avoids methods known to be under a live patent.**

1. **Name the method.** The specification or code documentation of an algorithm names the published method, its source, and the year it was published.
2. **Prefer a method published more than 20 years ago.** If an older method sounds good and runs well, use it, even where a newer one is more exact. The ear decides.
3. **A newer method needs a check before it merges.** The specification says what was looked for and what was found. Brylie decides. Where doubt remains, someone qualified in patents is asked, or an older method is used.
4. **A method known to be under a live patent is not built,** unless its owner has given a licence that everyone who uses LoomDSP also receives.
5. **A concern stops the work.** Anyone who learns of a patent that may cover something in LoomDSP says so, and the part does not ship until it is settled.

The rule holds for new algorithms, and for existing ones when they change. It asks for no audit of everything already built.

Brylie asked for this rule on 2026-12-15.

## Consequences

- **Less hidden risk for everyone who builds on LoomDSP.**
- **Some recent methods wait or stay out,** such as newer models of gongs, friction, and buzzing bridges.
- **Specifications gain a line** with the method, source, and year.
- **Honest limits.** This is a working practice, not legal advice and not a guarantee. A method's age lowers the risk and does not remove it. Patents differ between countries.
