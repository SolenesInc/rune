#!/usr/bin/env bash
# Runs the fork's tests, which are its ledger (FORK.md): every test whose path contains `fork_`, in
# each integration test target that holds a fork_*.rs file, through scripts/test.sh. Arguments go to
# the test binaries after the filter: `--list` lists the tests, and scripts/ci.sh and attn's
# scripts/rune-bump pass `--test-threads=1`.
#
# It builds those targets alone. rune's unit tests, which `--tests` would build too, peak at 25.8 GB.
set -euo pipefail
cd "$(dirname "$0")/.."

inside="$(git grep -l -F '#[test]' -- 'crates/*/src/*fork_*.rs' || true)"
[ -z "$inside" ] || { printf 'fork-tests: move these tests to crates/<crate>/tests, where this script runs them:\n%s\n' "$inside" >&2; exit 1; }

targets="$(git ls-files -- crates | sed -nE \
  -e 's#^crates/([^/]+)/tests/(fork_[^/]+)\.rs$#\1 \2#p' \
  -e 's#^crates/([^/]+)/tests/([^/]+)/(.*/)?fork_[^/]+\.rs$#\1 \2#p' | sort -u)"
[ -n "$targets" ] || { echo "fork-tests: no crate holds a fork_*.rs test" >&2; exit 1; }

args=(--features rune-kit/markdown,rune-kit/mermaid)
while read -r crate target; do args+=(-p "$crate" --test "$target"); done <<<"$targets"
exec scripts/test.sh "${args[@]}" -- fork_ "$@"
