#!/usr/bin/env bash
set -euo pipefail

# Compiles generated Haxe bindings to C++ with hxcpp and links them against the built flight-ffi
# library: every native facade and every record field accessor is called once from a generated
# program (scripts/haxe-cpp-link-caller.mjs), in a branch it never takes, and the program is run.
#
# A Haxe type-check (scripts/check-haxe-bindings.sh) cannot catch a wrong hxcpp carrier, because an
# untyped value unifies with a typed pointer in Haxe; only the C++ compiler rejects it.
#
# Usage: scripts/check-haxe-cpp-link.sh <generated-dir> [--features <cargo-features>]
#
# <generated-dir> is the output of scripts/generate-haxe-bindings.sh built with the same features.
# HAXE_BIN may point at a non-system Haxe; the selected haxelib installation must provide hxcpp.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

if [ $# -ne 1 ] && { [ $# -ne 3 ] || [ "$2" != --features ] || [ -z "$3" ]; }; then
    echo "Usage: $0 <generated-dir> [--features <cargo-features>]" >&2
    exit 1
fi
GENERATED_DIR="$(cd "$1" && pwd)"
FEATURE_ARGS=()
if [ $# -eq 3 ]; then
    FEATURE_ARGS=(--features "$3")
fi

HAXE_BIN="${HAXE_BIN:-$(command -v haxe || true)}"
if [ -z "$HAXE_BIN" ] || [ ! -x "$HAXE_BIN" ]; then
    echo "ERROR: HAXE_BIN must name an executable Haxe compiler" >&2
    exit 1
fi
export PATH="$(cd "$(dirname "$HAXE_BIN")" && pwd):$PATH"
if ! haxelib path hxcpp >/dev/null 2>&1; then
    echo "ERROR: hxcpp is not installed for this haxelib (haxelib install hxcpp)" >&2
    exit 1
fi

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

cd "$REPO_DIR"
started=$(date +%s)
cargo build -p flight-ffi "${FEATURE_ARGS[@]}" --message-format=json-render-diagnostics > "$WORK_DIR/build.jsonl"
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

node "$SCRIPT_DIR/haxe-cpp-link-caller.mjs" "$GENERATED_DIR" "$WORK_DIR/source" "$FFI_BUILD_DIR" "$FFI_LIBRARY_DIR"

echo "==> Compiling and linking the bindings with hxcpp..."
compile_started=$(date +%s)
"$HAXE_BIN" \
    -cp "$GENERATED_DIR" \
    -cp "$WORK_DIR/source" \
    --cpp "$WORK_DIR/cpp" \
    -main CppLinkCaller \
    -D HXCPP_SILENT
echo "==> hxcpp compile and link took $(( $(date +%s) - compile_started ))s"

echo "==> Running the linked program..."
LD_LIBRARY_PATH="$FFI_LIBRARY_DIR${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$WORK_DIR/cpp/CppLinkCaller"
echo "==> hxcpp link check took $(( $(date +%s) - started ))s"
