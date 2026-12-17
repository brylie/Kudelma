"""Tests for scripts/name_choices.py (ADR-0092): numbers on a list become names."""

import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))

import name_choices as nc  # noqa: E402

TABLE = {"loom.mod.lfo@1|shape": [0.0, ["Sine", "Triangle"]], "loom.io.audio-in@1|pair": [1.0, ["1 and 2", "3 and 4"]]}


def rewrite(path, text):
    """The rewritten text and the notes."""
    notes = []
    return nc.rewrite(path, text, TABLE, notes), notes


class NameChoices(unittest.TestCase):
    """A patch's text with its choices named."""

    def test_a_module_keeps_its_comments_and_numbers(self):
        """Only the numbers on a list change, and a second run changes nothing."""
        text = """Patch(version: 1, modules: [
            // Slow.
            PatchModule(id: 1, kind: "loom.mod.lfo@1", params: {"rate": 0.5, "shape": 1.0}),
            PatchModule(id: 2, kind: "loom.io.audio-in@1", params: {"pair": 2}),
        ])"""
        new, notes = rewrite("a.ron", text)
        self.assertEqual(new, text.replace('"shape": 1.0', '"shape": "Triangle"').replace('"pair": 2', '"pair": "3 and 4"'))
        self.assertEqual(notes, [])
        self.assertEqual(rewrite("a.ron", new)[0], new)

    def test_an_instance_is_followed_inside(self):
        """A tile's value is named by the list behind what it exposes."""
        text = """Patch(version: 1, subpatches: {"d": SubPatch(
            exposed: [Exposed(name: "Wave", module: 4, param: "shape"), Exposed(name: "Speed", module: 4, param: "rate")],
            modules: [PatchModule(id: 4, kind: "loom.mod.lfo@1")])},
            modules: [PatchModule(id: 1, kind: "loom.struct.subpatch@1", subpatch: Some("d"), params: {"Speed": 1.0, "Wave": 0.0})])"""
        self.assertEqual(rewrite("a.ron", text)[0], text.replace('"Wave": 0.0', '"Wave": "Sine"'))

    def test_a_number_past_the_list_is_listed(self):
        """A number that is no choice stays, and is said."""
        text = 'Patch(version: 1, modules: [PatchModule(id: 1, kind: "loom.mod.lfo@1", params: {"shape": 7.0})])'
        new, notes = rewrite("a.ron", text)
        self.assertEqual(new, text)
        self.assertEqual(len(notes), 1)


if __name__ == "__main__":
    unittest.main()
