#!/bin/sh
# Writes, or checks, the summary of docs/product/module-catalogue.md, counted
# from the category files in docs/product/module-catalogue/ and from the
# Traits and Roles tables of the page. A type counts in the first phase its
# Phase cell names. Two pull requests that each add a type then fix a
# conflict in the summary by running this again.
#
# Usage:
#   scripts/catalogue-summary.sh fix     rewrite the summary
#   scripts/catalogue-summary.sh check   fail if the summary is not what fix writes

set -eu

mode=${1:-check}
page=docs/product/module-catalogue.md
dir=docs/product/module-catalogue
start='<!-- catalogue-summary start: written by `sh scripts/catalogue-summary.sh fix` -->'
end='<!-- catalogue-summary end -->'

if ! grep -qF "$start" "$page" || ! grep -qF "$end" "$page"; then
    echo "$page: the summary markers are missing"
    exit 1
fi

summary=$(mktemp)
trap 'rm -f "$summary" "$summary.new"' EXIT

# The type rows: | MT-... | Type | What | Traits | Phase | Req. | Status |
cat "$dir"/*.md | awk -F'|' '
    function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
    /^\| MT-/ {
        phase = trim($6); req = trim($7); status = trim($8)
        if (match(phase, /M[0-9]+([.][0-9]+)?/)) phase = substr(phase, RSTART, RLENGTH)
        types[phase]++; total++
        if (req == "New") { fresh[phase]++; new_total++ }
        if (status ~ /^Idea/) ideas++
    }
    END {
        print "| Phase | Types | Of which new (no requirement yet) |"
        print "|---|---|---|"
        n = 0
        for (p in types) order[++n] = p
        # Phases in number order, M0 first.
        for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++)
            if (substr(order[j], 2) + 0 < substr(order[i], 2) + 0) { t = order[i]; order[i] = order[j]; order[j] = t }
        for (i = 1; i <= n; i++) printf "| %s | %d | %d |\n", order[i], types[order[i]], fresh[order[i]] + 0
        printf "| **Total** | **%d** | **%d** |\n", total, new_total + 0
        printf "\n%d of the types are ideas.\n", ideas + 0
    }
' > "$summary"

# Traits, proposed traits, and roles, from the page.
traits=$(awk '/^## Traits/ { on = 1 } /^### Proposed traits/ { on = 0 } on && /^\| TR-/ { n++ } END { print n + 0 }' "$page")
proposed=$(awk '/^### Proposed traits/ { on = 1; next } /^## / { on = 0 } on && /^\| / && !/^\| Proposed trait/ && !/^\|---/ { n++ } END { print n + 0 }' "$page")
roles=$(awk '/^## Roles/ { on = 1; next } /^## / { on = 0 } on && /^\| / && !/^\| Role/ && !/^\|---/ { n++ } END { print n + 0 }' "$page")
echo "Plus $traits traits and $roles initial roles. The $proposed proposed traits are not counted." >> "$summary"

awk -v start="$start" -v end="$end" -v summary="$summary" '
    $0 == start { print; while ((getline line < summary) > 0) print line; skip = 1; next }
    $0 == end { skip = 0 }
    !skip { print }
' "$page" > "$summary.new"

case $mode in
    fix)
        cp "$summary.new" "$page"
        ;;
    check)
        if ! cmp -s "$summary.new" "$page"; then
            echo "$page: the summary is out of date. Run: sh scripts/catalogue-summary.sh fix"
            diff "$page" "$summary.new" || true
            exit 1
        fi
        echo "The catalogue summary is current."
        ;;
    *)
        echo "usage: $0 fix|check"
        exit 2
        ;;
esac
