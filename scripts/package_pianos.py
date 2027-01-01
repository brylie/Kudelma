"""Pack and check both Kudelma Pianos formats for the current release platform."""

import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tarfile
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
        check_metadata(resources / "moduleinfo.json", version)


def check_metadata(path, version):
    """Match both the module and its single instrument to the workspace version."""
    metadata = json.loads(path.read_text())
    if metadata["Version"] != version or [c["Version"] for c in metadata["Classes"]] != [version]:
        raise SystemExit(f"{path}: wrong VST3 version in moduleinfo.json")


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


def check_library(path, system):
    """Reject the wrong object format or CPU before passing a library to the host."""
    with path.open("rb") as binary:
        header = binary.read(64)
        if system == "linux":
            # ELF64, little endian, ET_DYN and EM_X86_64.
            if header[:6] != b"\x7fELF\x02\x01" or header[16:20] != b"\x03\x00\x3e\x00":
                raise SystemExit(f"{path}: expected an x86_64 ELF shared object")
        else:
            # The DOS stub points to the PE signature and IMAGE_FILE_MACHINE_AMD64.
            if len(header) == 64 and header[:2] == b"MZ":
                binary.seek(int.from_bytes(header[60:64], "little"))
                pe = binary.read(24)
                if pe[:6] == b"PE\0\0\x64\x86" and len(pe) == 24 and pe[23] & 0x20:
                    return
            raise SystemExit(f"{path}: expected an x64 Windows DLL")


def archive(work, system, version, cargo):
    """Only ship the two instruments and notices. Test the files after extraction."""
    windows = system == "windows"
    name = f"Kudelma-Pianos-{version}-{system}-x86_64"
    stage = work / name
    clap = Path(f"{PRODUCT}.clap")
    vst3 = Path(f"{PRODUCT}.vst3")
    contents = vst3 / "Contents"
    library = contents / ("x86_64-win/Kudelma Pianos.vst3" if windows else "x86_64-linux/Kudelma Pianos.so")
    metadata = contents / "Resources/moduleinfo.json"
    sources = {
        clap: BUILD / clap,
        library: BUILD / library,
        metadata: BUILD / metadata,
        Path("README.txt"): ROOT / "packaging" / system / "Pianos.txt",
        Path("LICENSE"): ROOT / "LICENSE",
        Path("licenses/Inter.txt"): ROOT / "crates/kudelma-ui/fonts/inter/OFL.txt",
    }
    for fmt in FORMATS:
        notice = Path(f"licenses/{fmt.upper()}.txt")
        sources[notice] = ROOT / "crates/kudelma-plugins" / notice
    for target, source in sources.items():
        if not source.is_file() or source.is_symlink() or not source.stat().st_size:
            raise SystemExit(f"Missing or invalid piano release file: {source}")
        (stage / target).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(source, stage / target)
    package = Path(shutil.make_archive(str(stage), "zip" if windows else "gztar", work, name))
    unpack = work / "host check"
    if not windows and hasattr(tarfile, "data_filter"):
        shutil.unpack_archive(package, unpack, filter="data")
    else:
        shutil.unpack_archive(package, unpack)
    installed = unpack / name
    for target, source in sources.items():
        if (installed / target).read_bytes() != source.read_bytes():
            raise SystemExit(f"{package}: incorrect file {target}")
    check_metadata(installed / metadata, cargo)
    for binary in (clap, library):
        check_library(installed / binary, system)
    host = BUILD.parent / ("piano-host.exe" if windows else "piano-host")
    run(host, installed / clap, installed / vst3, BUILD.parent)
    return package


def package(system="macos"):
    """Build the platform download in isolation. Only a verified file reaches dist."""
    cargo = release_version.cargo_version((ROOT / "Cargo.toml").read_text())
    version = os.environ.get("VERSION") or cargo
    release_version.check("v" + version, cargo, [])
    identity = os.environ.get("KUDELMA_SIGN_IDENTITY")
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=dist) as temp:
        work = Path(temp)
        if system in ("linux", "windows"):
            result = archive(work, system, version, cargo)
            return result.replace(dist / result.name)
        if system != "macos":
            raise SystemExit(f"Unsupported piano platform: {system}")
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
    print(package({"darwin": "macos", "win32": "windows"}.get(sys.platform, sys.platform)))
