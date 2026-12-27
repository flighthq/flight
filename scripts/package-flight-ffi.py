"""Build the native Flight C SDK and pack the libraries and their matching header."""

import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]
FEATURES = "native"
EXCLUDED = {"host-openal", "host-gstreamer", "stand-in-wgpu-host"}
SYSTEM_CODECS = {
    "windows": {"host-media-foundation"},
    "apple": {"host-audiotoolbox", "host-videotoolbox"},
    "android": {"host-mediacodec"},
}


def native_features(features):
    """Require an explicit decision for every new C capability, including non-host switches."""
    bundled = set()
    pending = list(features["native"])
    while pending:
        name = pending.pop()
        if name in features and name not in bundled:
            bundled.add(name)
            pending.extend(features[name])
    if "dep:flight-host-native-codecs" not in features["native"]:
        raise SystemExit("native must include the target-selected system codecs")
    system = set().union(*SYSTEM_CODECS.values())
    unclassified = set(features) - {"native", "default"} - bundled - system - EXCLUDED
    if unclassified:
        raise SystemExit(f"Unclassified flight-ffi features: {sorted(unclassified)}")
    if features.get("default") or bundled & (system | EXCLUDED):
        raise SystemExit("Default, target-specific or excluded flight-ffi feature enabled unconditionally")
    return bundled


def check_header(target, header):
    manifest = ROOT / "crates/flight-ffi/Cargo.toml"
    features = native_features(tomllib.loads(manifest.read_text(encoding="utf-8"))["features"])
    if "windows" in target:
        features.remove("host-ipc-unix")
    for platform, codecs in SYSTEM_CODECS.items():
        if platform in target:
            features.update(codecs)
    # Translation is a regular SDK export. All host sections have opt-in C guards.
    expected = {"FLIGHT_" + name.upper().replace("-", "_") for name in features - {"glsl-to-wgsl"}}
    guards = set(re.findall(r"^#ifdef (FLIGHT_[A-Z0-9_]+)\s*$", header.read_text(encoding="utf-8"), re.M))
    if expected != guards:
        raise SystemExit(f"Native header mismatch for {target}, missing {expected - guards}, unexpected {guards - expected}")
    return sorted(guards)


def compile_proofs(target, header, guards):
    compiler = "clang" if "windows" in target else "cc"
    proofs = ["native_bundle.c", "glsl_to_wgsl.c", "headless_host.c", "render_options_carriers.c",
              "wgpu_image_readback.c"]
    if "windows" in target:
        proofs.append("media_foundation_host.c")
    subprocess.run([
        compiler, "-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic-errors", "-fsyntax-only",
        "-I", str(header.parent), *(f"-D{guard}" for guard in guards),
        *(str(ROOT / "crates/flight-ffi/tests/c_consumer" / name) for name in proofs),
    ], check=True)



def build():
    # Only the two C libraries: building the Rust library beside them makes both slightly larger.
    command = [
        "cargo", "rustc", "--locked", "--release", "--lib", "-p", "flight-ffi",
        "--crate-type", "cdylib,staticlib",
        "--features", FEATURES, "--message-format=json", "--", "--print=native-static-libs",
    ]
    artifacts = []
    output_dirs = {}
    native_flags = None
    with subprocess.Popen(
        command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True, encoding="utf-8", errors="replace",
    ) as process:
        for line in process.stdout:
            try:
                message = json.loads(line)
            except json.JSONDecodeError:
                print(line, end="", flush=True)
                if line.startswith("note: native-static-libs:"):
                    native_flags = line.removeprefix("note: native-static-libs:").strip()
                continue
            reason = message.get("reason")
            if reason == "compiler-artifact" and message["target"]["name"] == "flight_ffi":
                artifacts.append(message)
            elif reason == "build-script-executed":
                output_dirs[message["package_id"]] = Path(message["out_dir"])
            elif reason == "compiler-message":
                diagnostic = message["message"]
                print(diagnostic.get("rendered") or diagnostic["message"], end="", flush=True)
                if diagnostic["message"].startswith("native-static-libs:"):
                    native_flags = diagnostic["message"].removeprefix("native-static-libs:").strip()
        if process.wait() != 0:
            raise SystemExit("flight-ffi release build failed")
    if len(artifacts) != 1 or native_flags is None:
        raise SystemExit("Cargo did not report the flight-ffi library and its native static link flags")
    artifact = artifacts[0]
    return (
        [Path(filename) for filename in artifact["filenames"]],
        output_dirs[artifact["package_id"]] / "flight_ffi.h",
        native_flags,
    )


def package(destination, target, libraries, header, native_flags, *, check_c=False):
    if target.endswith("-linux-gnu"):
        files = {"libflight_ffi.a": "lib/libflight_ffi.a", "libflight_ffi.so": "lib/libflight_ffi.so"}
    elif target.endswith("-apple-darwin"):
        files = {"libflight_ffi.a": "lib/libflight_ffi.a", "libflight_ffi.dylib": "lib/libflight_ffi.dylib"}
    elif target.endswith("-windows-msvc"):
        files = {
            "flight_ffi.lib": "lib/flight_ffi_static.lib",
            "flight_ffi.dll.lib": "lib/flight_ffi.lib",
            "flight_ffi.dll": "bin/flight_ffi.dll",
        }
    else:
        raise SystemExit(f"unsupported Flight C SDK archive target {target}")

    library_by_name = {library.name: library for library in libraries}
    if target.endswith("-windows-msvc") and "flight_ffi.dll.lib" not in library_by_name:
        dll = library_by_name["flight_ffi.dll"]
        library_by_name["flight_ffi.dll.lib"] = dll.with_suffix(".dll.lib")
    guards = check_header(target, header)
    if check_c:
        compile_proofs(target, header, guards)
    cflags = " ".join(f"-D{guard}" for guard in guards)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    name = f"flight-ffi-{version}-{target}"
    destination.mkdir(parents=True, exist_ok=True)
    output = destination / f"{name}.tar.gz"
    static_library = files.get("libflight_ffi.a", "lib/flight_ffi_static.lib")
    with tempfile.TemporaryDirectory() as staging:
        root = Path(staging) / name
        for directory in ("include", "lib/pkgconfig"):
            (root / directory).mkdir(parents=True)
        for filename, installed in files.items():
            path = root / installed
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(library_by_name[filename], path)
        shutil.copyfile(header, root / "include/flight_ffi.h")
        shutil.copyfile(ROOT / "LICENSE.md", root / "LICENSE.md")
        (root / "lib/pkgconfig/flight-ffi.pc").write_text(
            "prefix=${pcfiledir}/../..\n"
            "libdir=${prefix}/lib\n"
            "includedir=${prefix}/include\n"
            f"staticlib=${{prefix}}/{static_library}\n\n"
            "Name: Flight FFI\n"
            "Description: Flight SDK native C library\n"
            f"Version: {version}\n"
            "Libs: -L${libdir} -lflight_ffi\n"
            f"Libs.private: {native_flags}\n"
            f"Cflags: -I${{includedir}} {cflags}\n",
            encoding="utf-8",
        )
        with tarfile.open(output, "w:gz") as archive:
            archive.add(root, arcname=name)
    return output


if __name__ == "__main__":
    version_info = subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True)
    target = next(line.removeprefix("host: ") for line in version_info.splitlines() if line.startswith("host: "))
    packaged = package(Path(sys.argv[1]).resolve(), target, *build(), check_c="--check-c" in sys.argv)
    print(f"Packaged {packaged}")
