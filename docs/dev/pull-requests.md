# How work becomes pull requests

This page says how to cut work into pull requests so that it costs the least rework, waiting, and CI. Smaller is not the goal in itself. Every pull request pays a fixed cost: CI runs on its pushes, one more CI run on `main` after it merges, and a review. Every merge of `main` into a branch, and every rebase after another pull request merges, is rework.

`main` is squash-only: each pull request lands as one commit.

## One pull request per feature

The rule is one pull request for one feature or fix, from a branch off `main`.

1. Branch from the latest `main`.
2. Ask for review at each step that is worth reading. The reviewer reads the branch in the shared repository (`git diff origin/main...<branch>`), so a review does not need a push or a pull request.
3. When the work is complete and `mise run check` passes, push and open the pull request as ready for review, not as a draft. CodeRabbit then reviews it while CI runs, and both take 15 to 30 minutes. Because the review followed the work, the last review is light.

A long feature that wants early comments from GitHub can open as a draft instead. CodeRabbit does not review drafts, so mark it ready once the work is complete and the check passes.

Keep the pull request to one feature. A fix or a refactor you find on the way, which the feature does not need, goes in its own pull request.

## The exception: independent slices

Split work into separate pull requests only when the parts do not depend on each other: each one branches from `main`, touches its own files, and can merge in any order. For example:

- A spec, an ADR, or an explainer that needs a decision before the code starts.
- A refactor that changes no behaviour and that other work will build on. Merge it first, then branch the feature from `main`.
- A fix found in passing, in files the feature does not touch.

If a part needs another part that has not merged, it is not independent. Keep it in the same pull request.

## Stacks: avoid them

A stack is a pull request whose base is another pull request's branch. With squash merges, a stack costs more than it saves. When the lower pull request merges, its commits reach `main` as one new commit, and the upper branch still holds the old ones. The upper pull request then needs a rebase, a new CI run, and often a conflict fix.

Do not open a pull request into a branch other than `main` either. Work merged into a side branch still has to reach `main` through one large pull request later.

If a stack cannot be avoided, keep it in one worktree and recover after the lower pull request (`A`, number `<A>`) merges. Run this from the upper branch (`B`):

```sh
old_a=$(gh pr view <A> --json headRefOid -q .headRefOid)   # A's last commit, kept by GitHub
git fetch origin
git rev-parse B origin/B          # both lines must show the same commit
git rebase --onto origin/main "$old_a"
git push --force-with-lease origin B
```

GitHub retargets B to `main` when it deletes branch A after the merge. If it did not, run `gh pr edit <B> --base main`. Do not amend or rebase A while B is on it; add new commits to A instead.

## Keeping a branch up to date

The required check does not ask for a branch to be up to date with `main`. CI on a pull request already tests the branch merged with `main` as it was at the push. So merge `main` into your branch only when:

- GitHub shows a conflict, or
- you need a change that has just merged.

Each merge of `main` is one more push, one more CI run, and one more diff for the reviewer to skip.

After a merge or a rebase, search the tree for left-over conflict markers before you push: `git grep -n '^<<<<<<< '`.

Never rebase or force-push `main`. Rebasing your own pull request branch and pushing with `--force-with-lease` is fine.

## Save CI runs

- Run `mise run check` before you push. A push that fails CI costs a full run.
- Open the pull request as ready for review once the local check passes, not as a draft. CodeRabbit and GitHub CI each take 15 to 30 minutes. Started together, they finish in the time of the slower one instead of both one after the other. Then the fixes from both go in one push, which saves a CI run.
- Push less often: a review does not need a push. Batch the fixes from one review round into one push.
- CI cancels a run on the same branch when a newer push arrives, so a quick second push wastes little. Do not rely on it as a habit.
- A push of work in progress that does not need CI can say `[skip ci]` in its last commit message. The required check then has no result, so the pull request cannot merge until a normal push runs CI again.

## Breaking changes

Each pull request lists its own breaking changes (see [project stage](../../AGENTS.md#project-stage-early-alpha)): what it changes, such as module IDs, port or parameter names, the patch format, or the Rust API, and the patches, tests, and reference renders it updates.
