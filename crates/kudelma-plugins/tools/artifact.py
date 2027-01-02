"""Build a selected instrument with the workspace toolchain and target directory."""

import json
import sys
from pathlib import Path
import subprocess

HOME = Path(__file__).resolve().parents[1]
ROOT = HOME.parents[1]
BUILD = HOME / "target"
DIST = BUILD / "dist"


def instrument(*, browser=False, patch=False):
    """Ask Cargo for its actual output path, including any external target directory."""
    kind, profile, suffix = ("cdylib", "web", ".wasm") if browser else ("staticlib", "plugins", ".a")
    if not browser and sys.platform == "win32":
        suffix = ".lib"
    command = [
        "cargo",
        "rustc",
        "--locked",
        "--offline",
        "-p",
        "kudelma-plugins",
        "--lib",
        "--crate-type",
        kind,
        "--profile",
        profile,
        "--message-format=json-render-diagnostics",
    ]
    if patch:
        command.extend(["--no-default-features", "--features", "patch-player"])
    if browser:
        command.extend(["--target", "wasm32-unknown-unknown"])
    result = subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "compiler-artifact" and message["target"]["name"] == "kudelma_plugins":
            for name in message["filenames"]:
                if name.endswith(suffix):
                    return Path(name)
    raise SystemExit(f"Cargo reported no {kind} for kudelma-plugins.")
