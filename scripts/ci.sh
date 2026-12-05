#!/usr/bin/env bash
# Runs one step of the fork tests workflow on the machine it runs on, so what the workflow runs is
# written once, here:
#   scripts/ci.sh suite                  the whole suite, through scripts/test.sh, which skips the
#                                        tests FORK.md lists as upstream's failing tests
#   scripts/ci.sh suite --upstream-red   only those listed tests (scripts/test.sh --upstream-red)
#   scripts/ci.sh fork                   the fork's tests (scripts/fork-tests.sh), with the fork's
#                                        GUI suites run on macOS
# The workflow runs the two steps under these names, and attn's scripts/rune-bump runs the same two
# in a macOS VM when GitHub gives the macOS job no runner. The suite builds every crate the fork step
# tests, so the fork step reuses its build: with rune-luau left out, cargo unified cc without
# `parallel` and parking_lot without `arc_lock`, and the fork step rebuilt the tree (25 minutes on
# the macOS runner).
set -euo pipefail
cd "$(dirname "$0")/.."

usage() { echo "usage: scripts/ci.sh suite [--upstream-red] | fork" >&2; exit 2; }
case "$*" in
  suite | "suite --upstream-red")
    shift
    exec scripts/test.sh "$@" -p rune -p rune-gpu -p rune-mermaid -p rune-kit -p rune-luau --features rune-kit/markdown,rune-kit/mermaid --no-fail-fast -- --test-threads=1 ;;
  fork)
    [ "$(uname -s)" != Darwin ] || export RUNE_GUI_TESTS=1
    exec scripts/fork-tests.sh --test-threads=1 ;;
  *) usage ;;
esac
