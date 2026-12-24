# Tests for policy/sizes.rego: each rule with a passing and a failing case.
package sizes_test

import data.sizes

fixture_limits := {
	"file_lines": {"warn": 100, "fail": 200, "target": 50},
	"fn_lines": {"warn": 20, "fail": 40, "target": 10},
	"fn_depth": {"warn": 3, "fail": 5, "target": 2},
	"exclude": ["crates/a/src/skip.rs"],
}

empty := {"file_lines": {}, "fn_lines": {}, "fn_depth": {}}

file(lines, fns) := {"lines": lines, "generated": false, "fns": fns}

fn(name, lines, depth) := {"name": name, "line": 1, "lines": lines, "depth": depth}

input_of(files) := {"sizes": {"files": files}}

deny_for(files, baseline) := r if {
	r := sizes.deny with input as input_of(files)
		with data.limits.sizes as fixture_limits
		with data.size_baseline as baseline
}

warn_for(files) := r if {
	r := sizes.warn with input as input_of(files)
		with data.limits.sizes as fixture_limits
		with data.size_baseline as empty
}

test_small_file_passes if {
	count(deny_for({"crates/a/src/lib.rs": file(10, [fn("f", 5, 1)])}, empty)) == 0
}

test_new_file_over_fail_is_denied if {
	count(deny_for({"crates/a/src/lib.rs": file(201, [])}, empty)) == 1
}

test_old_file_may_stay_at_its_baseline if {
	baseline := object.union(empty, {"file_lines": {"crates/a/src/lib.rs": 300}})
	count(deny_for({"crates/a/src/lib.rs": file(300, [])}, baseline)) == 0
}

test_old_file_may_not_grow if {
	baseline := object.union(empty, {"file_lines": {"crates/a/src/lib.rs": 300}})
	some msg in deny_for({"crates/a/src/lib.rs": file(301, [])}, baseline)
	contains(msg, "301 lines, more than 300")
	contains(msg, "How to fix")
}

test_long_function_is_denied if {
	some msg in deny_for({"crates/a/src/lib.rs": file(50, [fn("long", 41, 1)])}, empty)
	contains(msg, "`long` (line 1): 41 lines")
}

test_second_long_function_in_a_file_is_denied if {
	baseline := object.union(empty, {"fn_lines": {"crates/a/src/lib.rs": 10}})
	count(deny_for({"crates/a/src/lib.rs": file(99, [fn("old", 50, 1)])}, baseline)) == 0
	count(deny_for({"crates/a/src/lib.rs": file(99, [fn("old", 50, 1), fn("new", 45, 1)])}, baseline)) == 1
}

test_deep_function_is_denied if {
	some msg in deny_for({"crates/a/src/lib.rs": file(50, [fn("deep", 10, 6)])}, empty)
	contains(msg, "6 levels deep")
}

test_excluded_and_generated_files_are_not_counted if {
	generated := {"lines": 999, "generated": true, "fns": [fn("made", 900, 9)]}
	count(deny_for({"crates/a/src/skip.rs": file(999, []), "crates/a/src/made.rs": generated}, empty)) == 0
}

test_warns_over_the_warn_level_only if {
	count(warn_for({"crates/a/src/lib.rs": file(100, [fn("f", 20, 3)])})) == 0
	count(warn_for({"crates/a/src/lib.rs": file(101, [fn("f", 21, 4)])})) == 3
}

# A file grown on main that this branch does not touch only warns.
test_untouched_file_over_its_baseline_only_warns if {
	baseline := object.union(empty, {"file_lines": {"crates/a/src/lib.rs": 300}})
	change := {"sizes": {"files": {"crates/a/src/lib.rs": file(301, [])}}, "diff": {"files": [{"path": "crates/a/src/b.rs"}]}}
	count(sizes.deny) == 0 with input as change
		with data.limits.sizes as fixture_limits
		with data.size_baseline as baseline
	some msg in sizes.warn with input as change
		with data.limits.sizes as fixture_limits
		with data.size_baseline as baseline
	contains(msg, "301 lines, more than 300")
	contains(msg, "does not change the file")
}

# The same file fails when the branch changes it.
test_touched_file_over_its_baseline_is_denied if {
	baseline := object.union(empty, {"file_lines": {"crates/a/src/lib.rs": 300}})
	change := {"sizes": {"files": {"crates/a/src/lib.rs": file(301, [])}}, "diff": {"files": [{"path": "crates/a/src/lib.rs"}]}}
	count(sizes.deny) == 1 with input as change
		with data.limits.sizes as fixture_limits
		with data.size_baseline as baseline
}

test_warns_only_for_files_in_the_diff if {
	files := {"crates/a/src/lib.rs": file(101, []), "crates/a/src/b.rs": file(101, [])}
	result := sizes.warn with input as {"sizes": {"files": files}, "diff": {"files": [{"path": "crates/a/src/b.rs"}]}}
		with data.limits.sizes as fixture_limits
		with data.size_baseline as empty
	count(result) == 1
}

test_next_baseline_falls_and_never_rises if {
	baseline := {"file_lines": {"crates/a/src/lib.rs": 300, "crates/a/src/gone.rs": 400}, "fn_lines": {}, "fn_depth": {}}
	files := {"crates/a/src/lib.rs": file(250, []), "crates/a/src/new.rs": file(500, [])}
	next := sizes.next_baseline with input as input_of(files)
		with data.limits.sizes as fixture_limits
		with data.size_baseline as baseline
	next.file_lines == {"crates/a/src/lib.rs": 250}
}
