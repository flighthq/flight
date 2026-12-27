#!/usr/bin/env bash
set -euo pipefail

# Proves that a crate outside the workspace can be compiled into one library with Flight: builds the
# add-on fixture (crates/flight-ffi/tests/addon_fixture) against flight-ffi by path, runs a strict C
# program that calls stock and add-on functions against its shared and its static library, and fails
# when either library is missing a symbol the stock library exports.
#
# Usage: scripts/check-addon-seam.sh [--native]
#
# --native builds both sides with every built-in host and lends live hosts, windows and render states
# through the seam, so it needs a display (xvfb-run) and a software Vulkan driver. The default build
# takes no features. Linux.

REPO_DIR="$(cd "$(dirname "$0")/.." && pwd)"
FIXTURE_DIR="$REPO_DIR/crates/flight-ffi/tests/addon_fixture"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_DIR/target}"
FEATURES=()
SECTIONS=()
LENDING_FUNCTIONS=2
if [ "${1:-}" = --native ]; then
    FEATURES=(--features native)
    LENDING_FUNCTIONS=10
    for section in NATIVE_LOOP GL HOST_HEADLESS HOST_SDL HOST_SDL_SERVICES HOST_TEXT HOST_WINIT; do
        SECTIONS+=("-DFLIGHT_$section")
    done
elif [ $# -ne 0 ]; then
    echo "Usage: $0 [--native]" >&2
    exit 2
fi

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

# Prints the path of the first artifact of a Cargo JSON message stream that ends in $1.
artifact() { grep -o "\"[^\"]*/$1\"" "$WORK_DIR/messages.json" | tr -d '"' | tail -n 1; }
shared_symbols() { nm -D --defined-only "$1" | awk '{ print $NF }' | sort -u; }
# A static library also holds Rust's own mangled symbols; the C surface is the flight_ prefix.
static_symbols() { nm -g --defined-only "$1" 2>/dev/null | awk 'NF == 3 && $3 ~ /^flight_/ { print $3 }' | sort -u; }
# Runs the C program linked against library $1. The windows open on X11, the display xvfb-run gives.
run_program() {
    env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "$WORK_DIR/$1"
    echo "$1: the C program passed"
}

cd "$REPO_DIR"
cargo build --package flight-ffi --lib "${FEATURES[@]}" --target-dir "$TARGET_DIR" \
    --message-format=json-render-diagnostics > "$WORK_DIR/messages.json"
shared_symbols "$(artifact libflight_ffi.so)" > "$WORK_DIR/stock.shared"
static_symbols "$(artifact libflight_ffi.a)" > "$WORK_DIR/stock.static"
HEADER_DIR="$(grep '"reason":"build-script-executed"' "$WORK_DIR/messages.json" \
    | grep 'crates/flight-ffi#' | grep -o '"out_dir":"[^"]*"' | cut -d'"' -f4 | tail -n 1)"
test -f "$HEADER_DIR/flight_ffi.h"

# The fixture is its own workspace, so it takes the repository's locked dependency versions from a
# copy, which Cargo trims to the fixture's graph and .gitignore keeps out of the tree.
cp Cargo.lock "$FIXTURE_DIR/Cargo.lock"
cargo build --manifest-path "$FIXTURE_DIR/Cargo.toml" "${FEATURES[@]}" --target-dir "$TARGET_DIR" \
    --message-format=json-render-diagnostics > "$WORK_DIR/messages.json"
SHARED="$(artifact libaddon_fixture.so)"
STATIC="$(artifact libaddon_fixture.a)"
shared_symbols "$SHARED" > "$WORK_DIR/addon.shared"
static_symbols "$STATIC" > "$WORK_DIR/addon.static"

status=0
for kind in shared static; do
    count="$(wc -l < "$WORK_DIR/stock.$kind")"
    # An empty stock list would make the comparison pass without comparing anything.
    if [ "$count" -lt 1000 ]; then
        echo "only $count stock $kind symbols were read" >&2
        exit 1
    fi
    comm -23 "$WORK_DIR/stock.$kind" "$WORK_DIR/addon.$kind" > "$WORK_DIR/missing"
    if [ -s "$WORK_DIR/missing" ]; then
        echo "the add-on's $kind library is missing $(wc -l < "$WORK_DIR/missing") stock symbols:" >&2
        head -n 20 "$WORK_DIR/missing" >&2
        status=1
    else
        echo "$kind: all $count stock symbols are exported"
    fi
done

CFLAGS=(-std=c11 -Wall -Wextra -Wpedantic -Werror "-I$HEADER_DIR"
    "-DADDON_FIXTURE_LENDING_FUNCTIONS=$LENDING_FUNCTIONS"
    "-DADDON_FIXTURE_STORAGE=\"$WORK_DIR/storage\"" "${SECTIONS[@]}")
"${CC:-cc}" "${CFLAGS[@]}" "$FIXTURE_DIR/addon_fixture.c" -o "$WORK_DIR/shared" \
    "$SHARED" "-Wl,-rpath,$(dirname "$SHARED")"
mkdir "$WORK_DIR/storage"
run_program shared
NATIVE_LIBS="$(cargo rustc --manifest-path "$FIXTURE_DIR/Cargo.toml" "${FEATURES[@]}" \
    --target-dir "$TARGET_DIR" --crate-type staticlib -- --print native-static-libs 2>&1 \
    | sed -n 's/.*native-static-libs: //p' | tail -n 1)"
# shellcheck disable=SC2086 # a list of linker flags
"${CC:-cc}" "${CFLAGS[@]}" "$FIXTURE_DIR/addon_fixture.c" -o "$WORK_DIR/static" "$STATIC" $NATIVE_LIBS
run_program static
exit "$status"
