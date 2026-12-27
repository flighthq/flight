#!/usr/bin/env bash
# Linux release proof. Use xvfb-run -a bash scripts/check-go-bindings.sh --window --cost locally.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
features=caller-wgpu,native,host-audiotoolbox,host-gstreamer,host-headless,host-media-foundation,host-mediacodec,host-openal,host-videotoolbox,host-winit
cargo build --locked -p flight-ffi --features "$features" --message-format=json-render-diagnostics > "$work/build.jsonl"
# Resolve both paths from this invocation, even when CARGO_TARGET_DIR is shared.
readarray -t paths < <(python3 - "$work/build.jsonl" <<'PY'
import json, pathlib, sys
messages = [json.loads(line) for line in open(sys.argv[1])]
ffi, = [m['out_dir'] for m in messages if m['reason'] == 'build-script-executed' and '/flight-ffi#' in m['package_id']]
offsets, = [m['executable'] for m in messages if m['reason'] == 'compiler-artifact' and m['target']['name'] == 'flight-offsets']
print(ffi)
print(pathlib.Path(offsets).parent)
PY
)
ffi=${paths[0]}
lib=${paths[1]}
"$lib/flight-offsets" --enums > "$work/enums.tsv"
cargo run --locked -p flight-bindgen -- --target model --out "$work" --ffi-dir "$ffi" --enums "$work/enums.tsv"
cc -I"$ffi" "$work/flight_layout.c" -o "$work/probe"
"$work/probe" > "$work/layout.json"
cargo run --locked -p flight-bindgen -- --target go --out "$work/go" --ffi-dir "$ffi" --enums "$work/enums.tsv" --offsets "$work/layout.json"
# A newly declared host guard must be covered by the validation feature set.
sed -n '/^pub const HOST_SECTION_GUARDS/,/^];/p' crates/flight-bindgen/src/ffi_surface.rs |
    grep -o '"FLIGHT_[A-Z0-9_]*"' | tr -d '"' | LC_ALL=C sort > "$work/declared"
tr ',' '\n' < "$work/go/guards.txt" | LC_ALL=C sort > "$work/generated"
diff -u "$work/declared" "$work/generated"
tests=crates/flight-bindgen/tests/go
cc -Werror -DFLIGHT_HOST_HEADLESS -I"$ffi" "$tests/reference.c" -L"$lib" -Wl,-rpath,"$lib" -lflight_ffi -o "$work/reference"
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-$work}
"$work/reference" > "$work/reference.bin"
mkdir "$work/go/cmd"
cp "$tests/main.go" "$work/go/cmd/"
cd "$work/go"
export CGO_ENABLED=1 CGO_LDFLAGS="-L$lib -Wl,-rpath,$lib"
tags=$(cat guards.txt)
go build -tags "$tags" -o consumer ./cmd
go vet -tags "$tags" ./...
./consumer "$work/reference.bin" "$@"
