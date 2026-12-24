#!/bin/sh
# Keeps the marked lists sorted (CONTRIBUTING.md, Lists Git can merge).
# A list between a `keep-sorted start` comment and a `keep-sorted end`
# comment stays in sorted order, one item per line, so two pull requests
# that add items insert them at different places and Git merges them.
#
# Usage:
#   scripts/keep-sorted.sh fix  [FILE...]   sort the blocks in place (the commit hook)
#   scripts/keep-sorted.sh lint [FILE...]   fail on an unsorted block (CI)
#
# With no files it checks every tracked file that holds a block. Build
# output and the vendored agent skills are not ours to sort.

set -eu

mode=${1:?usage: keep-sorted.sh fix|lint [FILE...]}
shift

if [ "$#" = 0 ]; then
    # The marker is split so this script does not match itself.
    marker="keep-sorted"" start"
    files=$(git grep -l -F "$marker" -- ':!.agents/skills/rust-skills' ':!**/target/**' ':!scripts/keep-sorted.sh' || true)
    [ -z "$files" ] && exit 0
    # shellcheck disable=SC2086
    set -- $files
fi

exec keep-sorted --mode "$mode" "$@"
