#!/usr/bin/env bash
# Runs one step of the fork tests workflow on the machine it runs on, so what the workflow runs is
# written once, here:
#   scripts/ci.sh suite                  upstream's tests of the crates the fork changes, through
#                                        scripts/test.sh, which skips the tests FORK.md lists as
#                                        upstream's failing tests
#   scripts/ci.sh suite --upstream-red   only those listed tests (scripts/test.sh --upstream-red)
#   scripts/ci.sh fork                   the fork's tests (scripts/fork-tests.sh), with the fork's
#                                        GUI suites run on macOS
# The workflow runs the two steps under these names, and attn's scripts/rune-bump runs the same two
# in a macOS VM when GitHub gives the macOS job no runner. rune's own unit tests are left out:
# building them peaks at 25.8 GB, and GitHub's Linux runner has 16.
set -euo pipefail
cd "$(dirname "$0")/.."

usage() { echo "usage: scripts/ci.sh suite [--upstream-red] | fork" >&2; exit 2; }

# rune's test targets, less those that build its unit tests (their file includes ../src).
rune_targets=()
for name in $(grep -A1 '^\[\[test\]\]' crates/rune/Cargo.toml | sed -n 's/^name = "\(.*\)"$/\1/p'); do
  grep -qs '\.\./src' "crates/rune/tests/$name.rs" || rune_targets+=(--test "$name")
done

suite() {
  local status=0
  scripts/test.sh "$@" -p rune "${rune_targets[@]}" --no-fail-fast -- --test-threads=1 || status=1
  scripts/test.sh "$@" -p rune-kit -p rune-mermaid --test '*' \
    --features rune-kit/code-editor,rune-kit/markdown,rune-kit/mermaid --no-fail-fast -- --test-threads=1 || status=1
  scripts/test.sh "$@" -p rune-motion --test '*' --no-fail-fast -- --test-threads=1 || status=1
  scripts/test.sh "$@" -p rune-core -p rune-edit -p rune-el -p rune-host -p rune-kit-core -p rune-layout -p rune-markdown \
    -p rune-mermaid -p rune-motion -p rune-runtime -p rune-runtime-a11y -p rune-runtime-paint -p rune-text -p rune-text-raster -p rune-window --lib \
    --features rune-host/test-hooks,rune-kit-core/markdown,rune-kit-core/mermaid --no-fail-fast -- --test-threads=1 || status=1
  return $status
}

case "$*" in
  suite | "suite --upstream-red")
    shift
    suite "$@" ;;
  fork)
    [ "$(uname -s)" != Darwin ] || export RUNE_GUI_TESTS=1
    exec scripts/fork-tests.sh --test-threads=1 ;;
  *) usage ;;
esac
