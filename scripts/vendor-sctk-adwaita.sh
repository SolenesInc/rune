#!/usr/bin/env bash
# Re-makes vendor/sctk-adwaita: the sctk-adwaita crate exactly as published on crates.io at
# <version>, plus vendor/sctk-adwaita.patch (the window decorations draw from one pool reserved up
# front instead of one that grows as they draw: WSLg's compositor, Weston 9 with its pixman renderer,
# crashed when a pool grew under a buffer it held). winit builds sctk-adwaita for a Wayland window's
# decorations; run this when winit moves to another sctk-adwaita, then build: a patch that no longer
# applies fails here, and the change goes back in by hand. If upstream sctk-adwaita takes the change,
# delete vendor/sctk-adwaita and its `[patch.crates-io]` entry instead.
# Usage: scripts/vendor-sctk-adwaita.sh <version>     e.g. scripts/vendor-sctk-adwaita.sh 0.10.1
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
version="${1:?usage: scripts/vendor-sctk-adwaita.sh <version>}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "https://static.crates.io/crates/sctk-adwaita/sctk-adwaita-$version.crate" -o "$tmp/crate.tar.gz"
tar -xzf "$tmp/crate.tar.gz" -C "$tmp"
rm -rf vendor/sctk-adwaita
mv "$tmp/sctk-adwaita-$version" vendor/sctk-adwaita
git apply --directory=vendor/sctk-adwaita vendor/sctk-adwaita.patch
echo "vendor/sctk-adwaita: sctk-adwaita $version + vendor/sctk-adwaita.patch"
