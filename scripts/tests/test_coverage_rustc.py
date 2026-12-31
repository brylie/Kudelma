"""Tests of scripts/coverage_rustc.py, with `echo` in the place of rustc."""

import os
import subprocess
import sys
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "coverage_rustc.py"


def passed_on(plain, *arguments):
    """What the wrapper hands to rustc, with `plain` as the crates left out."""
    run = subprocess.run(
        [sys.executable, SCRIPT, "echo", *arguments],
        env={**os.environ, "KUDELMA_COVERAGE_PLAIN": plain},
        capture_output=True,
        text=True,
        check=True,
    )
    return run.stdout.strip()


class CoverageRustc(unittest.TestCase):
    def test_a_named_crate_is_built_without_coverage(self):
        for flag in (["-C", "instrument-coverage"], ["-Cinstrument-coverage"]):
            built = passed_on("one two", "--crate-name", "two", *flag, "-C", "opt-level=1", "src/lib.rs")
            self.assertEqual(built, "--crate-name two -C opt-level=1 src/lib.rs")

    def test_every_other_crate_keeps_its_arguments(self):
        arguments = ["--crate-name", "two_more", "-C", "instrument-coverage", "src/lib.rs"]
        for plain in ("", "one two"):
            self.assertEqual(passed_on(plain, *arguments), " ".join(arguments))

    def test_a_question_to_rustc_is_passed_on(self):
        self.assertEqual(passed_on("", "-vV"), "-vV")

    def test_a_variable_with_a_hyphen_reaches_rustc(self):
        run = subprocess.run(
            [sys.executable, SCRIPT, "env"],
            env={**os.environ, "CARGO_BIN_EXE_kudelma-app": "here"},
            capture_output=True,
            text=True,
            check=True,
        )
        self.assertIn("CARGO_BIN_EXE_kudelma-app=here", run.stdout.splitlines())


if __name__ == "__main__":
    unittest.main()
