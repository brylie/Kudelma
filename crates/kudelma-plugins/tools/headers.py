"""Prepare the exact MIT interface headers used by the native builds."""

import argparse
import hashlib
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

HOME = Path(__file__).resolve().parents[1]
INCLUDE = HOME / "target" / "interfaces"
# CLAP 1.2.11 and the pluginterfaces submodule of Steinberg's v3.8.1_build_84 SDK.
CLAP = ("free-audio/clap", "e0657772aac32bb40ab383d9bc2e342ee77aab6a")
VST3 = ("steinbergmedia/vst3_pluginterfaces", "4f547e8e102b47de4a8b8aaf343c73b700786372")


def files():
    """Only these public declarations belong on the compiler's include path."""
    for line in (HOME / "interfaces/sources.sha256").read_text().splitlines():
        digest, name = line.split("  ", 1)
        path = Path(name).relative_to("interfaces")
        if ".." in path.parts or path.suffix != ".h" or path.parts[0] not in ("clap", "pluginterfaces"):
            raise SystemExit(f"Unexpected interface path: {path}")
        yield path, digest


def fetch(temp, repo, revision):
    """Read selected Git objects without checking out or running upstream code."""
    folder = temp / repo.split("/")[-1]
    subprocess.run(["git", "init", "-q", "--bare", folder], check=True)
    subprocess.run(
        ["git", "fetch", "-q", "--no-tags", "--depth=1", f"https://github.com/{repo}.git", revision],
        check=True,
        cwd=folder,
    )

    def read(path):
        """Read a header or licence at the pinned revision."""
        return subprocess.check_output(["git", "show", f"{revision}:{Path(path).as_posix()}"], cwd=folder)

    return read


def check(path, data, expected):
    """Reject other SDK versions and changes to individual interfaces."""
    if hashlib.sha256(data).hexdigest() != expected:
        raise SystemExit(f"Incorrect SDK header: {path}. Run the header setup again.")


def check_paths(expected):
    """Reject stray headers and links before writing or compiling from the cache."""
    if INCLUDE.is_symlink():
        raise SystemExit(f"Unexpected link at {INCLUDE}")
    for path in INCLUDE.rglob("*"):
        if path.is_symlink() or (not path.is_dir() and path.relative_to(INCLUDE) not in expected):
            raise SystemExit(f"Unexpected file on the SDK include path: {path}")


def prepare(clap, vst3):
    """Verify both licences and all hashes before populating the local cache."""
    for name, original in [("CLAP", clap("LICENSE")), ("VST3", vst3("LICENSE.txt"))]:
        # Steinberg's copy ends in a blank line. The workspace keeps one final newline.
        notice = (HOME / "licenses" / f"{name}.txt").read_bytes()
        if notice != original.rstrip(b"\n") + b"\n":
            raise SystemExit(f"{name} licence differs from the checked-in notice.")
    verified = {}
    for path, digest in files():
        data = (
            clap(Path("include") / path)
            if path.parts[0] == "clap"
            else vst3(path.relative_to("pluginterfaces"))
        )
        check(path, data, digest)
        verified[path] = data
    check_paths(verified)
    for path, data in verified.items():
        dest = INCLUDE / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)
    print(f"Verified {len(verified)} interface headers in {INCLUDE}")


def verify():
    """Native builds stay offline and reject unexpected files on the include path."""
    expected = dict(files())
    check_paths(expected)
    for path, digest in expected.items():
        source = INCLUDE / path
        if not source.is_file():
            raise SystemExit(f"Missing {path}. Run 'mise run plugins-sdk' first.")
        check(path, source.read_bytes(), digest)
    return INCLUDE


def main():
    """Use local SDKs if provided. Network access always requires --fetch."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch", action="store_true", help="Fetch the two pinned official revisions")
    parser.add_argument("--clap-sdk", type=Path, help="Local free-audio/clap checkout")
    parser.add_argument("--vst3-sdk", type=Path, help="Local VST3 SDK with its pluginterfaces submodule")
    args = parser.parse_args()
    if args.fetch and not (args.clap_sdk or args.vst3_sdk):
        with TemporaryDirectory() as temp:
            prepare(fetch(Path(temp), *CLAP), fetch(Path(temp), *VST3))
    elif not args.fetch and args.clap_sdk and args.vst3_sdk:
        prepare(
            lambda p: (args.clap_sdk / p).read_bytes(),
            lambda p: (args.vst3_sdk / "pluginterfaces" / p).read_bytes(),
        )
    else:
        parser.error("Pass --fetch or both --clap-sdk and --vst3-sdk.")
    verify()


if __name__ == "__main__":
    main()
