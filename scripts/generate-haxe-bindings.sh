#!/usr/bin/env bash
set -euo pipefail

# Generates Haxe extern bindings from the Rust FFI layer.
#
# Usage: scripts/generate-haxe-bindings.sh <output-dir> [--features <cargo-features>]
# Example: npm run haxe:generate -- ./generated/haxe --features host-sdl,host-winit
#
# Pipeline:
#   1. cargo build -p flight-ffi       (generates FFI wrappers + offsets binary)
#   2. cargo run --bin flight-offsets   (emits struct layout JSON, and with --enums each enum's
#                                        compiled discriminants)
#   3. cargo run -p flight-bindgen      (emits Haxe files filtered by, and verified against,
#                                        the generated flight_ffi.h and flight_hl.c)

if [ $# -ne 1 ] && { [ $# -ne 3 ] || [ "$2" != --features ] || [ -z "$3" ]; }; then
    echo "Usage: $0 <output-dir> [--features <cargo-features>]" >&2
    exit 1
fi

OUT_DIR="$1"
FFI_FEATURE_ARGS=()
if [ $# -eq 3 ]; then
    FFI_FEATURE_ARGS=(--features "$3")
fi
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

cd "$REPO_DIR"

echo "==> Building flight-ffi..."
# target/debug/build keeps one flight-ffi-<hash> dir per past build configuration, so the
# generated-wrapper dir is read from this build's own cargo messages, never globbed.
cargo build -p flight-ffi --locked "${FFI_FEATURE_ARGS[@]}" --message-format=json-render-diagnostics > "$WORK_DIR/build.jsonl"
FFI_BUILD_DIR=$(node -e '
const lines = require("fs").readFileSync(process.argv[1], "utf8").split("\n");
const dirs = lines
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line))
  .filter((m) => m.reason === "build-script-executed" && /[/#]flight-ffi[#@]/.test(m.package_id))
  .map((m) => m.out_dir);
if (dirs.length !== 1) {
  console.error(`expected exactly one flight-ffi build-script output, found ${dirs.length}`);
  process.exit(1);
}
console.log(dirs[0]);
' "$WORK_DIR/build.jsonl")
if [ ! -f "$FFI_BUILD_DIR/flight_ffi.h" ] || [ ! -f "$FFI_BUILD_DIR/flight_hl.c" ]; then
    echo "ERROR: flight-ffi build output not found at $FFI_BUILD_DIR" >&2
    exit 1
fi

echo "==> Running flight-offsets..."
cargo run -p flight-ffi --bin flight-offsets --locked "${FFI_FEATURE_ARGS[@]}" 2>/dev/null > "$WORK_DIR/offsets.json"
cargo run -p flight-ffi --bin flight-offsets --locked "${FFI_FEATURE_ARGS[@]}" -- --enums 2>/dev/null > "$WORK_DIR/enums.tsv"

echo "==> Generating Haxe bindings to $OUT_DIR..."
cargo run -p flight-bindgen --locked -- \
    --target haxe \
    --out "$OUT_DIR" \
    --offsets "$WORK_DIR/offsets.json" \
    --ffi-dir "$FFI_BUILD_DIR" \
    --enums "$WORK_DIR/enums.tsv" \
    2>&1

echo "==> Done."
