# Pull request size (docs/dev/quality-harness.md).
#
# Input: the diff collector (scripts/collect/diff.sh) and, in a pull
# request, the pull request collector (scripts/collect/pr.sh).
# Data: limits.footprint (.config/harness/limits.yaml).
#
# Code lines are lines added plus lines deleted, without docs, generated
# files, reference renders, gallery text, and binaries. Files count the
# same paths.
#
# - warn: over `warn` lines or `warn_files` files; a pull request stacked on
#   another branch.
# - deny: over `fail` lines or `fail_files` files, unless the pull request
#   has the `override` label (a mechanical change, such as a rename). Only
#   in a pull request, where the labels are known: on a branch (the stop
#   hook), it is a warning.
package footprint

limits := data.limits.footprint

excluded(path) if {
	some pattern in limits.exclude
	glob.match(pattern, ["/"], path)
}

code_files := [file |
	some file in input.diff.files
	not file.binary
	not excluded(file.path)
]

code_lines := sum([n |
	some file in code_files
	n := file.added + file.deleted
])

file_count := count(code_files)

labels := object.get(object.get(input, "pr", {}), "labels", [])

overridden if limits.override in labels

why := "A pull request costs about the same CI however small it is, so one feature should be one pull request. But a very large one is slow to review and conflicts with every other branch (smaller-prs numbers, 2026-12-19: 298 merged pull requests, median 1,055 code lines)."

warn contains msg if {
	any_over(limits.warn, limits.warn_files)
	not denied
	msg := sprintf("This branch changes %d code lines in %d files, more than %d lines or %d files. Why: %s How to fix: check whether a part stands alone (a spec, a refactor, an unrelated fix) and can go first in its own pull request. If not, keep it one pull request.", [
		code_lines, file_count, limits.warn, limits.warn_files, why,
	])
}

warn contains msg if {
	base := input.pr.base
	base != "main"
	msg := sprintf("This pull request is based on `%s`, not main. Why: a stacked pull request has to be rebased after each squash merge below it, and stacks were the slowest pull requests to merge. How to fix: base it on main, and merge the slice below it first.", [base])
}

# Over the fail level in a pull request, with no override.
denied if {
	input.pr
	any_over(limits.fail, limits.fail_files)
	not overridden
}

deny contains msg if {
	denied
	msg := sprintf("This branch changes %d code lines in %d files, more than the limit of %d lines or %d files. Why: %s How to fix: split it into parts that each work on their own. For a mechanical change, such as a rename or moved patches, add the `%s` label and say why in the description.", [
		code_lines, file_count, limits.fail, limits.fail_files, why, limits.override,
	])
}

# Whether the change is over either limit. A limit of 0 is off.
any_over(lines, _) if {
	lines > 0
	code_lines > lines
}

any_over(_, files) if {
	files > 0
	file_count > files
}
