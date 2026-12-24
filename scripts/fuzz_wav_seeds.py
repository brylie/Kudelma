"""Writes three small WAV files into a folder, as seeds for the `wav_read`
fuzz target (scripts/fuzz.sh): 16-bit stereo, 24-bit mono, and 32-bit float
stereo. The repository keeps no WAV files of its own."""

import math
import pathlib
import struct
import sys


def wav(channels: int, bits: int, is_float: bool, frames: int) -> bytes:
    """A whole WAV file of a short sine."""
    data = bytearray()
    for frame in range(frames):
        value = math.sin(frame / 4.0) * 0.5
        for _ in range(channels):
            if is_float:
                data += struct.pack("<f", value)
            else:
                whole = int(value * (2 ** (bits - 1) - 1))
                data += whole.to_bytes(bits // 8, "little", signed=True)
    align = channels * bits // 8
    fmt = struct.pack("<HHIIHH", 3 if is_float else 1, channels, 48_000, 48_000 * align, align, bits)
    body = b"WAVE" + b"fmt " + struct.pack("<I", len(fmt)) + fmt + b"data" + struct.pack("<I", len(data)) + bytes(data)
    return b"RIFF" + struct.pack("<I", len(body)) + body


def main() -> None:
    folder = pathlib.Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "stereo-16.wav").write_bytes(wav(2, 16, False, 32))
    (folder / "mono-24.wav").write_bytes(wav(1, 24, False, 32))
    (folder / "stereo-float.wav").write_bytes(wav(2, 32, True, 32))


if __name__ == "__main__":
    main()
