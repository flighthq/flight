#!/usr/bin/env bash
set -euo pipefail

# Validates that the generated Haxe bindings type-check cleanly on all targets.
#
# Generates into a temp directory, then runs haxe --no-output for HL, cpp, and JS.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

"$SCRIPT_DIR/generate-haxe-bindings.sh" "$WORK_DIR/haxe"

# JavaScript-only facades are a compile error on every native target, and native-only host facades on
# JavaScript, by design; flight-bindgen lists each set so an include of the whole package leaves out the
# modules the target cannot have instead of tripping their guard.
facade_ignore_list() {
    if [ ! -f "$1" ]; then
        echo "ERROR: flight-bindgen did not write $1" >&2
        exit 1
    fi
    sed 's/.*/"&"/' "$1" | paste -sd, -
}
NATIVE_IGNORE=$(facade_ignore_list "$WORK_DIR/haxe/flight-js-only-facades.txt")
JS_IGNORE=$(facade_ignore_list "$WORK_DIR/haxe/flight-native-only-facades.txt")

echo "==> Type-checking HL target..."
haxe --no-output \
    -cp "$WORK_DIR/haxe" \
    --hl /dev/null \
    --macro "include(\"flight\", true, [\"flight._cpp\", \"flight._js\", \"flight.esm\"${NATIVE_IGNORE:+, $NATIVE_IGNORE}])" \
    2>&1

echo "==> Type-checking cpp target..."
haxe --no-output \
    -cp "$WORK_DIR/haxe" \
    --cpp /dev/null \
    --macro "include(\"flight\", true, [\"flight._hl\", \"flight._js\", \"flight.esm\"${NATIVE_IGNORE:+, $NATIVE_IGNORE}])" \
    2>&1

echo "==> Type-checking JS/ESM target..."
haxe --no-output \
    -cp "$WORK_DIR/haxe" \
    --js /dev/null \
    -D flight_esm \
    --macro "include(\"flight\", true, [\"flight._hl\", \"flight._cpp\"${JS_IGNORE:+, $JS_IGNORE}])" \
    2>&1

echo "==> All Haxe targets type-check passed."
