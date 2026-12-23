# SolenesInc/rune, on upstream

This is attn's own Rune: upstream [anomalyco/rune](https://github.com/anomalyco/rune)'s
`dev` with only the changes attn needs and upstream lacks. This branch starts from upstream
`080b6271e3f0d3e15b2d7c0a718265217a6a8084`; `git diff 080b6271e` is the whole difference.

A change belongs here only when an app cannot do the job through Rune's public API or the raw
window handle. Remove it, with its tests, once upstream makes it unneeded.

The fork's tests are its ledger. Each change comes with the tests that fail without it, and every
test the fork adds has `fork_` in its path: it sits in a file named `fork_*.rs`, or, inside one of
upstream's test modules, its function is named `fork_*`. `scripts/fork-tests.sh` runs them all, and
`scripts/fork-tests.sh --list` lists them.

The code sits in files of its own, named `fork` or `fork_*` where the name would not say it, so a
merge of upstream meets as few of the fork's lines as Rust allows.

`vendor/luau0-src` is not Rune's: attn's Luau host builds with it (see `Cargo.toml`).

The `fork tests` workflow (`.github/workflows/fork-tests.yml`) runs upstream's tests of the crates
the fork changes, then the fork's own, on Linux and macOS.

## Upstream's failing tests

Upstream's own tests that fail at the base commit alone, with no code of the fork involved, on the
platform the row names. `scripts/test.sh` skips the tests listed for the platform it runs on, so a
green run means that nothing of the fork's is broken. A test whose path contains `fork_` guards a
change of the fork, and `scripts/test.sh` refuses one here.

A row names one test: a unit test by its path in its crate's lib, followed by the crate in
parentheses, such as `(rune-kit-core)`, or an integration test as
`crates/<crate>/tests/<path>.rs::<test>`. Then the platform where it fails, `Linux` or `macOS`,
the upstream commit where it fails alone, and the run that shows it. The runner skips by name, as
`cargo test -- --skip` does, so a listed name also skips each test whose name contains it.

`scripts/ci.sh suite --upstream-red` runs only the listed tests and fails when one of them passes or
does not run. The workflow runs it when started with `upstream_red`. Each merge of upstream runs it
and removes the rows of the tests that pass again.

| Test | Platform | Fails alone at upstream | Run |
|---|---|---|---|
