"""Exercise the SDK boundary offline, without modifying an installed SDK or the cache."""

import hashlib
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from tools import headers


class HeaderTests(unittest.TestCase):
    """Use a tiny interface fixture with the same two directory layouts as the SDKs."""

    def setUp(self):
        """Keep all writes inside a fresh test directory."""
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        home = Path(temp.name)
        self.include = home / "target/interfaces"
        paths = patch.multiple(headers, HOME=home, INCLUDE=self.include)
        paths.start()
        self.addCleanup(paths.stop)
        (home / "interfaces").mkdir()
        (home / "licenses").mkdir()
        for name in ("CLAP", "VST3"):
            (home / "licenses" / f"{name}.txt").write_bytes(b"notice\n")
        self.clap = {"LICENSE": b"notice\n", Path("include/clap/entry.h"): b"entry"}
        self.vst = {"LICENSE.txt": b"notice\n\n", Path("example.h"): b"example"}
        manifest = home / "interfaces/sources.sha256"
        manifest.write_text(
            f"{hashlib.sha256(b'entry').hexdigest()}  interfaces/clap/entry.h\n"
            f"{hashlib.sha256(b'example').hexdigest()}  interfaces/pluginterfaces/example.h\n"
        )

    def prepare(self):
        """Run the same setup as a local SDK checkout."""
        headers.prepare(self.clap.__getitem__, self.vst.__getitem__)

    def test_bad_second_sdk_cannot_partly_update_the_first(self):
        """Both licences and all hashes must agree before the first write."""
        self.vst["LICENSE.txt"] = b"different terms"
        with self.assertRaisesRegex(SystemExit, "licence"):
            self.prepare()
        self.vst["LICENSE.txt"] = b"notice\n"
        self.vst[Path("example.h")] = b"unexpected"
        with self.assertRaisesRegex(SystemExit, "Incorrect SDK"):
            self.prepare()
        self.assertFalse(self.include.exists())

    def test_the_build_rechecks_the_files(self):
        """A missing or altered interface must stop an offline build."""
        with self.assertRaisesRegex(SystemExit, "Missing"):
            headers.verify()
        self.prepare()
        self.assertEqual(headers.verify(), self.include)
        (self.include / "clap/entry.h").write_bytes(b"changed")
        with self.assertRaisesRegex(SystemExit, "Incorrect SDK"):
            headers.verify()
        self.prepare()
        (self.include / "extra.h").touch()
        with self.assertRaisesRegex(SystemExit, "Unexpected file"):
            headers.verify()

    def test_setup_rejects_a_link_before_writing(self):
        """A directory link must never redirect header setup."""
        self.include.mkdir(parents=True)
        other = self.include.parent / "other"
        other.mkdir()
        (self.include / "clap").symlink_to(other, target_is_directory=True)
        with self.assertRaisesRegex(SystemExit, "Unexpected file"):
            self.prepare()
        self.assertEqual(list(other.iterdir()), [])
