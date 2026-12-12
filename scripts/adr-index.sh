#!/bin/sh
# Writes, or checks, the index table in docs/adr/README.md from the ADR files
# (docs/adr/README.md, Index). Each row takes the ADR's number and file name,
# the title from its first heading, and the value of its Status line. A
# bracket after a title, which says which part a later ADR replaced, is
# written by hand in the index and kept. Two pull requests that each add an
# ADR then fix a conflict in the table by running this again.
#
# Usage:
#   scripts/adr-index.sh fix     rewrite the table
#   scripts/adr-index.sh check   fail if the table is not what fix writes

set -eu

mode=${1:-check}
dir=docs/adr
index=$dir/README.md
start='<!-- adr-index start: written by scripts/adr-index.sh fix -->'
end='<!-- adr-index end -->'

if ! grep -qF "$start" "$index" || ! grep -qF "$end" "$index"; then
    echo "$index: the index markers are missing"
    exit 1
fi

table=$(mktemp)
trap 'rm -f "$table" "$table.new"' EXIT

{
    echo '| ADR | Title | Status |'
    echo '|---|---|---|'
    for file in "$dir"/[0-9][0-9][0-9][0-9]-*.md; do
        name=$(basename "$file")
        number=${name%%-*}
        if [ "$number" = 0000 ]; then
            echo "| [0000]($name) | Template | n/a |"
            continue
        fi
        title=$(sed -n '1s/^# ADR-[0-9]*: //p' "$file")
        status=$(sed -n 's/^- \*\*Status:\*\*[[:space:]]*//p' "$file" | sed 's/[[:space:]]*$//')
        # Keep a hand-written bracket from the current row, found by the
        # ADR's number, so it stays when the heading is corrected. It is the
        # last bracket of the old title and names a later ADR.
        old=$(grep "^| \[$number\](" "$index" | awk -F' [|] ' '{ print $2 }' || true)
        note=$(printf '%s\n' "$old" | sed -n 's/.*\( ([^()]*ADR-[0-9][0-9][0-9][0-9][^()]*)\)$/\1/p')
        case $title in
            *"$note") ;;
            *) title="$title$note" ;;
        esac
        echo "| [$number]($name) | $title | $status |"
    done
} > "$table"

awk -v start="$start" -v end="$end" -v table="$table" '
    $0 == start { print; while ((getline line < table) > 0) print line; skip = 1; next }
    $0 == end { skip = 0 }
    !skip { print }
' "$index" > "$table.new"

case $mode in
    fix)
        cp "$table.new" "$index"
        ;;
    check)
        if ! cmp -s "$table.new" "$index"; then
            echo "$index: the index is out of date. Run: sh scripts/adr-index.sh fix"
            diff "$index" "$table.new" || true
            exit 1
        fi
        echo "The ADR index is current."
        ;;
    *)
        echo "usage: $0 fix|check"
        exit 2
        ;;
esac
