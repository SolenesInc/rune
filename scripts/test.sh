#!/usr/bin/env bash
# Runs `cargo test` with the given arguments, skipping the tests FORK.md lists under "Upstream's
# failing tests" for the platform it runs on. AGENTS.md, the fork tests workflow and attn's
# scripts/rune-bump run the fork's tests through it, so a change to how tests run is made once, here.
#
# scripts/test.sh --upstream-red <arguments> runs only the listed tests, with the same arguments,
# prints whether each still fails, and exits 1 when one passes or does not run: its row goes.
set -euo pipefail

case "$(uname -s)" in
  Darwin) platform=macOS ;;
  *) platform="$(uname -s)" ;;
esac

# The rows the arguments can run: a unit test's with --lib, an integration test's with --test.
kind=
for arg in "$@"; do case "$arg" in --lib | --test) kind="$arg" ;; esac; done

upstream_red() {
  awk -F'|' -v platform="$platform" -v kind="$kind" '
    /^## / { inside = $0 == "## Upstream'"'"'s failing tests"; table = 0; next }
    !inside || !/^\|/ { next }
    /^\|[- |]*$/ { table = 1; next }
    !table { next }
    {
      if (!match($2, /`[^`]+`/)) next
      test = substr($2, RSTART + 1, RLENGTH - 2)
      if (index(test, "fork_")) {
        print "FORK.md lists " test " as upstream'"'"'s, but a test whose path holds fork_ guards a fix in the fork" > "/dev/stderr"
        refused = 1
      }
      row_platform = $3; gsub(/^ +| +$/, "", row_platform)
      if (row_platform != platform) next
      if (kind == "--lib" && test ~ /^crates\// || kind == "--test" && test !~ /^crates\//) next
      if (test ~ /^crates\//) {
        name = index(test, "::") ? substr(test, index(test, "::") + 2) : ""
        n = split(substr(test, 1, length(test) - length(name) - (name == "" ? 3 : 5)), part, "/")
        module = ""
        for (i = 5; i <= n; i++) if (!(i == 5 && n == 5 && part[i] == "main")) module = module (module == "" ? "" : "::") part[i]
        test = module (module != "" && name != "" ? "::" : "") name
      }
      print test
    }
    END { exit refused }
  ' "$(dirname "$0")/../FORK.md"
}

listed="$(upstream_red)"
tests=()
while IFS= read -r test; do [ -z "$test" ] || tests+=("$test"); done <<<"$listed"

if [ "${1-}" != --upstream-red ]; then
  skips=()
  for test in ${tests[@]+"${tests[@]}"}; do skips+=(--skip "$test"); done
  separated=false
  for arg in "$@"; do [ "$arg" != -- ] || separated=true; done
  $separated || set -- "$@" --
  exec cargo test "$@" ${skips[@]+"${skips[@]}"}
fi
shift

if [ ${#tests[@]} -eq 0 ]; then
  echo "FORK.md lists no upstream-red tests for $platform"
  exit 0
fi

cargo_args=() test_args=() separated=false
for arg in "$@"; do
  if $separated; then test_args+=("$arg")
  elif [ "$arg" = -- ]; then separated=true
  else cargo_args+=("$arg")
  fi
done
case " ${cargo_args[*]-} " in *" --no-fail-fast "*) ;; *) cargo_args+=(--no-fail-fast) ;; esac

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
cargo test ${cargo_args[@]+"${cargo_args[@]}"} -- ${test_args[@]+"${test_args[@]}"} --exact "${tests[@]}" 2>&1 | tee "$log" || true

status=0
echo
echo "Upstream-red tests on $platform:"
outcome() { awk -v test="$1" '$1 == "test" && $2 == test { print $NF; exit }' "$log"; }
for test in "${tests[@]}"; do
  case "$(outcome "$test")" in
    FAILED) echo "  still failing  $test" ;;
    ok)
      echo "  passes again   $test"
      status=1
      ;;
    *)
      echo "  did not run    $test"
      status=1
      ;;
  esac
done
exit $status
