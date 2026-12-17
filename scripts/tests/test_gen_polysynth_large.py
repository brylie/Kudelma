"""Tests for scripts/gen-polysynth-large.py: the patch in the library is its output."""

import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("gen_polysynth_large", ROOT / "scripts" / "gen-polysynth-large.py")
gen = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gen)


class GenPolysynthLarge(unittest.TestCase):
    """The script and the file it writes."""

    def test_the_library_patch_is_the_scripts_output(self):
        """A change to one without the other fails here."""
        patch = ROOT / "patch-library" / "patches" / "polysynth-large.ron"
        self.assertEqual(gen.build().ron(), patch.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
