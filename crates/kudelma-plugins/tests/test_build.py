"""Build selection and project identities need no installed SDK or compiler."""

import contextlib
import io
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

with patch.object(sys, "path", [str(Path(__file__).resolve().parents[1] / "tools"), *sys.path]):
    from tools import build


class BuildTests(unittest.TestCase):
    """Keep local builds independent of the published piano download."""

    def test_select_one_instrument_or_both(self):
        """The release command selects the existing instrument alone."""
        _, both = build.selection([])
        _, piano = build.selection(["--headless", "--only", "piano"])
        _, player = build.selection(["--test", "--only", "player"])
        self.assertEqual(piano + player, both)
        self.assertEqual([p.name for p in piano], ["Kudelma Pianos"])
        self.assertEqual([p.name for p in player], ["Kudelma Patch Player"])
        self.assertEqual(piano[0].features, [])
        self.assertIn("patch-player", player[0].features)

    def test_unsupported_builds_explain_what_to_use(self):
        """Neither case needs to run the platform compiler to give a useful error."""
        with patch.object(build.platform, "machine", return_value="unknown"):
            with self.assertRaisesRegex(SystemExit, "Apple Silicon"):
                build.configure_target(False)
        with patch.object(build.platform, "machine", return_value="AMD64"), patch.object(build, "WINDOWS", True):
            with self.assertRaisesRegex(SystemExit, "macOS or Linux"):
                build.configure_target(True)

    def test_metadata_keeps_the_same_project_ids(self):
        """Hosts look up the product by ID even after a version change."""
        with TemporaryDirectory() as folder:
            identities = {}
            for product in build.PRODUCTS:
                build.metadata(Path(folder), "1.2.3", product)
                data = json.loads((Path(folder) / "moduleinfo.json").read_text())
                entry, = data["Classes"]
                self.assertEqual((entry["Name"], entry["Version"]), (product.name, "1.2.3"))
                identities[product.identifier] = entry["CID"]
            self.assertEqual(identities, {
                "org.kudelma.pianos": "50A66A9F4E894F07BCAE178D6F1E7F7A",
                "org.kudelma.patch-player": "81365D2C53A64DA590D7CA037A13204F",
            })

    def test_module_info_needs_a_normal_build(self):
        """The SDK tool does not initialise the sanitizer runtime."""
        message = io.StringIO()
        with contextlib.redirect_stderr(message), self.assertRaises(SystemExit):
            build.selection(["--module-info", "tool", "--sanitize"])
        self.assertIn("Run --sanitize separately", message.getvalue())
