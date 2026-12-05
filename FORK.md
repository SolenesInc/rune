# SolenesInc/rune

This is attn's own Rune: upstream [anomalyco/rune](https://github.com/anomalyco/rune)'s
`dev` with the changes attn needs. Apps pin revisions of `main`, which is never
rebased or force-pushed. Upstream's `dev` reaches `main` by a merge through a
branch, and the merge base of the two says what has been taken. attn's
`docs/internal/rune-fork.md` has the rules.

A change belongs here only when an app cannot do the job through Rune's public
API or the raw window handle. Remove it, with its tests, once upstream makes it
unneeded.

The fork's tests are its ledger. Each change comes with the tests that fail
without it, and every test the fork adds has `fork_` in its path: it sits in a
file named `fork_*.rs`, such as a `fork_tests.rs` module beside the code, or,
inside one of upstream's test modules, its function is named `fork_*`. An
upstream test that passes only because of a fork change is renamed the same way.
`scripts/fork-tests.sh` runs them all, and `scripts/fork-tests.sh --list` lists
them. attn's `scripts/rune-bump` runs them before it moves `main`, and refuses a
commit that changes `crates/` and adds or changes no fork test, unless it is a
merge, a commit of upstream's `dev`, or a refit after a merge of upstream's
`dev`. Until `b5ea99ec5` this file kept a table of the changes; its history has
it.

## Upstream's failing tests

Upstream's own tests that fail at its `dev` alone, with no code of the fork
involved, on the platform the row names. `scripts/test.sh` skips the tests listed
for the platform it runs on, so a green `fork tests` run means that nothing of the
fork's is broken. A test attn needs is not listed here: the fork fixes it. Nor is
a test whose path contains `fork_`, which guards a fix of the fork:
`scripts/test.sh` refuses one.

A row names one test: a unit test by its path in its crate's lib, followed by
the crate in parentheses when it is not `rune`, such as `(rune-kit)`, or an
integration test as `crates/<crate>/tests/<path>.rs::<test>`. Then the platform
where it fails, `Linux` or `macOS`, the upstream commit where it fails alone, and
the run that shows it. The runner skips by name, as `cargo test -- --skip` does,
so a listed name also skips each test whose name contains it.

`scripts/test.sh --upstream-red <arguments>` runs only the tests listed for its
platform and fails when one of them passes or does not run. The `fork tests`
workflow runs it when started with `upstream_red`, on the runners whose runs the
rows cite. Each sync runs it and removes the rows of the tests that pass again.

