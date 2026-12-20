// Renders the front page's sound clips from the patch library
// (site/README.md, Sound clips). The Pages workflow runs this on every
// build, so a clip can never be older than its patch or its modules.
//
//   node site/scripts/clips.mjs target/release/loom
//
// For each patch of src/lib/featured.json: `loom render` plays it into a
// 32-bit float WAV file, this script sets the level, fades the end out, and
// rounds to 16 bits, and the `flac` command packs it. The same patch always
// gives the same samples, the dither included.
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** How long a clip is, and how long its fade at the end. */
const SECONDS = 24;
const FADE_SECONDS = 3;
/** The loudness every clip is brought to, as RMS, and the peak it may not pass. */
const RMS_DB = -20;
const PEAK_DB = -1;

const site = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const patches = resolve(site, "..", "patch-library", "patches");
const out = join(site, "public", "clips");

/** The stereo samples, left and right in turn, of a 32-bit float WAV file. */
function readFloats(file) {
  const bytes = readFileSync(file);
  let rate = 0;
  for (let at = 12; at + 8 <= bytes.length; ) {
    const id = bytes.toString("latin1", at, at + 4);
    const size = bytes.readUInt32LE(at + 4);
    const start = at + 8;
    if (id === "fmt ") {
      if (bytes.readUInt16LE(start + 2) !== 2 || bytes.readUInt16LE(start + 14) !== 32) {
        throw new Error(`${file} is not 32-bit stereo`);
      }
      rate = bytes.readUInt32LE(start + 4);
    } else if (id === "data") {
      const samples = new Float32Array(size / 4);
      for (let n = 0; n < samples.length; n += 1) samples[n] = bytes.readFloatLE(start + n * 4);
      return { rate, samples };
    }
    at = start + size + (size % 2);
  }
  throw new Error(`${file} holds no samples`);
}

/** Level, fade, dither, and 16 bits. */
function finish(stem, { rate, samples }) {
  let peak = 0;
  let power = 0;
  for (const sample of samples) {
    peak = Math.max(peak, Math.abs(sample));
    power += sample * sample;
  }
  if (!(peak > 0.001)) {
    throw new Error(`${stem} makes no sound on its own, so it cannot be a clip`);
  }
  const linear = (db) => 10 ** (db / 20);
  const gain = Math.min(linear(RMS_DB) / Math.sqrt(power / samples.length), linear(PEAK_DB) / peak);
  const frames = samples.length / 2;
  const fade = FADE_SECONDS * rate;
  const pcm = Buffer.alloc(samples.length * 2);
  let seed = 1;
  const noise = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 2 ** 32;
  };
  for (let n = 0; n < samples.length; n += 1) {
    const left = Math.min(1, (frames - Math.floor(n / 2)) / fade);
    const value = samples[n] * gain * left * left * 32767 + noise() - noise();
    pcm.writeInt16LE(Math.max(-32768, Math.min(32767, Math.round(value))), n * 2);
  }
  return pcm;
}

/** The peak of both channels in each slice of the finished recording. */
function waveform(pcm) {
  const peaks = Array(144).fill(0);
  for (let at = 0; at < pcm.length; at += 4) {
    const slice = Math.floor(at * peaks.length / pcm.length);
    peaks[slice] = Math.max(peaks[slice], Math.abs(pcm.readInt16LE(at)), Math.abs(pcm.readInt16LE(at + 2)));
  }
  const peak = Math.max(...peaks);
  return peaks.map((value) => Math.round(100 * value / peak));
}

const loom = process.argv[2];
if (!loom) {
  console.error("usage: node site/scripts/clips.mjs PATH_TO_LOOM");
  process.exit(2);
}
const { player, gallery } = JSON.parse(readFileSync(join(site, "src", "lib", "featured.json"), "utf8"));
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "loom-clips-"));
try {
  for (const stem of [player.stem, ...gallery]) {
    const wav = join(work, `${stem}.wav`);
    execFileSync(loom, ["render", join(patches, `${stem}.ron`), "-o", wav, "--seconds", String(SECONDS)], {
      stdio: ["ignore", "ignore", "inherit"],
    });
    const sound = readFloats(wav);
    const pcm = finish(stem, sound);
    writeFileSync(join(out, `${stem}.json`), JSON.stringify(waveform(pcm)));
    execFileSync(
      "flac",
      [
        "--silent", "--best", "--force", "--force-raw-format", "--endian=little", "--sign=signed",
        "--channels=2", "--bps=16", `--sample-rate=${sound.rate}`, "-o", join(out, `${stem}.flac`), "-",
      ],
      { input: pcm, stdio: ["pipe", "ignore", "inherit"] },
    );
    console.log(`clips/${stem}.flac`);
  }
} finally {
  rmSync(work, { recursive: true, force: true });
}
