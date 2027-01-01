"""Build the two local Apple Silicon bundles. Never install them."""

import argparse
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

from artifact import BUILD, DIST, HOME, ROOT, keyboard
import headers

PRODUCT = "Kudelma Pianos"
VERSION = "0.1.0"
MINIMUM = "13.0"
FRAMEWORKS = ["-framework", "AppKit", "-framework", "CoreFoundation", "-framework", "Security"]


def run(*cmd):
    """Stop at the first compiler, signature, metadata or test failure."""
    subprocess.run(cmd, check=True, cwd=HOME)


def compiler(sanitize):
    """Use only the verified includes, our bridge and the macOS SDK."""
    flags = [
        "clang++",
        "-std=c++20",
        "-O3",
        "-arch",
        "arm64",
        "-mmacosx-version-min=" + MINIMUM,
        "-Wall",
        "-Wextra",
        "-Werror",
        "-fvisibility=hidden",
        "-fvisibility-inlines-hidden",
        "-fobjc-arc",
        "-fno-exceptions",
        "-fno-rtti",
        "-I",
        headers.verify(),
        "-Ibridge",
    ]
    if sanitize:
        flags += [
            "-O1",
            "-g",
            "-fsanitize=address,undefined",
            "-fno-sanitize-recover=all",
            "-fno-omit-frame-pointer",
        ]
    return flags


def make_bundle(fmt, stage, flags, library):
    """Link one format, exporting only its host entry points."""
    bundle = stage / f"{PRODUCT}.{fmt}"
    contents = bundle / "Contents"
    resources = contents / "Resources"
    executable = contents / "MacOS" / PRODUCT
    resources.mkdir(parents=True)
    executable.parent.mkdir()
    info = dict(
        CFBundleExecutable=PRODUCT,
        CFBundleName=PRODUCT,
        CFBundleDisplayName=PRODUCT,
        CFBundlePackageType="BNDL",
        CFBundleVersion=VERSION,
        CFBundleShortVersionString=VERSION,
        CFBundleIdentifier="org.kudelma.pianos." + fmt,
        CFBundleDevelopmentRegion="en",
        CFBundleInfoDictionaryVersion="6.0",
        LSMinimumSystemVersion=MINIMUM,
        NSHighResolutionCapable=True,
        NSHumanReadableCopyright="Kudelma contributors",
    )
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    shutil.copyfile(ROOT / "LICENSE", resources / "Kudelma.txt")
    notice = fmt.upper() + ".txt"
    shutil.copyfile(HOME / "licenses" / notice, resources / notice)
    for name in ("grand.png", "upright.png"):
        shutil.copyfile(HOME / "resources" / name, resources / name)
    if fmt == "vst3":
        shutil.copyfile(HOME / "resources/moduleinfo.json", resources / "moduleinfo.json")
    symbols = ["clap_entry"] if fmt == "clap" else ["GetPluginFactory", "bundleEntry", "bundleExit"]
    exports = stage / (fmt + ".symbols")
    exports.write_text("".join("_" + name + "\n" for name in symbols))
    run(
        *flags,
        "-DKP_" + fmt.upper(),
        "-bundle",
        "bridge/" + fmt + ".cpp",
        "bridge/editor.mm",
        library,
        "-Wl,-dead_strip",
        "-Xlinker",
        "-exported_symbols_list",
        "-Xlinker",
        exports,
        *FRAMEWORKS,
        "-o",
        executable,
    )
    run("codesign", "--force", "--sign", "-", "--timestamp=none", bundle)
    run("codesign", "--verify", "--strict", bundle)
    return bundle


def verify_metadata(tool, vst3):
    """Compare the checked-in JSON to the classes discovered by Steinberg's tool."""
    metadata = vst3.parent / "generated.json"
    run(tool, "-create", "-version", VERSION, "-path", vst3, "-output", metadata)
    # The SDK permits trailing commas. Keep the file we ship valid as strict JSON.
    generated = re.sub(r",(\s*[\]}])", r"\1", metadata.read_text())
    if json.loads(generated) != json.loads((HOME / "resources/moduleinfo.json").read_text()):
        raise SystemExit("VST3 factory and resources/moduleinfo.json disagree.")
    run(tool, "-validate", "-path", vst3)


def main():
    """Stage fresh bundles and leave the last build in place if a check fails."""
    options = argparse.ArgumentParser(description=__doc__)
    options.add_argument("--module-info", type=Path, help="Official VST3 moduleinfotool executable")
    options.add_argument("--test", action="store_true", help="Run Rust and both native host tests")
    mode = options.add_mutually_exclusive_group()
    mode.add_argument("--sanitize", action="store_true", help="Check C++ and Cocoa with ASan and UBSan")
    mode.add_argument("--timings", action="store_true", help="Measure the two host callbacks")
    args = options.parse_args()
    if sys.platform != "darwin" or os.uname().machine != "arm64":
        raise SystemExit("The native bundles require an Apple Silicon Mac.")
    os.environ["MACOSX_DEPLOYMENT_TARGET"] = MINIMUM
    test = args.test or args.sanitize or args.timings
    build = BUILD / "sanitize" if args.sanitize else BUILD
    dist = build / "dist" if args.sanitize else DIST
    flags = compiler(args.sanitize)
    if test:
        run(sys.executable, "-m", "unittest", "discover", "-s", "tests")
        run("cargo", "test", "--locked", "--offline", "-p", "kudelma-plugins", "--lib")
    library = keyboard()
    dist.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=build) as temp:
        stage = Path(temp)
        clap = make_bundle("clap", stage, flags, library)
        vst3 = make_bundle("vst3", stage, flags, library)
        if args.module_info:
            verify_metadata(args.module_info.resolve(), vst3)
        if test:
            host = build / "piano-host"
            run(*flags, "tests/host.mm", *FRAMEWORKS, "-o", host)
            run(host, clap, vst3, build, *(["--timings"] if args.timings else []))
        for bundle in (clap, vst3):
            previous = dist / bundle.name
            if previous.exists():
                previous.rename(stage / ("old-" + bundle.name))
            print("Built", bundle.rename(previous))


if __name__ == "__main__":
    main()
