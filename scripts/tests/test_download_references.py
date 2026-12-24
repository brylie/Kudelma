"""Tests for local reference downloads without accessing the network."""

import importlib.util
import tempfile
import unittest
import zipfile
from unittest.mock import patch
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location(
    "reference_tool", ROOT / "scripts/download_references.py"
)
tool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tool)


class References(unittest.TestCase):
    def test_iowa_includes_the_extra_strings(self):
        with tempfile.TemporaryDirectory() as work:
            with patch.object(tool, "download") as download:
                tool.iowa(Path(work))
            names = [call.args[1].name for call in download.call_args_list]
            self.assertIn("Viola.arco.ff.sulG.C4.stereo.aif", names)
            self.assertIn("Bass.arco.ff.sulE.E1.stereo.aif", names)
            self.assertIn("Marimba.rubber.ff.C4.stereo.aif", names)

    def test_archive_audio_only_and_repeat(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work).resolve()
            archive = folder / "source.zip"
            with zipfile.ZipFile(archive, "w") as z:
                z.writestr("Drums/voice.wav", b"test audio")
                z.writestr("Drums/voice.sfz", b"not audio")
            tool.vcsl(folder, archive)
            tool.vcsl(folder, archive)
            self.assertEqual(
                (folder / "vcsl/audio/Drums/voice.wav").read_bytes(), b"test audio"
            )
            self.assertFalse((folder / "vcsl/audio/Drums/voice.sfz").exists())
            (folder / "vcsl/audio/Drums/voice.wav").write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "differs"):
                tool.vcsl(folder, archive)

    def test_archive_traversal_is_rejected(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work).resolve()
            archive = folder / "source.zip"
            with zipfile.ZipFile(archive, "w") as z:
                z.writestr("../escape.wav", b"bad")
            with self.assertRaisesRegex(ValueError, "unsafe"):
                tool.vcsl(folder, archive)

    def test_git_folder_is_rejected(self):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work).resolve()
            (root / ".git").mkdir()
            with self.assertRaisesRegex(ValueError, "outside"):
                tool.outside_repo(root / "audio")
