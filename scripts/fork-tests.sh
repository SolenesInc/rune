#!/usr/bin/env bash
# Runs the fork's tests, which are its ledger (FORK.md): every test whose path contains `fork_`, in
# each crate that holds one, through scripts/test.sh. Arguments go to the test binaries after the
# filter: `--list` lists the tests, and attn's scripts/rune-bump passes `--test-threads=1`.
#
# scripts/fork-tests.sh --no-run builds the test binaries instead and prints each as
# `<package dir> <executable>`, for a machine that runs them without cargo, such as the macOS VM
# attn's scripts/rune-bump uses. Run each from its package dir with the filter `fork_`.
set -euo pipefail
cd "$(dirname "$0")/.."

crates="$({ git ls-files -- crates | grep '/fork_' || true; git grep -l -E 'fn fork_[a-z0-9_]*\(\)' -- 'crates/*.rs' || true; } | cut -d/ -f2 | sort -u)"
[ -n "$crates" ] || { echo "fork-tests: no crate holds a test whose path contains fork_" >&2; exit 1; }

args=()
for crate in $crates; do
  args+=(-p "$(sed -n 's/^name = "\(.*\)"$/\1/p' "crates/$crate/Cargo.toml" | head -n 1)")
  [ "$crate" != rune-kit ] || args+=(--features rune-kit/markdown,rune-kit/mermaid)
done
if [ "${1-}" = --no-run ]; then
  cargo test "${args[@]}" --tests --no-run --message-format=json |
    sed -nE '/"test":true/s/.*"manifest_path":"([^"]*)\/Cargo\.toml".*"executable":"([^"]*)".*/\1 \2/p'
  exit
fi
exec scripts/test.sh "${args[@]}" --tests -- fork_ "$@"
