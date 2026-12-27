#!/usr/bin/env bash
set -euo pipefail

# Builds the host-winit FFI surface, derives its Haxe externs, and opens a real window through the
# generated hxcpp facade. HAXE_BIN may point at a non-system Haxe toolchain; its haxelib install
# must provide hxcpp. With no existing display, xvfb-run supplies one when available.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/flight-haxe-winit.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

HAXE_BIN="${HAXE_BIN:-$(command -v haxe || true)}"
if [ -z "$HAXE_BIN" ] || [ ! -x "$HAXE_BIN" ]; then
    echo "ERROR: HAXE_BIN must name an executable Haxe compiler" >&2
    exit 1
fi
export PATH="$(cd "$(dirname "$HAXE_BIN")" && pwd):$PATH"
command -v haxelib >/dev/null
haxelib path hxcpp >/dev/null

cd "$REPO_DIR"
# Select one host profile per build so unrelated feature sections stay out of the proof.
case "${1:-winit}" in
    winit) features=host-winit; fixture=NativeWinitWindowRuntime
        export LANGUAGE=fr_CA:fr:en_US LC_ALL=C LANG=C LC_MESSAGES=C ;;
    glsl) features=glsl-to-wgsl; fixture=GlslToWgslTypeCheck ;;
    shell) features=host-shell; fixture=NativeShellSpawnRuntime ;;
    audio) features=host-sdl-services; fixture=NativeSdlAudioRuntime
        export SDL_AUDIO_DRIVER=dummy SDL_AUDIODRIVER=dummy SDL_VIDEO_DRIVER=dummy SDL_VIDEODRIVER=dummy ;;
    managed) features=host-headless; fixture=ManagedNativeTypeCheck ;;
    window-rumble) features=host-sdl; fixture=NativeSdlWindowRumbleRuntime ;;
    gamepad) features=host-sdl-services; fixture=NativeSdlGamepadRuntime ;;
    *) echo "usage: $0 [winit|shell|gamepad|window-rumble|managed|audio|glsl]" >&2; exit 2 ;;
esac
cargo build -p flight-ffi --features "$features" --message-format=json-render-diagnostics > "$WORK_DIR/build.jsonl"
FFI_BUILD_DIR=$(node -e '
const lines = require("fs").readFileSync(process.argv[1], "utf8").split("\n");
const dirs = lines
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line))
  .filter((message) =>
    message.reason === "build-script-executed" &&
    /[/#]flight-ffi[#@]/.test(message.package_id)
  )
  .map((message) => message.out_dir);
if (dirs.length !== 1) {
  console.error("expected exactly one flight-ffi build output, found " + dirs.length);
  process.exit(1);
}
console.log(dirs[0]);
' "$WORK_DIR/build.jsonl")
FFI_LIBRARY_DIR=$(cargo metadata --format-version 1 --no-deps |
    node -e '
let input = "";
process.stdin.on("data", (chunk) => input += chunk);
process.stdin.on("end", () => console.log(JSON.parse(input).target_directory + "/debug"));
')

cargo run -p flight-ffi --bin flight-offsets --features "$features" -- --enums 2>/dev/null > "$WORK_DIR/enums.tsv"
cargo run -p flight-bindgen -- \
    --target haxe \
    --out "$WORK_DIR/generated" \
    --enums "$WORK_DIR/enums.tsv" \
    --ffi-dir "$FFI_BUILD_DIR"

mkdir -p "$WORK_DIR/source"
node - "$REPO_DIR/crates/flight-bindgen/tests/fixtures/${fixture}.hx" \
    "$WORK_DIR/source/${fixture}.hx" "$FFI_BUILD_DIR" "$FFI_LIBRARY_DIR" <<'NODE'
const fs = require("fs");
const [source, destination, includeDir, libraryDir] = process.argv.slice(2);
const rendered = fs.readFileSync(source, "utf8")
  .replaceAll("@MEASURE_HEADER@", require("path").join(require("path").dirname(source), "managed_measure.h"))
  .replaceAll("@FLIGHT_FFI_INCLUDE@", includeDir)
  .replaceAll("@FLIGHT_FFI_HEADER@", includeDir + "/flight_ffi.h")
  .replaceAll("@FLIGHT_FFI_LIBRARY@", libraryDir);
fs.writeFileSync(destination, rendered);
NODE

extra_flags=()
if [[ "$fixture" == ManagedNativeTypeCheck ]]; then
    extra_flags=(-dce full -D flight_custom_draw)
    : "${HASHLINK_DIR:?Set HASHLINK_DIR to the directory containing src/hl.h and libhl.so}"
    mkdir -p "$WORK_DIR/hlc"
    echo "==> Linking the generated HashLink/C application against the stock shim..."
    "$HAXE_BIN" -cp "$WORK_DIR/generated" -cp "$WORK_DIR/source" \
        -main "$fixture" "${extra_flags[@]}" -D no-compilation --hl "$WORK_DIR/hlc/main.c"
    cp "$REPO_DIR/crates/flight-bindgen/tests/fixtures/managed_measure.h" "$WORK_DIR/measure.c"
    cc -std=c11 -DFLIGHT_MEASURE_HLC -DFLIGHT_HOST_HEADLESS -I"$WORK_DIR/hlc" -I"$HASHLINK_DIR/src" -I"$FFI_BUILD_DIR" \
        "$WORK_DIR/hlc/main.c" "$FFI_BUILD_DIR/flight_hl.c" "$WORK_DIR/measure.c" \
        -L"$HASHLINK_DIR" -L"$FFI_LIBRARY_DIR" -lhl -lflight_ffi -lm \
        -Wl,-rpath,"$HASHLINK_DIR" -Wl,-rpath,"$FFI_LIBRARY_DIR" -o "$WORK_DIR/managed-hlc"
    "$WORK_DIR/managed-hlc"
fi

echo "==> Compiling hxcpp $fixture..."
"$HAXE_BIN" \
    -cp "$WORK_DIR/generated" \
    -cp "$WORK_DIR/source" \
    --cpp "$WORK_DIR/cpp" \
    "${extra_flags[@]}" -main "${fixture}"

echo "==> Running $fixture through generated Haxe externs..."
if [ -z "${DISPLAY:-}" ] && command -v xvfb-run >/dev/null; then
    FLIGHT_FFI_PRIVATE_X11=1 xvfb-run -a "$WORK_DIR/cpp/${fixture}"
else
    FLIGHT_FFI_PRIVATE_X11=1 "$WORK_DIR/cpp/${fixture}"
fi
