#!/usr/bin/env bash
# Runs the fork's tests, which are its ledger (FORK.md): every test whose path contains `fork_`, in
# each crate that holds one, through scripts/test.sh. Arguments go to the test binaries after the
# filter: `--list` lists the tests, and scripts/ci.sh and attn's scripts/rune-bump pass
# `--test-threads=1`.
set -euo pipefail
cd "$(dirname "$0")/.."

crates="$({ git ls-files -- crates | grep '/fork_' || true; git grep -l -E 'fn fork_[a-z0-9_]*\(\)' -- 'crates/*.rs' || true; } | cut -d/ -f2 | sort -u)"
[ -n "$crates" ] || { echo "fork-tests: no crate holds a test whose path contains fork_" >&2; exit 1; }

args=()
for crate in $crates; do
  args+=(-p "$(sed -n 's/^name = "\(.*\)"$/\1/p' "crates/$crate/Cargo.toml" | head -n 1)")
  [ "$crate" != rune-kit ] || args+=(--features rune-kit/markdown,rune-kit/mermaid)
done
exec scripts/test.sh "${args[@]}" --tests -- fork_ "$@"
