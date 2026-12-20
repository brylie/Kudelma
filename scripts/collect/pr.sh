#!/bin/sh
# Collector: the pull request itself, as JSON for the title and footprint
# policies (policy/title.rego, policy/footprint.rego,
# docs/dev/quality-harness.md). It reads environment variables, never the
# network, so CI passes what GitHub sent, and a person can try a title:
#
#   PR_TITLE='fix(app): keep focus' sh scripts/collect/pr.sh
#
# PR_TITLE    the title (required; with none, the output is {})
# PR_BODY     the description, for a `BREAKING CHANGE:` footer
# PR_BASE     the branch it merges into (default main)
# PR_LABELS   its labels, one per line
#
# Output:
#   {"pr": {"title": "...", "body": "...", "base": "main", "labels": ["docs"]}}
set -eu

if [ -z "${PR_TITLE:-}" ]; then
    echo '{}'
    exit 0
fi
# The text goes to jq as data (--arg), never into a command or a filter.
jq -n --arg title "$PR_TITLE" --arg body "${PR_BODY:-}" --arg base "${PR_BASE:-main}" \
    --arg labels "${PR_LABELS:-}" \
    '{pr: {title: $title, body: $body, base: $base, labels: ($labels | split("\n") | map(select(. != "")))}}'
