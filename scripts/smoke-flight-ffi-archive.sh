#!/usr/bin/env bash
set -euo pipefail

archive=$1
consumer=$2
if command -v cargo >/dev/null || command -v rustc >/dev/null; then
  echo 'The archive smoke test requires an environment without Rust.' >&2
  exit 1
fi

work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir" --strip-components=1
cd "$work_dir"
export PKG_CONFIG_LIBDIR="$work_dir/lib/pkgconfig"
unset PKG_CONFIG_PATH

shopt -s nullglob
software_icds=(/usr/share/vulkan/icd.d/lvp_icd*.json)
if [[ ${#software_icds[@]} != 1 ]]; then
  echo 'Expected one Mesa lavapipe ICD for the archive smoke test.' >&2
  exit 1
fi
export VK_DRIVER_FILES=${software_icds[0]}
export WGPU_BACKEND=vulkan
export XDG_RUNTIME_DIR="$work_dir/runtime"
mkdir -m 700 "$XDG_RUNTIME_DIR"

cat > scene.svg <<'EOF'
<svg xmlns="http://www.w3.org/2000/svg" width="48" height="32"><rect x="2" y="2" width="12" height="10" fill="#ff0000"/><rect x="20" y="8" width="16" height="14" fill="#00ff00"/></svg>
EOF

cflags=$(pkg-config --cflags flight-ffi)
shared_flags=$(pkg-config --libs flight-ffi)
static_flags=$(pkg-config --static --libs flight-ffi)
static_library=$(pkg-config --variable=staticlib flight-ffi)
test -f "$static_library"
read -r -a cflags <<< "$cflags"
read -r -a shared_flags <<< "$shared_flags"
read -r -a static_flags <<< "$static_flags"
static_link=false
for index in "${!static_flags[@]}"; do
  if [[ ${static_flags[index]} == -lflight_ffi ]]; then
    static_flags[index]="$static_library"
    static_link=true
  fi
done
test "$static_link" = true

cc -std=c11 -Wall -Wextra -Wpedantic -Werror "${cflags[@]}" -c "$consumer" -o headless_render.o
cc headless_render.o "${shared_flags[@]}" -o headless_shared
cc headless_render.o "${static_flags[@]}" -o headless_static

export LD_LIBRARY_PATH="$work_dir/lib"
for variant in shared static; do
  output=$("./headless_$variant" scene.svg "$variant.rgba")
  printf '%s (%s link)\n' "$output" "$variant"
  [[ $output == 'flight-ffi headless render: ok' ]]
done

python3 - <<'PY'
from pathlib import Path

for variant in ("shared", "static"):
    rgba = Path(f"{variant}.rgba").read_bytes()
    if len(rgba) != 48 * 32 * 4:
        raise SystemExit(f"{variant} render has the wrong size")
    for x, y, expected in ((12, 9, b"\xff\x00\x00\xff"), (32, 18, b"\x00\xff\x00\xff"), (0, 0, bytes(4))):
        start = (y * 48 + x) * 4
        if rgba[start:start + 4] != expected:
            raise SystemExit(f"{variant} render has an unexpected pixel at ({x}, {y})")
PY
