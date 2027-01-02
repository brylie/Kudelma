"""Build the two native instruments. Never install them."""

import argparse
from dataclasses import dataclass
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

from artifact import BUILD, DIST, HOME, ROOT, instrument
import headers


@dataclass(frozen=True)
class Product:
    """Stable identities for one instrument, shared by every platform."""

    key: str
    name: str
    identifier: str
    cid: str
    category: str

    @property
    def patch(self):
        return self.key == "player"

    @property
    def features(self):
        return ["--no-default-features", "--features", "patch-player"] if self.patch else []


PRODUCTS = [
    Product("piano", "Kudelma Pianos", "org.kudelma.pianos", "50A66A9F4E894F07BCAE178D6F1E7F7A", "Piano"),
    Product("player", "Kudelma Patch Player", "org.kudelma.patch-player", "81365D2C53A64DA590D7CA037A13204F", "Synth"),
]
MINIMUM = "13.0"
MAC = sys.platform == "darwin"
WINDOWS = sys.platform == "win32"
FRAMEWORKS = ["-framework", "AppKit", "-framework", "CoreFoundation", "-framework", "Security"]
SANITIZERS = "-fsanitize=address,undefined"


def run(*cmd):
    """Stop at the first compiler, signature, metadata or test failure."""
    subprocess.run(cmd, check=True, cwd=HOME)


def package_version():
    """Ask Cargo to resolve the inherited workspace version, even with system Python."""
    data = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version=1"], cwd=HOME
    )
    return next(p["version"] for p in json.loads(data)["packages"] if p["name"] == "kudelma-plugins")


def visual_cpp():
    """Find an x64 MSVC toolset and use its matching headers, linker and SDK."""
    if os.environ.get("VSCMD_ARG_TGT_ARCH") != "x64" or not shutil.which("cl.exe"):
        installer = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
        if not installer.is_file():
            raise SystemExit("Install Visual Studio Build Tools with Desktop development with C++.")
        setup = subprocess.check_output(
            [installer, "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
             "-utf8", "-find", r"VC\Auxiliary\Build\vcvars64.bat"],
            encoding="utf-8-sig",
        ).strip()
        if not Path(setup).is_file():
            raise SystemExit("No x64 MSVC toolset found. Install Desktop development with C++.")
        # Import only the compiler search paths. Keep the parent shell unchanged.
        paths = subprocess.check_output(
            [os.environ["COMSPEC"], "/d", "/u", "/c", "call", setup, ">nul",
             "&&", "set", "INCLUDE", "&&", "set", "LIB", "&&", "set", "PATH"],
            encoding="utf-16le",
        )
        for line in paths.splitlines():
            key, _, value = line.partition("=")
            if key.upper() in ("INCLUDE", "LIB", "LIBPATH", "PATH"):
                os.environ[key] = value
    compiler = shutil.which("cl.exe")
    if not compiler:
        raise SystemExit("The x64 MSVC compiler is missing from PATH.")
    return Path(compiler)


def compiler(sanitize, version):
    """Use only the verified interfaces, our bridge and the system SDK."""
    includes = headers.verify()
    if WINDOWS:
        # Match the static runtime used by Rust. Use the same Windows toolset
        # for C++ and the standard library, including on hosted runners.
        return [
            visual_cpp(), "/nologo", "/std:c++20", "/utf-8", "/O2", "/MT", "/EHsc", "/GR-",
            "/Zc:__cplusplus", "/permissive-", "/W3", "/WX", "/external:W0", f"/external:I{includes}",
            f"/I{HOME / 'bridge'}", f'/DKP_VERSION="{version}"', "/DUNICODE", "/DNOMINMAX", "/DWIN32_LEAN_AND_MEAN",
        ]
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
        includes,
        "-Ibridge",
    ]
    if MAC:
        flags += ["-arch", "arm64", "-mmacosx-version-min=" + MINIMUM, "-fobjc-arc"]
    else:
        flags += ["-fPIC"]
    if sanitize:
        flags += [
            "-O1",
            "-g",
            SANITIZERS,
            "-fno-sanitize-recover=all",
            "-fno-omit-frame-pointer",
        ]
    return flags


def metadata(resources, version, product):
    """The VST3 class ID stays the same on every platform."""
    template = (HOME / "resources/moduleinfo.json.in").read_text()
    template = template.replace("@PRODUCT@", product.name).replace("@VERSION@", version)
    (resources / "moduleinfo.json").write_text(template.replace("@CID@", product.cid).replace("@CATEGORY@", product.category))


