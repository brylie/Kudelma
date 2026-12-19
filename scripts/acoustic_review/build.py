"""Use Cargo's current artifact list, including the repository's per-crate layout."""

import json
import subprocess
import sys
from pathlib import Path

from .report import HERE, ROOT
from .signals import digest


def build(report, package):
    """Build only the requested package. Never pick an old rlib by glob."""
    result = subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--release",
            "-p",
            package,
            "--message-format=json-render-diagnostics",
        ],
        cwd=ROOT,
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    )
    executables = {}
    libraries = {}
    for line in result.stdout.splitlines():
        obj = json.loads(line)
        if obj["reason"] != "compiler-artifact":
            continue
        name = obj["target"]["name"]
        if obj.get("executable"):
            executables[name] = Path(obj["executable"])
        for path in obj["filenames"]:
            if path.endswith((".rlib", ".so", ".dll", ".dylib")):
                libraries[name] = Path(path)
    name = "loom" if package == "loom-cli" else "loom-lab"
    path = executables[name]
    report.info[name] = digest(path)
    return path, libraries


def executable(folder, name):
    return folder / (name + ".exe" if sys.platform == "win32" else name)


def engine(report, folder):
    cli, libs = build(report, "loom-cli")
    binary = executable(folder, "render")
    args = ["rustc", "--edition=2024", "-O", str(HERE / "engine.rs"), "-o", str(binary)]
    for directory in sorted({p.parent for p in libs.values()}):
        args.extend(["-L", f"dependency={directory}"])
    for crate in ["loom_core", "loom_host_desktop", "loom_modules"]:
        args.extend(["--extern", f"{crate}={libs[crate]}"])
    subprocess.run(args, cwd=ROOT, check=True)
    report.info["driver"] = digest(binary)
    return cli, binary
