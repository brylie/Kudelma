# Size and complexity, at two levels (docs/dev/quality-harness.md).
#
# Input: the sizes collector (scripts/collect/sizes.sh).
# Data: limits.sizes (.config/harness/limits.yaml) and size_baseline
# (.config/harness/size-baseline.json).
#
# - deny: a file the change touches is worse than its baseline, or, with no
#   baseline entry, over a `fail` level. With a diff in the input, only the
#   diff's files are judged: a file the change does not touch, grown on main,
#   is a warning, so it never fails someone else's pull request. For functions the baseline holds a file's excess: the
#   sum, over its functions, of how far each goes over `fail`. So a second
#   long function in a file fails even when the file already has a longer one.
# - warn: a file, or a function in it, is over a `warn` level. Never fails.
package sizes

limits := data.limits.sizes

baseline := data.size_baseline

measures := {
	"fn_lines": {"field": "lines", "unit": "lines"},
	"fn_depth": {"field": "depth", "unit": "levels deep"},
}

why := {
	"file_lines": "A large file is hard to find your way in and to review.",
	"fn_lines": "A long function is hard to review and to change.",
	"fn_depth": "Deeply nested code is hard to follow.",
}

fix := {
	"file_lines": "Move a part with a job of its own into a module of its own.",
	"fn_lines": "Split it by responsibility: each part a step with a name that says what it does. Do not make helpers that exist only to pass this check.",
	"fn_depth": "Return early, use `let ... else`, or move an inner loop or match that has a job of its own into its own function.",
}

never := "Never edit the baseline to pass. If the increase is right, stop and say why in the pull request: only a person raises a baseline."

# The files the levels apply to: not generated, not excluded.
counted contains path if {
	some path, file in input.sizes.files
	not file.generated
	not excluded(path)
}

excluded(path) if {
	some pattern in limits.exclude
	glob.match(pattern, ["/"], path)
}

# How far a file's functions go over `level`, added up.
excess(file, field, level) := sum([d |
	some f in file.fns
	d := f[field] - level
	d > 0
])

# The functions over `level`, longest or deepest first, as text.
over(file, measure, level) := concat("; ", [text |
	m := measures[measure]
	ranked := sort([[0 - f[m.field], f.line, f.name] |
		some f in file.fns
		f[m.field] > level
	])
	some r in ranked
	text := sprintf("`%s` (line %d): %d %s", [r[2], r[1], 0 - r[0], m.unit])
])

allowed_lines(path) := object.get(object.get(baseline, "file_lines", {}), path, limits.file_lines.fail)

allowed_excess(measure, path) := object.get(object.get(baseline, measure, {}), path, 0)

# Every counted file worse than its baseline, as path and message.
worse contains [path, msg] if {
	some path in counted
	file := input.sizes.files[path]
	file.lines > allowed_lines(path)
	msg := sprintf("%s: %d lines, more than %d. Why: %s How to fix: %s %s", [
		path, file.lines, allowed_lines(path), why.file_lines, fix.file_lines, never,
	])
}

worse contains [path, msg] if {
	some path in counted
	some measure, m in measures
	file := input.sizes.files[path]
	level := limits[measure].fail
	now := excess(file, m.field, level)
	now > allowed_excess(measure, path)
	msg := sprintf("%s: %s over %d adds up to %d, more than %d. Over it: %s. Why: %s How to fix: %s %s", [
		path, measure, level, now, allowed_excess(measure, path), over(file, measure, level),
		why[measure], fix[measure], never,
	])
}

deny contains msg if {
	some [path, msg] in worse
	in_scope(path)
}

warn contains sprintf("%s This branch does not change the file, so it does not fail here; the pull request that grew it should have.", [msg]) if {
	some [path, msg] in worse
	not in_scope(path)
}

# Warnings are for the files a change touches: with a diff in the input,
# only its files; without one (the edit hook), every file in the input.
in_scope(path) if not input.diff

in_scope(path) if {
	some file in input.diff.files
	file.path == path
}

warn contains msg if {
	some path in counted
	in_scope(path)
	file := input.sizes.files[path]
	file.lines > limits.file_lines.warn
	msg := sprintf("%s: %d lines, over the warning level of %d. %s %s", [
		path, file.lines, limits.file_lines.warn, why.file_lines, fix.file_lines,
	])
}

warn contains msg if {
	some path in counted
	in_scope(path)
	some measure, m in measures
	file := input.sizes.files[path]
	level := limits[measure].warn
	some f in file.fns
	f[m.field] > level
	msg := sprintf("%s: `%s` (line %d) is %d %s, over the warning level of %d. %s %s", [
		path, f.name, f.line, f[m.field], m.unit, level, why[measure], fix[measure],
	])
}

# The baseline as it would be today, for `harness.sh init`: every counted
# file over a `fail` level.
init_baseline := {
	"file_lines": {path: n |
		some path in counted
		n := input.sizes.files[path].lines
		n > limits.file_lines.fail
	},
	"fn_lines": {path: n |
		some path in counted
		n := excess(input.sizes.files[path], "lines", limits.fn_lines.fail)
		n > 0
	},
	"fn_depth": {path: n |
		some path in counted
		n := excess(input.sizes.files[path], "depth", limits.fn_depth.fail)
		n > 0
	},
}

# The baseline tightened, for `harness.sh tighten`: each entry at the lower
# of its old and today's value, and dropped once it is back under the level.
# A file that is gone is dropped. It never adds an entry or raises one.
next_baseline := {measure: entries |
	some measure in ["file_lines", "fn_lines", "fn_depth"]
	entries := {path: n |
		some path, old in object.get(baseline, measure, {})
		now := object.get(init_baseline[measure], path, 0)
		n := min([old, now])
		n > 0
	}
}

# How many counted files are under each `warn` level, for the schedule in
# limits.yaml (`mise run ratchet-report`).
report := {measure: sprintf("%d of %d files (%d%%) under warn %d; fail %d, target %d", [
	under, total, round((100 * under) / max([total, 1])),
	limits[measure].warn, limits[measure].fail, limits[measure].target,
]) |
	some measure in ["file_lines", "fn_lines", "fn_depth"]
	total := count(counted)
	under := count({path | some path in counted; not over_warn(measure, input.sizes.files[path])})
}

over_warn("file_lines", file) if file.lines > limits.file_lines.warn

over_warn(measure, file) if {
	some f in file.fns
	f[measures[measure].field] > limits[measure].warn
}
