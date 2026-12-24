# Changes to the rules themselves (docs/dev/quality-harness.md).
#
# Input: the diff collector (scripts/collect/diff.sh) and the protected
# collector (scripts/collect/protected.sh).
# Data: limits.protected (.config/harness/limits.yaml).
#
# Agents cannot edit these files (`permissions.deny` in
# .claude/settings.json), but a shell command still can, so CI flags every
# change for a person to see. These are warnings, not failures: a person
# changes the rules on purpose, and the warning shows where to look.
#
# A baseline that rises is flagged; one that only falls is the ratchet
# working, and passes quietly.
package protected

protected(path) if {
	some pattern in data.limits.protected
	glob.match(pattern, ["/"], path)
}

baseline_file(path) if glob.match(".config/harness/*-baseline.json", ["/"], path)

why := "These files hold the rules. Weakening a rule makes a failing check pass without fixing anything."

warn contains msg if {
	some file in input.diff.files
	protected(file.path)
	not baseline_file(file.path)
	msg := sprintf("%s is a protected file, and this branch changes it. Why: %s How to fix: an agent leaves it alone and stops to ask. A person reviews this change on purpose.", [
		file.path, why,
	])
}

warn contains msg if {
	some path in input.protected.lint_changes
	msg := sprintf("%s: this branch changes lint levels. Why: %s How to fix: an agent fixes the code instead. A person reviews this change on purpose.", [
		path, why,
	])
}

# Every number in a baseline as (name, key, value), one level or two deep.
entries(tree) := {[name, key, value] |
	some name, value in tree
	is_number(value)
	key := ""
} | {[name, key, value] |
	some name, inner in tree
	is_object(inner)
	some key, value in inner
}

warn contains msg if {
	some file, change in input.protected.baselines
	change.old == {}
	msg := sprintf("%s is a new baseline. Why: it records today's numbers as the line no change may cross. How to fix: nothing, if a person ran `scripts/harness.sh init` on purpose. An agent never writes one.", [file])
}

warn contains msg if {
	some file, change in input.protected.baselines
	change.old != {}
	some [name, key, value] in entries(change.new)
	old := object.get(object.get(change.old, name, {}), key, object.get(change.old, name, 0))
	not raised_ok(old, value)
	msg := sprintf("%s RAISED: %s %s went from %v to %v. Why: a baseline only falls; raising it lets worse code in. How to fix: an agent changes the code instead. A person raises a baseline on purpose, as a waiver.", [
		file, name, key, old, value,
	])
}

raised_ok(old, value) if {
	is_number(old)
	value <= old
}
