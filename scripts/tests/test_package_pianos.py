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


class NativeArchive(unittest.TestCase):
    """Build real tar and zip downloads from small test libraries without running them."""

    def setUp(self):
        """Use paths with spaces, a pre-release tag and unrelated local build outputs."""
        self.root = Path(self.enterContext(TemporaryDirectory())) / "piano build"
        self.build = self.root / "target/dist"
        self.build.mkdir(parents=True)
        self.enterContext(patch.multiple(pianos, ROOT=self.root, BUILD=self.build))
        self.enterContext(patch.dict(os.environ, {"VERSION": "1.2.3-rc.4"}))
        (self.root / "Cargo.toml").write_text('version = "1.2.3"\n')
        (self.build / "Pianos.html").write_text("local player")
        for path in [
            "LICENSE", "crates/kudelma-plugins/licenses/CLAP.txt", "crates/kudelma-plugins/licenses/VST3.txt",
            "crates/kudelma-ui/fonts/inter/OFL.txt", "packaging/linux/Pianos.txt", "packaging/windows/Pianos.txt",
        ]:
            file = self.root / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(path)
        self.clap = self.build / "Kudelma Pianos.clap"
        self.contents = self.build / "Kudelma Pianos.vst3/Contents"
        self.metadata = self.contents / "Resources/moduleinfo.json"
        self.metadata.parent.mkdir(parents=True)
        self.metadata.write_text(json.dumps({"Version": "1.2.3", "Classes": [{"Version": "1.2.3"}]}))
        (self.contents / "unrelated.obj").write_text("outside the release")
        self.host = self.enterContext(patch.object(pianos, "run", side_effect=self.inspect))

    def libraries(self, system):
        """Write the machine and object type fields read by the archive check."""
        self.system = system
        if system == "windows":
            binary = b"MZ" + bytes(58) + (64).to_bytes(4, "little") + b"PE\0\0\x64\x86" + bytes(17) + b"\x20"
            self.library = self.contents / "x86_64-win/Kudelma Pianos.vst3"
        else:
            binary = b"\x7fELF\x02\x01" + bytes(10) + b"\x03\0\x3e\0" + bytes(44)
            self.library = self.contents / "x86_64-linux/Kudelma Pianos.so"
        self.library.parent.mkdir(parents=True)
        for file in (self.clap, self.library):
            file.write_bytes(binary)

    def inspect(self, host, clap, vst3, output):
        """The host must receive the unpacked files and the complete VST3 folder."""
        self.assertEqual(host.name, "piano-host.exe" if self.system == "windows" else "piano-host")
        self.assertNotEqual(clap.parent, self.build)
        self.assertEqual(output, self.build.parent)
        self.assertEqual(vst3, clap.parent / "Kudelma Pianos.vst3")
        expected = {
            "Kudelma Pianos.clap", "LICENSE", "README.txt", "licenses/CLAP.txt", "licenses/VST3.txt",
            "licenses/Inter.txt", self.metadata.relative_to(self.build).as_posix(),
            self.library.relative_to(self.build).as_posix(),
        }
        files = {f.relative_to(clap.parent).as_posix() for f in clap.parent.rglob("*") if f.is_file()}
        self.assertEqual(files, expected)
        self.assertEqual((clap.parent / "README.txt").read_text(), f"packaging/{self.system}/Pianos.txt")

    def test_linux(self):
        """A Linux tar contains just the ELF pair, metadata, notices and instructions."""
        self.libraries("linux")
        result = pianos.package("linux")
        self.host.assert_called_once()
        self.assertEqual(result.name, "Kudelma-Pianos-1.2.3-rc.4-linux-x86_64.tar.gz")
        self.assertTrue(result.is_file())

    def test_windows(self):
        """A Windows zip keeps the DLL inside its VST3 folder."""
        self.libraries("windows")
        result = pianos.package("windows")
        self.host.assert_called_once()
        self.assertEqual(result.name, "Kudelma-Pianos-1.2.3-rc.4-windows-x86_64.zip")
        self.assertTrue(result.is_file())

    def test_wrong_architecture(self):
        """A DLL for another processor fails before the host runs."""
        self.libraries("windows")
        self.library.write_bytes(self.library.read_bytes().replace(b"\x64\x86", b"\x64\xaa"))
        with self.assertRaisesRegex(SystemExit, "x64 Windows DLL"):
            pianos.package("windows")
        self.host.assert_not_called()

    def test_missing_clap(self):
        """A VST3 alone cannot be published."""
        self.libraries("linux")
        self.clap.unlink()
        with self.assertRaisesRegex(SystemExit, "Pianos.clap"):
            pianos.package("linux")
        self.host.assert_not_called()

    def test_failed_host(self):
        """A failed editor or audio check leaves no archive for release."""
        self.libraries("linux")
        self.host.side_effect = SystemExit("editor failed")
        with self.assertRaisesRegex(SystemExit, "editor failed"):
            pianos.package("linux")
        self.assertEqual(list((self.root / "dist").iterdir()), [])
