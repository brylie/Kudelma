"""Build the two native instruments. Never install them."""

import argparse
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

from artifact import BUILD, DIST, HOME, ROOT, keyboard
import headers

PRODUCT = "Kudelma Pianos"
MINIMUM = "13.0"
MAC = sys.platform == "darwin"
WINDOWS = sys.platform == "win32"
FRAMEWORKS = ["-framework", "AppKit", "-framework", "CoreFoundation", "-framework", "Security"]


def run(*cmd):
    """Stop at the first compiler, signature, metadata or test failure."""
    subprocess.run(cmd, check=True, cwd=HOME)


def package_version():
    """Ask Cargo to resolve the inherited workspace version, even with system Python."""
    data = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version=1"], cwd=HOME
    )
    return next(p["version"] for p in json.loads(data)["packages"] if p["name"] == "kudelma-plugins")


def compiler(sanitize, version):
    """Use only the verified interfaces, our bridge and the system SDK."""
    flags = [
        "clang++",
        "-std=c++20",
        "-O3",
        f'-DKP_VERSION="{version}"',
        "-Wall",
        "-Wextra",
        "-Werror",
        "-fvisibility=hidden",
        "-fvisibility-inlines-hidden",
        "-fno-exceptions",
        "-fno-rtti",
        "-isystem",
        headers.verify(),
        "-Ibridge",
    ]
    if MAC:
        flags += ["-arch", "arm64", "-mmacosx-version-min=" + MINIMUM, "-fobjc-arc"]
    elif WINDOWS:
        # Use the MSVC ABI and match Rust's static C runtime. The host need
        # not have a Visual C++ redistributable installed.
        flags += [
            "--target=x86_64-pc-windows-msvc", "-fms-runtime-lib=static",
            "-DUNICODE", "-DNOMINMAX", "-DWIN32_LEAN_AND_MEAN", "-D_CRT_SECURE_NO_WARNINGS",
        ]
    else:
        flags += ["-fPIC"]
    if sanitize:
        flags += [
            "-O1",
            "-g",
            "-fsanitize=address,undefined",
            "-fno-sanitize-recover=all",
            "-fno-omit-frame-pointer",
        ]
    return flags


def metadata(resources, version):
    """The VST3 class ID stays the same on every platform."""
    template = (HOME / "resources/moduleinfo.json.in").read_text()
    (resources / "moduleinfo.json").write_text(template.replace("@VERSION@", version))


def make_bundle(fmt, stage, flags, library, version):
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
        CFBundleVersion=version,
        CFBundleShortVersionString=version,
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
        metadata(resources, version)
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


def native_editor(stage, flags):
    """Compile the artwork and native child window once for both formats."""
    run(
        "cargo", "run", "--locked", "--offline", "-p", "kudelma-plugins",
        "--example", "panel_assets", "--", stage / "assets.hpp",
    )
    objects = []
    for name in ("panel", "windows" if WINDOWS else "x11"):
        obj = stage / (name + (".obj" if WINDOWS else ".o"))
        run(*flags, "-I", stage, "-c", f"bridge/{name}.cpp", "-o", obj)
        objects.append(obj)
    return objects


def native_linker():
    """Only system libraries are needed when opening an installed instrument."""
    if WINDOWS:
        return ["-fuse-ld=lld", "user32.lib", "gdi32.lib"]
    return ["-lxcb", "-ldl", "-lpthread", "-lm"]


def make_native(fmt, stage, flags, library, version, editor):
    """A single CLAP file and an architecture-specific library inside the VST3 folder."""
    bundle = stage / f"{PRODUCT}.{fmt}"
    executable = bundle
    if fmt == "vst3":
        contents = bundle / "Contents"
        resources = contents / "Resources"
        resources.mkdir(parents=True)
        metadata(resources, version)
        if WINDOWS:
            executable = contents / "x86_64-win" / f"{PRODUCT}.vst3"
        else:
            executable = contents / "x86_64-linux" / f"{PRODUCT}.so"
        executable.parent.mkdir()
    link = native_linker()
    if WINDOWS:
        # The two adapters declare their own dllexport entry points. Keep
        # import libraries out of the bundle, even for the inner .vst3 file.
        link += [
            "advapi32.lib", "bcrypt.lib", "dbghelp.lib", "kernel32.lib", "ntdll.lib",
            "ole32.lib", "shell32.lib", "userenv.lib", "ws2_32.lib",
            "-Xlinker", "/IMPLIB:" + str(stage / (fmt + ".lib")),
        ]
    else:
        symbols = ["clap_entry"] if fmt == "clap" else ["GetPluginFactory", "ModuleEntry", "ModuleExit"]
        exports = stage / (fmt + ".map")
        exports.write_text("{ global: " + "; ".join(symbols) + "; local: *; };\n")
        link += ["-Wl,-z,defs", "-Xlinker", "--version-script=" + str(exports)]
    run(*flags, "-shared", f"bridge/{fmt}.cpp", *editor, library, *link, "-o", executable)
    return bundle