| Test | Platform | Fails alone at upstream | Run |
|---|---|---|---|
| `runtime::tests::one_snap::large_heading_glides_horizontally_within_a_phase` | macOS | `40eb4ae5b` | [47319704270](https://github.com/SolenesInc/rune/actions/runs/47319704270) |
| `runtime::tests::text_glide::text_glides_with_its_box` | macOS | `40eb4ae5b` | [47319704270](https://github.com/SolenesInc/rune/actions/runs/47319704270) |
| `render::device::limits_tests::gpu_limits_reach_offscreen_device_and_invalidate_parked_gpu` | macOS | `fc3989d7a` | [47495982403](https://github.com/SolenesInc/rune/actions/runs/47495982403) |
| `runtime::key_capture_tests::text_focused_reports_in_key_modifier_pointer_poll_and_update_handlers` | macOS | `fc3989d7a` | [47495982403](https://github.com/SolenesInc/rune/actions/runs/47495982403) |
| `platform::layer_shell::keys_tests::xkb_virtual_modifiers_distinguish_super_hyper_and_meta_in_layer_shell` | Linux | `40eb4ae5b` | [47143120837](https://github.com/SolenesInc/rune/actions/runs/47143120837) |

## Not carried over

`main` was rebuilt on upstream's `dev` at `13a562d91`, taking only the rows
attn's build and tests asked for. The ledger before the rebuild, with every row
it lists, and each row's code, stay at `356148e63`, the first parent of the
rebuild's merge. When attn needs one of those rows again, port its final form
from there.

Dropped when the fork moved to upstream `f3ab74c1`:

- `RUNE_DESKTOP_FRAME_LOG` from `lens-fixes`: upstream's `--desktop --trace FILE`
  writes each frame's `cpu_ms`.

Dropped when the fork was rebuilt on upstream `13a562d91`:

- The macOS app menu named from the bundle (`cf87afc7`): upstream's
  `native_menu::default_macos::app_name` (`e7c7c2f2`) takes `CFBundleDisplayName`,
  then `CFBundleName`, then the process name, and relabels winit's own About,
  Hide and Quit items with it.
- `Menu::label` naming an open rune-kit menu for accessibility (`fbc28a8a`):
  upstream's `Menu::label` (`cd4ad9a70`). The fork's test passes against it.
- A live-only key in a view without live values leaving a frame owed
  (`84a4e19b`, `751df858`): upstream's live-only lane (`91474e38`). The fork's
  test passes against it.
- `El::pointer_buttons([Secondary])` taking the secondary button's press, drag and
  release, and `Tx::pointer_held` (`c50eb72d`), with the window's right button
  routed to it (`24172345`): upstream's secondary drags (`c93165143`), which the
  window's `secondary_down` reaches, and `PointerEvent::pressing`. The fork's
  tests pass against them with `p.pressing` for `tx.pointer_held()`, except that
  upstream also opens the element's own `on_secondary_press` for a right click
  within the click slop, where the fork opened none.
- `App::headless_runtime` hearing the held modifiers (`f89fb147`): upstream's
  `RuntimeConfig` installs `on_modifiers` (`364067252`). The fork's test passes
  against it.
- Left: `scripts/host-reads.sh`, which failed on a host read under `runtime/` or
  `text/` outside `scripts/host-read-files.txt` (from the `KeyPlatform` row).
  Upstream keeps Windows and Linux OS code in those files (92 reads at the base),
  so a file list cannot tell them from a behaviour branch; `platform_override.rs`
  checks the branches a run acts on.
- `ScrollBarStyle::both_ways` (fork main's row 110): upstream's
  `ScrollBar::scroll_bars_xy_styled` puts a vertical and a horizontal bar on one viewport and
  leaves the corner between them; the fork's
  `a_viewport_scrolling_both_ways_carries_both_bars_and_leaves_the_corner_between_them` passes
  against it. `ScrollBarStyle::inside` stays, as upstream has it.
- `ScrollBarStyle::always` (fork main's row 90): upstream's `ScrollBarStyle::always_visible`.
  The fork's `an_always_shown_bar_stays_up_at_rest_under_every_system_setting` passes against
  it (`rune-kit/src/scroll_bar/always_visible_tests.rs`).
- `Sequence::repeat` (fork main's row 113): upstream's `Sequence::repeating`. The fork's
  `a_repeating_sequence_bounces_every_lap_without_commits_and_cools_to_rest_when_dropped`
  passes against it (`runtime/tests/sequence_repeating.rs`).
- `Tx::focus_within()` with no key, from the press-within row (fork main's row 21):
  upstream's `Tx::focus_within(key)` answers inside `on_press_within` after the press moved
  the focus, and the row's focus test passes with the element's key.
- `Markdown::id` (fork main's row 107): upstream keeps each wide block's scroll bar by its
  element path, and the fork's test that each wide block keeps its own bar passes without it.
- The block margins of fork main's row 95 (`paragraph_margin`, `list_margin`,
  `quote_margin`, `rule_margin`): upstream's margin builders, which take a top and a bottom.
- The modal press-through of fork main's row 33 in upstream's `pointer/claim.rs`, which the
  merge of upstream `7515dc393` extended there: no app or kit element combines
  `claims_drag_axis` with `modal_press_through`, and the row's
  `runtime::tests::modal_press_through` tests pass with upstream's `allowed`.
- Left: `list_tabular_figures` (fork main's row 95). Upstream always sets ordered list
  numbers in tabular figures, so nothing turns it on, and the fork's test of it is not ported.
- Left: an alert's bar running the whole height of its box (fork main's row 92). Upstream
  draws no GFM alerts.
- Left: the `<details>`/`<summary>` source map of fork main's row 179 and its drawn-text
  test, which reads the fork's `Markdown::drawn`. attn's annotations in a `<summary>` wait on
  them.
- `Tx::find_elements(keys, f)` (fork main's row 16): upstream's `Tx::read_elements`, which
  hands the callback every element the last frame showed; an app finds its keys among those
  not `exiting`, as attn's `screen.rs` does.
- A read of the last frame asked for after a commit in the same frame answering once a frame
  shows what that commit made (fork main's row 18): upstream answers `Tx::read_elements` and
  `Tx::find_links` there already. The fork's
  `a_read_after_a_commit_in_the_same_frame_answers_once_a_frame_shows_what_it_committed`
  passes against it with `read_elements` for `find_elements` (`runtime/tests/pick_reads.rs`).
- Naming a lost display server in the error a running event loop ends with (`356148e63`):
  upstream's `finish_run` and `format_run_error` name the display connection's cause when
  winit ends with `ExitFailure`.

The `fork tests` workflow (`.github/workflows/fork-tests.yml`) runs the whole
suite and the fork's tests on Linux and macOS for each push to `main` and on
request. It is the only run of a fork test that runs only on macOS.
