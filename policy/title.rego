# The pull request title (docs/dev/quality-harness.md).
#
# Input: the pull request collector (scripts/collect/pr.sh).
# Data: limits.title (.config/harness/limits.yaml).
#
# Main is squash-only, so a pull request's title becomes the one commit on
# main. It follows Conventional Commits 1.0.0: `type(scope)!: summary`,
# where the scope and the `!` are optional. `!`, or a `BREAKING CHANGE:`
# footer in the description, marks a breaking change.
#
# - deny: a title that does not follow the form, or names an unknown type.
# - labels: the labels the title gives the pull request, which group the
#   release notes (.github/release.yml). CI sets them.
package title

limits := data.limits.title

form := `^([a-z]+)(\(([a-z0-9][a-z0-9-]*)\))?(!)?: (\S.*)$`

title := input.pr.title

parts := regex.find_all_string_submatch_n(form, title, 1)[0]

type := parts[1]

breaking if parts[4] == "!"

breaking if regex.match(`(?m)^BREAKING[ -]CHANGE: `, object.get(input.pr, "body", ""))

types := concat(", ", limits.types)

# A valid title built from this one: the words after any prefix it had.
summary := trim_space(regex.replace(title, `^[A-Za-z]+(\([^)]*\))?!?\s*[:-]\s*`, ""))

example := sprintf("%s: %s", [guess, summary])

guess := lower(regex.find_n(`^[A-Za-z]+`, title, 1)[0]) if {
	lower(regex.find_n(`^[A-Za-z]+`, title, 1)[0]) in limits.types
} else := "feat"

deny contains msg if {
	input.pr.title
	not regex.match(form, title)
	msg := sprintf("The title %q does not follow Conventional Commits: `type(scope): summary`. Why: the title becomes the commit on main, and the release notes group changes by its type. How to fix: write it as, for example, %q. Types: %s. The scope (a crate or area such as `dsp`, `app`, `patch`, `ui`) is optional. A `!` after the type or scope marks a breaking change.", [
		title, example, types,
	])
}

deny contains msg if {
	regex.match(form, title)
	not type in limits.types
	msg := sprintf("The title's type `%s` is not one of ours. Why: the release notes group changes by type, and an unknown type lands in none. How to fix: use one of %s, for example %q.", [
		type, types, example,
	])
}

# The labels this title gives the pull request.
labels contains label if {
	type in limits.types
	label := object.get(limits.labels, type, null)
	label != null
}

labels contains limits.breaking_label if {
	type in limits.types
	breaking
}

# The labels CI manages: it removes any of these the title no longer gives.
type_labels := {label | some label in limits.labels}

managed := type_labels | {limits.breaking_label}