def verify_metadata(tool, vst3, version):
    """Compare the packaged JSON to the classes discovered by Steinberg's tool."""
    metadata = vst3.parent / "generated.json"
    run(tool, "-create", "-version", version, "-path", vst3, "-output", metadata)
    # The SDK permits trailing commas. Keep the file we ship valid as strict JSON.
    generated = re.sub(r",(\s*[\]}])", r"\1", metadata.read_text())
    if json.loads(generated) != json.loads((vst3 / "Contents/Resources/moduleinfo.json").read_text()):
        raise SystemExit("VST3 factory and moduleinfo.json disagree.")
    run(tool, "-validate", "-path", vst3)


def main():
    """Stage fresh bundles and leave the last build in place if a check fails."""
    options = argparse.ArgumentParser(description=__doc__)
    options.add_argument("--module-info", type=Path, help="Official VST3 moduleinfotool executable")
    options.add_argument("--test", action="store_true", help="Run Rust and both native host tests")
    mode = options.add_mutually_exclusive_group()
    mode.add_argument("--headless", action="store_true", help="Run the native host without opening editors")
    mode.add_argument("--sanitize", action="store_true", help="Check C++ and Cocoa with ASan and UBSan")
    mode.add_argument("--timings", action="store_true", help="Measure the two host callbacks")
    args = options.parse_args()
    machine = platform.machine().lower()
    if MAC and machine == "arm64":
        os.environ["MACOSX_DEPLOYMENT_TARGET"] = MINIMUM
    elif (WINDOWS or sys.platform == "linux") and machine in ("amd64", "x86_64"):
        if WINDOWS:
            os.environ["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"] = "-C target-feature=+crt-static"
            if args.sanitize:
                options.error("The sanitizer build requires macOS or Linux.")
    else:
        options.error("Use Apple Silicon macOS, x86_64 Linux or x64 Windows with MSVC.")
    test = args.test or args.sanitize or args.timings
    build = BUILD / "sanitize" if args.sanitize else BUILD
    dist = build / "dist" if args.sanitize else DIST
    version = package_version()
    flags = compiler(args.sanitize, version)
    if test:
        run(sys.executable, "-m", "unittest", "discover", "-s", "tests")
        run("cargo", "test", "--locked", "--offline", "-p", "kudelma-plugins", "--lib")
    library = keyboard()
    dist.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=build) as temp:
        stage = Path(temp)
        if MAC:
            clap = make_bundle("clap", stage, flags, library, version)
            vst3 = make_bundle("vst3", stage, flags, library, version)
        else:
            editor = native_editor(stage, flags)
            clap = make_native("clap", stage, flags, library, version, editor)
            vst3 = make_native("vst3", stage, flags, library, version, editor)
        if args.module_info:
            verify_metadata(args.module_info.resolve(), vst3, version)
        if test or args.headless:
            host = build / ("piano-host.exe" if WINDOWS else "piano-host")
            if MAC:
                run(*flags, "-x", "objective-c++", "tests/host.cpp", *FRAMEWORKS, "-o", host)
            else:
                run(*flags, "tests/host.cpp", *native_linker(), "-o", host)
            extra = ["--headless"] if args.headless else ["--timings"] if args.timings else []
            run(host, clap, vst3, build, *extra)
        for bundle in (clap, vst3):
            previous = dist / bundle.name
            if previous.exists():
                previous.rename(stage / ("old-" + bundle.name))
            print("Built", bundle.rename(previous))


if __name__ == "__main__":
    main()
