#!/usr/bin/env bash
set -euo pipefail

# Stamps every crate in the workspace to a single version — the Rust counterpart
# of `npm run version:packages`. Rewrites [workspace.package].version and every
# version = "..." on a flight-* path dependency, in the root and in each crate, then updates Cargo.lock.
#
# Usage: scripts/version-crates.sh <version>   (e.g. 0.7.0 or 0.7.0-next.42.gabc1234)

VERSION="${1:?usage: version-crates.sh <version>}"

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ROOT_TOML="$REPO_ROOT/Cargo.toml"

# Stamp [workspace.package].version
sed -i "s/^version = \"[^\"]*\"/version = \"$VERSION\"/" "$ROOT_TOML"

# Stamp the version of every flight-* path dependency (what cargo publish substitutes for the path).
# Most are in [workspace.dependencies], but host crates also name each other directly, and one left
# behind stops the whole workspace from resolving. These lines all look like:
#   flight-foo = { path = "crates/flight-foo", version = "0.6.0" }
sed -i -E "s/(flight-[a-z0-9-]+ = \{[^}]*version = \")[^\"]*(\")/\1$VERSION\2/g" "$ROOT_TOML" "$REPO_ROOT"/crates/*/Cargo.toml

# Record the new versions in Cargo.lock, leaving third-party crates as they were tested. This fails if
# the stamped workspace does not resolve.
cargo update --workspace --quiet --manifest-path "$ROOT_TOML"

echo "Stamped workspace to $VERSION"
