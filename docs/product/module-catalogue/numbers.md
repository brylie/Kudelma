# Numbers

Part of the [module catalogue](../module-catalogue.md), which says how to read an entry and how to change one.

Patterns from the counting numbers and the primes.

| ID | Type | What it does | Traits | Phase | Req. | Status |
|---|---|---|---|---|---|---|
| MT-NUM-01 | Zeta curve | A phase moves along the critical line of the zeta function. The output is the height of the curve, with a trigger at each nontrivial zero. It needs stored zeros and stored values of the curve between them. A second use, finding tunings from the curve's peaks, rests on a claim that is still to be checked. | | M3 | New | Idea |
| MT-NUM-02 | Prime staircase | A staircase that steps at every prime, beside the smooth curve made by adding waves one at a time. | | M3 | New | Idea |
| MT-NUM-03 | Prime steps | A counter that fires on prime-numbered steps and gives the gap since the last one as a value. A mode gives, for each even number, how many ways it is a sum of two primes. | | M3 | New | Idea |
| MT-NUM-04 | Factors | Each count plays one voice for every prime that divides it, so primes play alone. | | M3 | New | Idea |
| MT-NUM-05 | Prime sieve (abstraction) | A stack of clock dividers, one per prime. A step is a prime if it is one of the dividers' own primes, or if no divider hits it and it lies above 1 and below the square of the next prime that has no divider. At that square the rule first goes wrong, and step 1 is not a prime. Made from Clock divide (MT-CLOCK-03) and Logic (MT-LOGIC-02). | | M3 | New | Idea |
