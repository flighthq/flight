#!/usr/bin/env bash
# Linux, .NET 10 SDK and GLX (Xvfb with Mesa is sufficient).
# Add --window to exercise the foreign loop or --cost for the local timings.
set -euo pipefail
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
mkdir -p "$target"
target=$(cd "$target" && pwd)
out="$target/csharp"
lib="$target/debug"
mkdir -p "$out"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export DOTNET_CLI_TELEMETRY_OPTOUT=1
cargo build --locked -p flight-bindgen -p flight-ffi \
    --features flight-ffi/host-canvas,flight-ffi/host-headless,flight-ffi/host-sdl \
    --message-format=json-render-diagnostics >"$out/build.jsonl"
ffi=$(python3 - "$out/build.jsonl" <<'PY'
import json, pathlib, sys
with open(sys.argv[1]) as stream:
    dirs = [row["out_dir"] for row in map(json.loads, stream)
            if row["reason"] == "build-script-executed"
            and (pathlib.Path(row["out_dir"]) / "flight_ffi.h").is_file()]
if len(dirs) != 1:
    sys.exit(f"Expected one current flight-ffi header, found {dirs}")
print(dirs[0])
PY
)
"$lib/flight-offsets" --enums >"$out/enums"
inputs=(--ffi-dir "$ffi" --enums "$out/enums")
"$lib/flight-bindgen" --target model "${inputs[@]}" --out "$out/model"
"${CC:-cc}" -I"$ffi" "$out/model/flight_layout.c" -o "$out/layout"
"$out/layout" >"$out/offsets"
"$lib/flight-bindgen" --target csharp "${inputs[@]}" --offsets "$out/offsets" --out "$out/generated"

tests=crates/flight-bindgen/tests/csharp
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
"${CC:-cc}" -I"$ffi" -DFLIGHT_HOST_CANVAS "$tests/reference.c" -L"$lib" -lflight_ffi -o "$out/reference"
"$out/reference" "$out/frame"
dotnet build "$tests/Scenarios.csproj" -c Release --artifacts-path "$out/artifacts" \
    -p:BindingDir="$out/generated" -p:UseSharedCompilation=false
display=()
if [[ -z "${DISPLAY:-}" ]]; then
    display=(xvfb-run -a)
    export SDL_VIDEO_DRIVER=x11 LIBGL_ALWAYS_SOFTWARE=1
fi
run=("${display[@]}" dotnet "$out/artifacts/bin/Scenarios/release/Scenarios.dll" "$lib/libflight_ffi.so")
"${run[@]}" "$out/frame"
for mode in "$@"; do
    case "$mode" in
        --window) "${run[@]}" window ;;
        --cost)
            "${CC:-cc}" -O2 -fPIC -shared -I"$ffi" "$tests/cost.c" -L"$lib" -lflight_ffi -o "$out/cost.so"
            "${run[@]}" cost "$out/cost.so"
            ;;
        *) echo "Unknown option $mode" >&2; exit 2 ;;
    esac
done
