#!/usr/bin/env python3
"""Checks a release tag and works out what the release workflow needs from it.

The release workflow (.github/workflows/release.yml) runs it once, before
anything is built. The rules are in ADR-0097 and docs/design/releases.md.

Usage:
    python3 scripts/release_version.py TAG [--prerelease true|false]

With --prerelease, it also checks the release's "Set as a pre-release" box
against the tag: an rc must be a pre-release, and a final release must not.

It reads the version from Cargo.toml and the other tags from git, and prints
three lines that the workflow appends to $GITHUB_OUTPUT:

    version=0.1.0-rc.1      the tag without its "v", for file names
    prerelease=true         true when the tag has a label such as -rc.1
    notes_start=v0.1.0-rc.0 the tag the release notes start after, or empty

It exits with status 1, and says why, when the tag is not a release tag,
does not match Cargo.toml, or disagrees with the pre-release box. Before a
release, it also tells the maintainer which earlier tag to pick when GitHub
generates the notes (docs/dev/releasing.md).

Standard library only, so it runs on any runner with Python 3.
"""

import re
import subprocess
import sys
from pathlib import Path

# vMAJOR.MINOR.PATCH, with an optional dotted label: -alpha.N, -beta.N, -rc.N.
# Why dotted: SemVer compares "rc.10" after "rc.9", but "rc10" before "rc2".
TAG = re.compile(r"^v(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta|rc)\.(\d+))?$")

# Labels in the order SemVer sorts them (by text, which happens to be this).
LABELS = {"alpha": 0, "beta": 1, "rc": 2}


def parse(tag):
    """The tag's sort key, or None when it is not a release tag.

    A final release sorts after every pre-release of the same version, as
    SemVer says: 0.1.0-rc.2 < 0.1.0.
    """
    m = TAG.match(tag)
    if not m:
        return None
    core = tuple(int(x) for x in m.group(1, 2, 3))
    if m.group(4) is None:
        return core + (1, 0, 0)
    return core + (0, LABELS[m.group(4)], int(m.group(5)))


def is_prerelease(tag):
    """True when the tag carries a pre-release label."""
    return "-" in tag


def notes_start(tag, others):
    """The tag the release notes start after, or "" for the first release.

    A pre-release starts after the newest earlier tag of any kind, so rc.2
    lists what changed since rc.1. A final release starts after the newest
    earlier final release, so 0.2.0 lists everything since 0.1.0, rc changes
    included. Tags that are not release tags are ignored.
    """
    key = parse(tag)
    earlier = [t for t in others if t != tag and parse(t) is not None and parse(t) < key]
    if not is_prerelease(tag):
        earlier = [t for t in earlier if not is_prerelease(t)]
    if not earlier:
        return ""
    return max(earlier, key=parse)


def cargo_version(text):
    """The first `version = "..."` in Cargo.toml text: the workspace version."""
    m = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    return m.group(1) if m else None


def check(tag, cargo, others, marked_prerelease=None):
    """The output lines for a tag, or raises ValueError with the reason.

    `marked_prerelease` is the release's pre-release box, or None to skip
    that check. *Why check it:* an rc published without the box becomes the
    latest release, which the README's download link would then offer.
    """
    if parse(tag) is None:
        raise ValueError(
            f"{tag} is not a release tag. Use vMAJOR.MINOR.PATCH, "
            "optionally with -alpha.N, -beta.N, or -rc.N, such as v0.1.0-rc.1."
        )
    core = tag[1:].split("-", 1)[0]
    if core != cargo:
        raise ValueError(f"Tag {tag} does not match the Cargo.toml version {cargo}.")
    if marked_prerelease is not None and marked_prerelease != is_prerelease(tag):
        if is_prerelease(tag):
            raise ValueError(f"{tag} has a label, so its release must have \"Set as a pre-release\" ticked.")
        raise ValueError(f"{tag} has no label, so its release must not be marked as a pre-release.")
    return [
        f"version={tag[1:]}",
        f"prerelease={'true' if is_prerelease(tag) else 'false'}",
        f"notes_start={notes_start(tag, others)}",
    ]


def main(argv):
    """Reads Cargo.toml and the git tags, and prints the output lines."""
    marked = None
    if len(argv) == 4 and argv[2] == "--prerelease" and argv[3] in ("true", "false"):
        marked = argv[3] == "true"
    elif len(argv) != 2:
        print("usage: release_version.py TAG [--prerelease true|false]", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parent.parent
    cargo = cargo_version((root / "Cargo.toml").read_text())
    tags = subprocess.run(
        ["git", "tag", "--list", "v*"], cwd=root, check=True, capture_output=True, text=True
    ).stdout.split()
    try:
        lines = check(argv[1], cargo, tags, marked)
    except ValueError as e:
        print(f"release_version.py: {e}", file=sys.stderr)
        return 1
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