def make_bundle(product, fmt, stage, flags, library, version):
    """Link one format, exporting only its host entry points."""
    bundle = stage / f"{product.name}.{fmt}"
    contents = bundle / "Contents"
    resources = contents / "Resources"
    executable = contents / "MacOS" / product.name
    resources.mkdir(parents=True)
    executable.parent.mkdir()
    info = dict(
        CFBundleExecutable=product.name,
        CFBundleName=product.name,
        CFBundleDisplayName=product.name,
        CFBundlePackageType="BNDL",
        CFBundleVersion=version,
        CFBundleShortVersionString=version,
        CFBundleIdentifier=product.identifier + "." + fmt,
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
    if product.patch:
        shutil.copyfile(ROOT / "crates/kudelma-ui/fonts/inter/OFL.txt", resources / "Inter.txt")
    else:
        for name in ("grand.png", "upright.png"):
            shutil.copyfile(HOME / "resources" / name, resources / name)
    if fmt == "vst3":
        metadata(resources, version, product)
    symbols = ["clap_entry"] if fmt == "clap" else ["GetPluginFactory", "bundleEntry", "bundleExit"]
    exports = stage / (fmt + ".symbols")
    exports.write_text("".join("_" + name + "\n" for name in symbols))
    run(
        *flags,
        "-DKP_" + fmt.upper(),
        "-bundle",
        "bridge/" + fmt + ".cpp",
        "bridge/player.mm" if product.patch else "bridge/editor.mm",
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
    """Compile the native child window once for both formats. Rust draws the panel."""
    source = "bridge/windows.cpp" if WINDOWS else "bridge/x11.cpp"
    if WINDOWS:
        return compile_windows(flags, stage, source)
    obj = stage / "x11.o"
    run(*flags, "-c", source, "-o", obj)
    return obj


LINUX_LIBS = ["-lxcb", "-ldl", "-lpthread", "-lm"]


def compile_windows(flags, stage, source):
    """MSVC writes each object to the current directory. Keep it in the staging area."""
    path = HOME / source
    subprocess.run([*flags, f"/I{stage}", "/c", path], check=True, cwd=stage)
    return stage / (path.stem + ".obj")


def link_windows(flags, stage, source, executable, *inputs):
    """Use MSVC's own linker even when Git Bash has a different link.exe."""
    obj = compile_windows(flags, stage, source)
    run(
        flags[0].with_name("link.exe"), "/NOLOGO", "/OPT:REF", "/OPT:ICF", f"/OUT:{executable}",
        obj, "user32.lib", "gdi32.lib", *inputs,
    )


def make_native(product, fmt, stage, flags, library, version, editor):
    """A single CLAP file and an architecture-specific library inside the VST3 folder."""
    bundle = stage / f"{product.name}.{fmt}"
    executable = bundle
    if fmt == "vst3":
        contents = bundle / "Contents"
        resources = contents / "Resources"
        resources.mkdir(parents=True)
        metadata(resources, version, product)
        if WINDOWS:
            executable = contents / "x86_64-win" / f"{product.name}.vst3"
        else:
            executable = contents / "x86_64-linux" / f"{product.name}.so"
        executable.parent.mkdir()
    if WINDOWS:
        # The two adapters declare their own dllexport entry points. Keep
        # import libraries out of the bundle, even for the inner .vst3 file.
        link_windows(
            flags, stage, f"bridge/{fmt}.cpp", executable, "/DLL", editor, library,
            "advapi32.lib", "bcrypt.lib", "dbghelp.lib", "kernel32.lib", "ntdll.lib",
            # Rust's standard library uses WaitOnAddress and WakeByAddress.
            "synchronization.lib", "ole32.lib", "shell32.lib", "userenv.lib", "ws2_32.lib",
            f"/IMPLIB:{stage / (fmt + '.lib')}",
        )
    else:
        symbols = ["clap_entry"] if fmt == "clap" else ["GetPluginFactory", "ModuleEntry", "ModuleExit"]
        exports = stage / (fmt + ".map")
        exports.write_text("{ global: " + "; ".join(symbols) + "; local: *; };\n")
        link = ["-Xlinker", "--version-script=" + str(exports)]
        # Clang links the sanitizer runtime into the test host. The plug-ins
        # resolve its symbols when the host loads them.
        if SANITIZERS not in flags:
            link.append("-Wl,-z,defs")
        # Rust's static archive can still contain the standard library's DWARF.
        if "-g" not in flags:
            link.append("-Wl,--strip-debug")
        run(*flags, "-shared", f"bridge/{fmt}.cpp", editor, library, *LINUX_LIBS, *link, "-o", executable)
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


def selection(argv=None):
    """Resolve the command before touching SDKs or build outputs."""
    options = argparse.ArgumentParser(description=__doc__)
    options.add_argument("--only", choices=[p.key for p in PRODUCTS], help="Build just one instrument")
    options.add_argument("--module-info", type=Path, help="Official VST3 moduleinfotool executable")
    options.add_argument("--test", action="store_true", help="Run Rust and both native host tests")
    mode = options.add_mutually_exclusive_group()
    mode.add_argument("--headless", action="store_true", help="Run the native host without opening editors")
    mode.add_argument("--sanitize", action="store_true", help="Check C++ and Cocoa with ASan and UBSan")
    mode.add_argument("--timings", action="store_true", help="Measure the two host callbacks")
    args = options.parse_args(argv)
    if args.sanitize and args.module_info:
        options.error("Use --module-info on a normal build. Run --sanitize separately.")
    return args, [p for p in PRODUCTS if args.only is None or args.only == p.key]


def configure_target(sanitize):
    """Report unsupported builds before invoking any compiler."""
    machine = platform.machine().lower()
    if MAC and machine == "arm64":
        os.environ["MACOSX_DEPLOYMENT_TARGET"] = MINIMUM
    elif (WINDOWS or sys.platform == "linux") and machine in ("amd64", "x86_64"):
        if WINDOWS:
            if sanitize:
                raise SystemExit("The sanitizer build requires macOS or Linux.")
            os.environ["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"] = "-C target-feature=+crt-static"
    else:
        raise SystemExit("Use Apple Silicon macOS, x86_64 Linux or x64 Windows with MSVC.")


def main():
    """Stage fresh bundles and leave the last build in place if a check fails."""
    args, products = selection()
    configure_target(args.sanitize)
    test = args.test or args.sanitize or args.timings
    build = BUILD / "sanitize" if args.sanitize else BUILD
    dist = build / "dist" if args.sanitize else DIST
    version = package_version()
    flags = compiler(args.sanitize, version)
    if test:
        run(sys.executable, "-m", "unittest", "discover", "-s", "tests")
    dist.mkdir(parents=True, exist_ok=True)
    for product in products:
        selected = flags.copy()
        if product.patch:
            selected.append("/DKP_PLAYER" if WINDOWS else "-DKP_PLAYER")
        if test or (args.headless and product.patch):
            run("cargo", "test", "--locked", "--offline", "-p", "kudelma-plugins", "--lib", *product.features)
        build_product(product, build, dist, selected, version, args, test)


def build_product(product, build, dist, flags, version, args, test):
    """Build and check each pair while its matching Rust static library is current."""
    library = instrument(patch=product.patch)
    with TemporaryDirectory(dir=build) as temp:
        stage = Path(temp)
        if MAC:
            clap = make_bundle(product, "clap", stage, flags, library, version)
            vst3 = make_bundle(product, "vst3", stage, flags, library, version)
        else:
            editor = native_editor(stage, flags)
            clap = make_native(product, "clap", stage, flags, library, version, editor)
            vst3 = make_native(product, "vst3", stage, flags, library, version, editor)
        if args.module_info:
            verify_metadata(args.module_info.resolve(), vst3, version)
        if test or args.headless:
            host = build / (product.key + ("-host.exe" if WINDOWS else "-host"))
            if MAC:
                run(*flags, "-x", "objective-c++", "tests/host.cpp", *FRAMEWORKS, "-o", host)
            elif WINDOWS:
                link_windows(flags, stage, "tests/host.cpp", host, "/SUBSYSTEM:CONSOLE")
            else:
                leak_check = ["-DKP_PLAYER_LSAN"] if args.sanitize and product.patch else []
                run(*flags, *leak_check, "tests/host.cpp", *LINUX_LIBS, "-o", host)
            extra = ["--headless"] if args.headless else ["--timings"] if args.timings else []
            run(host, clap, vst3, build, *extra)
        for bundle in (clap, vst3):
            previous = dist / bundle.name
            if previous.exists():
                previous.rename(stage / ("old-" + bundle.name))
            print("Built", bundle.rename(previous))


if __name__ == "__main__":
    main()
