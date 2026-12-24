#!/usr/bin/env bash
set -euo pipefail

# Validates that the generated Haxe bindings type-check cleanly on all targets.
#
# Generates into a temp directory, then runs haxe --no-output for HL, cpp, and JS.
#
# Usage: scripts/check-haxe-bindings.sh [--features <cargo-features> | --all-host-sections] [--cpp-link]
#
# With no argument the stock library (no host sections) is generated. `--all-host-sections`
# enables the flight-ffi features below and then requires every guard flight-bindgen declares in
# HOST_SECTION_GUARDS to have been written, so a guard no listed feature reaches fails the check
# instead of going unchecked.
#
# `--cpp-link` then compiles the same bindings to C++ with hxcpp and links them against the built
# library (scripts/check-haxe-cpp-link.sh), which catches what a type-check cannot: an hxcpp carrier
# that unifies in Haxe but is a C++ error. It needs hxcpp installed for haxelib.

# Together these enable every header section guard on Linux; the platform codec hosts load their
# frameworks at run time and build everywhere.
ALL_HOST_SECTION_FEATURES=caller-wgpu,native,host-audiotoolbox,host-gstreamer,host-headless,host-media-foundation,host-mediacodec,host-openal,host-videotoolbox,host-winit

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

GENERATE_ARGS=()
REQUIRE_ALL_HOST_SECTIONS=false
CPP_LINK=false
if [ $# -gt 0 ] && [ "${!#}" = --cpp-link ]; then
    CPP_LINK=true
    set -- "${@:1:$#-1}"
fi
if [ $# -eq 1 ] && [ "$1" = --all-host-sections ]; then
    GENERATE_ARGS=(--features "$ALL_HOST_SECTION_FEATURES")
    REQUIRE_ALL_HOST_SECTIONS=true
elif [ $# -eq 2 ] && [ "$1" = --features ] && [ -n "$2" ]; then
    GENERATE_ARGS=(--features "$2")
elif [ $# -ne 0 ]; then
    echo "Usage: $0 [--features <cargo-features> | --all-host-sections] [--cpp-link]" >&2
    exit 1
fi

"$SCRIPT_DIR/generate-haxe-bindings.sh" "$WORK_DIR/haxe" "${GENERATE_ARGS[@]}" 2>&1 | tee "$WORK_DIR/generate.log"

if [ "$REQUIRE_ALL_HOST_SECTIONS" = true ]; then
    echo "==> Checking every declared host section guard was generated..."
    DECLARED_GUARDS=$(sed -n '/^pub const HOST_SECTION_GUARDS/,/^];/p' \
        "$REPO_DIR/crates/flight-bindgen/src/ffi_surface.rs" | grep -o '"FLIGHT_[A-Z0-9_]*"' | tr -d '"')
    if [ -z "$DECLARED_GUARDS" ]; then
        echo "ERROR: could not read HOST_SECTION_GUARDS from flight-bindgen" >&2
        exit 1
    fi
    MISSING_GUARDS=0
    for guard in $DECLARED_GUARDS; do
        if ! grep -Eq "^wrote [0-9]+ $guard Haxe externs" "$WORK_DIR/generate.log"; then
            echo "ERROR: host section $guard was not generated; add its flight-ffi feature to ALL_HOST_SECTION_FEATURES" >&2
            MISSING_GUARDS=$((MISSING_GUARDS + 1))
        fi
    done
    if [ "$MISSING_GUARDS" -ne 0 ]; then
        exit 1
    fi
    echo "==> All $(echo "$DECLARED_GUARDS" | wc -w) declared host section guards generated."
fi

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

# The native bundle includes glsl-to-wgsl. Cargo accepts comma or whitespace separators.
if [[ ${GENERATE_ARGS[1]:-} =~ (^|[[:space:],])(native|glsl-to-wgsl)($|[[:space:],]) ]]; then
    for target in hl cpp; do
        haxe --no-output -cp "$WORK_DIR/haxe" \
            -cp "$REPO_DIR/crates/flight-bindgen/tests/fixtures" \
            "--$target" /dev/null -main GlslToWgslTypeCheck
    done
elif [ -f "$WORK_DIR/haxe/flight/GlslToWgsl.hx" ]; then
    echo "Unexpected GLSL translation bindings without glsl-to-wgsl" >&2
    exit 1
fi

# With the GL section generated, its scene 2D proxies must flow from create to prepare uncast.
if [ -f "$WORK_DIR/haxe/flight/HostGl.hx" ]; then
    for target in hl cpp; do
        echo "==> Type-checking GL proxies create to prepare on $target..."
        haxe --no-output \
            -cp "$WORK_DIR/haxe" \
            -cp "$REPO_DIR/crates/flight-bindgen/tests/fixtures" \
            "--$target" /dev/null \
            -main HostGlProxiesTypeCheck \
            2>&1
    done
fi

managed_flags=()
if grep -q "function beginWgpuCustomDraw(" "$WORK_DIR/haxe/flight/nativeapi/NativeBegin.hx"; then
    managed_flags=(-D flight_custom_draw)
fi
for target in hl cpp; do
    echo "==> Checking the managed native API on $target..."
    haxe --no-output -cp "$WORK_DIR/haxe" \
        -cp "$REPO_DIR/crates/flight-bindgen/tests/fixtures" \
        "--$target" /dev/null "${managed_flags[@]}" -main ManagedNativeTypeCheck
done

echo "==> All Haxe targets type-check passed."

if [ "$CPP_LINK" = true ]; then
    "$SCRIPT_DIR/check-haxe-cpp-link.sh" "$WORK_DIR/haxe" "${GENERATE_ARGS[@]}"
fi
