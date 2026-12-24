#!/bin/sh
# Replay the typed-names migration (ADR-0080) onto another base.
#
# Usage:
#   sh scripts/typed-refs/replay.sh FROM_BASE MIGRATED GUARDED ONTO DIR
#
#   FROM_BASE  the commit the migration was made on
#   MIGRATED   the migration's first commit: the API, the script's output,
#              and the hand fixes
#   GUARDED    the second commit: the Clippy list and the ast-grep rules
#   ONTO       the base to replay onto, for example origin/main
#   DIR        an empty scratch folder; the script makes two worktrees there
#
# The migration has four parts. Only two are kept as files:
#   1. The API: the files `api-files.txt` lists, copied whole from MIGRATED.
#   2. The script's output: `typed_refs.py --apply`, then `cargo fmt`.
#   3. The hand fixes: everything else in MIGRATED. They are not kept as a
#      patch file, because one would go stale. The script makes the patch
#      again, as the difference between parts 1 and 2 replayed on FROM_BASE
#      and MIGRATED itself.
#   4. The guards: the difference between MIGRATED and GUARDED.
#
# On ONTO it copies the API, runs the script, then applies the hand patch
# and the guards with a three-way merge. It leaves a conflict for you to
# resolve, and changes no branch. Then build, run Clippy and
# `mise run names`, and convert what ONTO brought that is still a string.
#
# For a plain merge of main into the branch, you do not need this: run
# `typed_refs.py --apply` after the merge to type what main brought.

set -eu

if [ "$#" -ne 5 ]; then
    sed -n '2,13p' "$0"
    exit 2
fi
from_base=$1
migrated=$(git rev-parse "$2")
guarded=$(git rev-parse "$3")
onto=$4
dir=$5
list=scripts/typed-refs/api-files.txt

# Copy the API files from MIGRATED and run the script, in the current folder.
api_and_script() {
    git show "$migrated:$list" | xargs git checkout "$migrated" --
    mise trust --quiet
    # The script exits 1 when it leaves calls for the hand fixes.
    python3 scripts/typed-refs/typed_refs.py --apply >/dev/null || true
    mise exec -- cargo fmt --all
}

mkdir -p "$dir"
dir=$(cd "$dir" && pwd)

git worktree add --detach "$dir/from" "$from_base"
(
    cd "$dir/from"
    api_and_script
    git add -A
    git diff --binary "$(git write-tree)" "$migrated" >"$dir/hand.patch"
)

git worktree add --detach "$dir/onto" "$onto"
(
    cd "$dir/onto"
    api_and_script
    git add -A
    git apply --3way "$dir/hand.patch"
    git diff --binary "$migrated" "$guarded" | git apply --3way
)

echo "Replayed onto $onto in $dir/onto. The hand patch is $dir/hand.patch."
