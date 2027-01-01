"""Pack the two tested Apple Silicon plug-ins in their own release disk image."""

import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
from tempfile import TemporaryDirectory

import release_version

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "crates/kudelma-plugins/target/dist"
README = ROOT / "packaging/macos/Pianos.txt"
PRODUCT = "Kudelma Pianos"
FORMATS = ("clap", "vst3")


def run(*args):
    """Stop packaging on any copy, signing or disk image error."""
    subprocess.run(args, check=True)


def check_bundle(bundle, version):
    """Catch stale builds, missing artwork or notices and lost execute bits."""
    fmt = bundle.suffix[1:]
    contents = bundle / "Contents"
    info = plistlib.loads((contents / "Info.plist").read_bytes())
    expected = {
        "CFBundleIdentifier": "org.kudelma.pianos." + fmt,
        "CFBundleExecutable": PRODUCT,
        "CFBundleVersion": version,
        "CFBundleShortVersionString": version,
    }
    for key, value in expected.items():
        if info.get(key) != value:
            raise SystemExit(f"{bundle}: expected {key} {value}. Rebuild both plug-ins.")
    executable = contents / "MacOS" / PRODUCT
    if not executable.is_file() or not os.access(executable, os.X_OK):
        raise SystemExit(f"Missing or non-executable plug-in: {executable}")
    resources = contents / "Resources"
    for name in ("Kudelma.txt", fmt.upper() + ".txt", "grand.png", "upright.png"):
        if not (resources / name).is_file() or not (resources / name).stat().st_size:
            raise SystemExit(f"{bundle}: missing or empty {name}")
    if fmt == "vst3":
        metadata = json.loads((resources / "moduleinfo.json").read_text())
        if metadata["Version"] != version or [c["Version"] for c in metadata["Classes"]] != [version]:
            raise SystemExit(f"{bundle}: wrong VST3 version in moduleinfo.json")


def check_image(image, mount, version, identity):
    """Check the actual download, including ad hoc signatures on dry runs."""
    mount.mkdir()
    run("hdiutil", "attach", "-quiet", "-readonly", "-nobrowse", "-noautoopen", "-mountpoint", mount, image)
    try:
        if (mount / "README.txt").read_bytes() != README.read_bytes():
            raise SystemExit(f"{image}: incorrect installation instructions")
        for fmt in FORMATS:
            bundle = mount / f"{PRODUCT}.{fmt}"
            check_bundle(bundle, version)
            run("lipo", bundle / "Contents/MacOS" / PRODUCT, "-verify_arch", "arm64")
            run("codesign", "--verify", "--strict", bundle)
            if identity and identity != "-":
                details = subprocess.check_output(
                    ["codesign", "--display", "--verbose=2", bundle], stderr=subprocess.STDOUT, text=True
                )
                if f"Authority={identity}" not in details.splitlines():
                    raise SystemExit(f"{bundle}: missing the release signature")
    finally:
        run("hdiutil", "detach", "-quiet", mount)


def package():
    """Sign staged copies and notarise their container as one submission."""
    cargo = release_version.cargo_version((ROOT / "Cargo.toml").read_text())
    version = os.environ.get("VERSION") or cargo
    release_version.check("v" + version, cargo, [])
    identity = os.environ.get("KUDELMA_SIGN_IDENTITY")
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=dist) as temp:
        work = Path(temp)
        stage = work / PRODUCT
        stage.mkdir()
        shutil.copyfile(README, stage / "README.txt")
        # A local build can also contain the web player. Ship only these bundles.
        for fmt in FORMATS:
            bundle = stage / f"{PRODUCT}.{fmt}"
            run("ditto", "--norsrc", "--noextattr", "--noqtn", BUILD / bundle.name, bundle)
            check_bundle(bundle, cargo)
            run("codesign", "--verify", "--strict", bundle)
            if identity:
                # The host owns the audio device. The app's entitlements do not apply.
                run("codesign", "--force", "--timestamp", "--options", "runtime", "--sign", identity, bundle)
        image = work / f"Kudelma-Pianos-{version}-macos-arm64.dmg"
        run(
            "hdiutil", "create", "-quiet", "-format", "UDZO", "-fs", "HFS+",
            "-volname", PRODUCT, "-srcfolder", stage, image,
        )
        if identity:
            run("sh", ROOT / "scripts/sign-macos.sh", image)
        check_image(image, work / "mounted", cargo, identity)
        return image.replace(dist / image.name)


if __name__ == "__main__":
    print(package())
