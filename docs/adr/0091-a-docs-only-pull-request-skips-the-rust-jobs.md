# ADR-0091: A pull request that changes only docs skips the Rust jobs

- **Status:** Accepted
- **Date:** 2026-12-16
- **Refines:** [ADR-0051](0051-the-local-check-tests-only-what-a-change-can-reach.md): its last consequence, that CI runs every test before a merge, no longer holds for a pull request that changes only docs.
- **Specification:** [Test runs on a shared machine](../dev/test-runs.md#docs-only-pull-requests-in-ci)

## Context

CI builds and tests the whole workspace for every pull request. About one merge in nine changes only docs, and nothing that the Rust jobs do can come out differently for it. Such a pull request still waits as long as any other, and takes runners from the others.

Constraints: a change that a test can notice must be tested before it merges, and the required check, CI success, must still report on every pull request.

## Options considered

1. **Run everything.** Always right. The wait stays.
2. **`paths-ignore` on the workflow.** Simple, but then the required check never reports, and the pull request cannot merge. The list would also be a second copy of the one in `scripts/test_run.py`.
3. **A first job that decides, from the list the local check uses.** The Rust jobs depend on it, and CI success accepts a skipped job only when that job passed and said so.
4. **Select crates in CI too, as the local check does.** Saves more, but each coverage run would then measure another set of code, so the minimum would mean something else each time.

## Decision

Option 3. Only a pull request can skip the jobs, and only when every file it changes is on a short list of docs and none is a file that a test reads. A file the list does not know runs everything. A push to `main`, the weekly run, and a run by hand always run every job.

## Consequences

- A pull request that changes only docs waits for Lint and policy alone.
- Every test still runs on every commit of `main`, so a file wrongly taken for docs shows there, right after the merge and not before it.
- A test that reads a docs file needs that file in the run-everything list. A test of the script looks for such paths in the crates' source, and cannot see a path that is built from parts.
