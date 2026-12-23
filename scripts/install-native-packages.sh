#!/usr/bin/env bash
set -euo pipefail

# Installs scripts/native-packages-linux.txt plus any packages named as arguments, with apt.
#
# Usage: scripts/install-native-packages.sh [extra-package...]
#
# Runs apt through sudo unless already root, so the same command serves a hosted runner and a container.

list="$(cd "$(dirname "$0")" && pwd)/native-packages-linux.txt"
mapfile -t packages < <(sed -e 's/#.*//' -e 's/[[:space:]]//g' "$list" | grep -v '^$')
if [ "${#packages[@]}" -eq 0 ]; then
    echo "ERROR: no packages listed in $list" >&2
    exit 1
fi

apt=(env DEBIAN_FRONTEND=noninteractive apt-get)
if [ "$(id -u)" -ne 0 ]; then
    apt=(sudo "${apt[@]}")
fi
"${apt[@]}" update
"${apt[@]}" install --no-install-recommends -y "${packages[@]}" "$@"
