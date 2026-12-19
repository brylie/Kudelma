"""Synthetic fixtures only. The optional numeric checks run with the analysis tools installed."""

import base64
import csv
import io
import json
import re
import sys
import tempfile
import unittest
import wave
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
try:
    import numpy as np
    from scipy.io import wavfile
except ModuleNotFoundError:
    np = None

if np is not None:
    from scripts.acoustic_review import drive, fit, signals, tour
    from scripts.acoustic_review.__main__ import main
    from scripts.acoustic_review.report import Report


class Manifest(unittest.TestCase):
    def test_only_local_audio_inputs(self):
        manifest = ROOT / "scripts/acoustic_review/iowa.json"
        files = json.loads(manifest.read_text(encoding="utf-8"))
        self.assertEqual(len({item["sha256"] for item in files}), 9)
        for item in files:
            self.assertRegex(item["sha256"], r"^[a-f0-9]{64}$")
            self.assertEqual(Path(item["file"]).name, item["file"])
            self.assertTrue(item["source"].endswith("/" + item["file"]))
            self.assertIn(item["split"], ["development", "reserve", "alternate string"])


@unittest.skipIf(np is None, "install NumPy and SciPy to test the offline analysis")
class AcousticReview(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.t = np.arange(48000) / 48000

    def command(self, *args):
        with (
            patch.object(sys, "argv", ["acoustic_review", *map(str, args)]),
            patch.object(sys, "stdout", io.StringIO()),
            patch.object(sys, "stderr", io.StringIO()),
        ):
            main()

    def test_steady_changing_and_unreliable_partials(self):
        tone = np.sin(2 * np.pi * 440 * self.t)
        overtone = np.sin(2 * np.pi * 880 * self.t)
        fixed = signals.motion(tone + 0.2 * overtone, 440, 48000)
        self.assertEqual(len(fixed["windows_db"]), 11)
        self.assertLess(fixed["span_db"][1], 0.05)
        self.assertIsNone(fixed["span_db"][2])
        modulated = signals.motion(tone + (0.01 + self.t) * overtone, 440, 48000)
        self.assertGreater(modulated["span_db"][1], 6)
        for x, hz in [
            (tone[:9000], 440),
            (tone * 0, 440),
            (tone, 700),
            (tone, 4000),
            (np.random.default_rng(1).normal(size=len(tone)), 440),
        ]:
            self.assertIn("reason", signals.motion(x, hz, 48000))

    def test_local_set_stereo_alignment_and_escaping(self):
        x = np.stack(
            [np.sin(2 * np.pi * 440 * self.t), -np.sin(2 * np.pi * 440 * self.t)],
            axis=1,
        )
        x[:4800] = 0
        for name, gain in [("a", 0.5), ("b", 0.1)]:
            wavfile.write(self.root / (name + ".wav"), 48000, x * gain)
        spec = self.root / "set.json"
        title = "</script><img src=x>"
        spec.write_text(
            json.dumps(
                [
                    dict(
                        title=title,
                        hz=440,
                        tracks={"=sum()": "a.wav", "other": "b.wav"},
                    )
                ]
            )
        )
        out = self.root / "report"
        self.command("compare", "--set", spec, "-o", out)
        tracks = json.loads((out / "report.json").read_text())["cases"][0]["tracks"]
        self.assertEqual([x["onset"] for x in tracks], [4800] * 2)
        self.assertAlmostEqual(
            tracks[1]["gain_db"] - tracks[0]["gain_db"], 20 * np.log10(5)
        )
        self.assertEqual(len(tracks[0]["level_db"]), 90)
        html = (out / "listen.html").read_text(encoding="utf-8")
        self.assertNotIn(title, html)
        self.assertNotIn("https://", html)
        with (out / "tracks.csv").open(encoding="utf-8") as file:
            self.assertEqual(list(csv.reader(file))[1][1], "'=sum()")
        audio = re.findall(r'base64,([^"]+)', html)
        self.assertEqual(len(audio), 2)
        with wave.open(io.BytesIO(base64.b64decode(audio[0]))) as w:
            self.assertEqual(w.getnchannels(), 2)
            self.assertEqual(w.getnframes(), 50880)
        with self.assertRaises(SystemExit):
            self.command("demo", "-o", out)

    def test_unaudited_input_and_moved_tap_stop(self):
        with self.assertRaises(ValueError):
            drive.instrument("a different signal path")
        with self.assertRaises(ValueError):
            signals.read_iowa(b"random data")
        for family in fit.PITCHES:
            grid = fit.grid(family)
            self.assertEqual(len(grid), 9)
            self.assertEqual(len(fit.grid(family, grid[0])), 4)
        self.assertEqual(fit.choose([[1, 0], [0, 1]])[0], 0)
        with self.assertRaises(ValueError):
            fit.choose([[1], [2], [3]])

    def test_midi_and_dip_timing(self):
        self.assertEqual(sum(map(len, tour.FAMILIES.values())), 37)
        self.assertEqual(tour.phrase(60, True)[1], (700, 60, 115, 190))
        x = np.ones(48000)
        x[39000:39480] = 0
        self.assertEqual(tour.minimum(x, 0.76, 0.89)["centre_ms"], 817.5)

    def test_prior_tour_hash_mismatch(self):
        previous = self.root / "old"
        (previous / "audio").mkdir(parents=True)
        wavfile.write(previous / "audio" / "test.wav", 48000, self.t)
        (previous / "tour.json").write_text(
            json.dumps(dict(revision={}, tracks={"test": {"sha256": "stale"}}))
        )
        reader = tour.Tour(Report(self.root, "tour"), None, previous)
        with self.assertRaisesRegex(ValueError, "prior audio hash"):
            reader.add("test", "old", "comparison", self.t, {})

    def test_signed_stereo_samples_and_channel_choice(self):
        import struct

        common = struct.pack(">hIh10s", 2, 1, 24, bytes.fromhex("400eac44000000000000"))
        sound = bytes(8) + bytes.fromhex("800000400000")
        data = b"AIFFCOMM" + struct.pack(">I", len(common)) + common
        data += b"SSND" + struct.pack(">I", len(sound)) + sound
        rate, samples = signals.read_iowa(b"FORM" + struct.pack(">I", len(data)) + data)
        self.assertEqual(rate, 44100)
        np.testing.assert_array_equal(samples, [[-1.0, 0.5]])
        with self.assertRaisesRegex(ValueError, "channel"):
            signals.bounds(samples)

    def test_linked_tour_gain_and_reel_cues(self):
        from scripts.acoustic_review import shortcuts

        report = Report(self.root, "tour")
        stereo = np.stack([self.t, -self.t], axis=1)
        report.case("Mix", "Library", [("New", stereo, {}), ("Old", stereo / 2, {})])
        new, old = report.cases[0]["tracks"]
        self.assertEqual(new["gain_db"], old["gain_db"])
        self.assertEqual(len(old["level_db"]), 100)
        self.assertEqual(old["preview_pad"], 0)
        shortcuts.reel(
            report,
            "Pairs",
            [(name, np.zeros(4800), {}) for _, name, _, _ in shortcuts.PAIRS],
            "",
        )
        self.assertEqual(report.cases[1]["cues"][4], ("Viola", 0.4, 0.5))
