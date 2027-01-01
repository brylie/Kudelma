"""Exercise the release staging and failure paths without a Mac or signing keys."""

import json
import os
from pathlib import Path
import plistlib
import shutil
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import package_pianos as pianos  # noqa: E402


class PianoDownload(unittest.TestCase):
    """Run the packager against two small bundles and a stand-in for the disk tools."""

    def setUp(self):
        """Keep all outputs in a fresh directory, even on a developer's Mac."""
        self.root = Path(self.enterContext(TemporaryDirectory())) / "release tree"
        self.build = self.root / "build"
        self.build.mkdir(parents=True)
        (self.root / "Cargo.toml").write_text('version = "1.2.3"\n')
        (self.build / "Pianos.html").write_text("local player")
        for fmt in ("clap", "vst3"):
            contents = self.build / f"Kudelma Pianos.{fmt}/Contents"
            resources = contents / "Resources"
            resources.mkdir(parents=True)
            for name in ("Kudelma.txt", fmt.upper() + ".txt", "grand.png", "upright.png"):
                (resources / name).write_bytes(b"resource")
            executable = contents / "MacOS/Kudelma Pianos"
            executable.parent.mkdir()
            executable.write_bytes(b"piano")
            executable.chmod(0o755)
            info = dict(
                CFBundleIdentifier="org.kudelma.pianos." + fmt,
                CFBundleExecutable="Kudelma Pianos",
                CFBundleVersion="1.2.3",
                CFBundleShortVersionString="1.2.3",
            )
            (contents / "Info.plist").write_bytes(plistlib.dumps(info))
        self.metadata = self.build / "Kudelma Pianos.vst3/Contents/Resources/moduleinfo.json"
        self.metadata.write_text(json.dumps({"Version": "1.2.3", "Classes": [{"Version": "1.2.3"}]}))
        self.enterContext(patch.multiple(pianos, ROOT=self.root, BUILD=self.build))
        self.enterContext(patch.dict(os.environ, {"VERSION": "1.2.3-rc.4"}, clear=True))
        self.commands = self.enterContext(patch.object(pianos, "run", side_effect=self.disk_tool))

    def disk_tool(self, *args):
        """Copy the staged files on attach so the real checks see the result."""
        if args[0] == "ditto":
            shutil.copytree(args[-2], args[-1])
        elif args[:2] == ("hdiutil", "create"):
            self.stage = args[-2]
            self.names = {file.name for file in self.stage.iterdir()}
            args[-1].write_bytes(b"image")
        elif args[:2] == ("hdiutil", "attach"):
            shutil.copytree(self.stage, args[-2], dirs_exist_ok=True)

    def test_candidate(self):
        """Only the filename carries the label. The local web player stays out."""
        pianos.package()
        self.assertEqual(self.names, {"Kudelma Pianos.clap", "Kudelma Pianos.vst3", "README.txt"})
        self.assertTrue((self.root / "dist/Kudelma-Pianos-1.2.3-rc.4-macos-arm64.dmg").is_file())
        self.assertFalse(any(c.args[:2] == ("codesign", "--force") for c in self.commands.call_args_list))
        self.assertFalse(any(c.args[0] == "sh" for c in self.commands.call_args_list))

    def test_signed_release(self):
        """Sign each copy without app entitlements and submit just the disk image."""
        identity = "Developer ID Application: Example"
        os.environ.update(VERSION="1.2.3", KUDELMA_SIGN_IDENTITY=identity)
        with patch.object(pianos.subprocess, "check_output", return_value=f"Authority={identity}\n"):
            image = pianos.package()
        self.assertEqual(image.name, "Kudelma-Pianos-1.2.3-macos-arm64.dmg")
        calls = [c.args for c in self.commands.call_args_list]
        signed = [args for args in calls if args[:2] == ("codesign", "--force")]
        self.assertEqual({args[-1].suffix for args in signed}, {".clap", ".vst3"})
        for args in signed:
            self.assertEqual(args[-1].parent, self.stage)
            self.assertIn("runtime", args)
            self.assertNotIn("--entitlements", args)
        self.assertEqual([args[-1].name for args in calls if args[0] == "sh"], [image.name])

    def test_missing_format(self):
        """A missing second bundle must leave no partial download."""
        (self.build / "Kudelma Pianos.vst3").rename(self.build / "other.vst3")
        with self.assertRaises(FileNotFoundError):
            pianos.package()
        self.assertEqual(list((self.root / "dist").iterdir()), [])

    def test_stale_class(self):
        """The VST3 factory description must agree with the bundle version."""
        self.metadata.write_text(json.dumps({"Version": "1.2.3", "Classes": [{"Version": "0.1.0"}]}))
        with self.assertRaisesRegex(SystemExit, "wrong VST3 version"):
            pianos.package()
        self.assertEqual(list((self.root / "dist").iterdir()), [])

    def test_missing_notice(self):
        """No format can ship without its MIT licence."""
        (self.build / "Kudelma Pianos.clap/Contents/Resources/CLAP.txt").unlink()
        with self.assertRaisesRegex(SystemExit, "CLAP.txt"):
            pianos.package()

    def test_missing_release_signature(self):
        """Even a valid ad hoc signature is a failure on a signed release."""
        os.environ["KUDELMA_SIGN_IDENTITY"] = "Developer ID Application: Example"
        with patch.object(pianos.subprocess, "check_output", return_value="Signature=adhoc\n"):
            with self.assertRaisesRegex(SystemExit, "missing the release signature"):
                pianos.package()
        self.assertEqual(self.commands.call_args.args[:2], ("hdiutil", "detach"))
        self.assertEqual(list((self.root / "dist").iterdir()), [])
