# SolenesInc/rune

This fork carries the patches attn's native app needs on top of upstream
[anomalyco/rune](https://github.com/anomalyco/rune). The `attn` branch is
upstream's `dev` with these patches; upstream is merged into it weekly and it is
never rebased. attn's `docs/internal/rune-fork.md` has the rules.

A patch belongs here only when an app cannot do the job through Rune's public
API or the raw window handle. Each line says what the patch changes, why the app
cannot do it, and its test. Remove a line, and its patch, once upstream makes
the patch unneeded.

| Patch | Why the app cannot do it | Test |
|---|---|---|
| A press that reaches a just-shown overlay before its first frame lays out the view first, so the press and its drag reach the element under the pointer (`overlay/input.rs`, `overlay/lifetime.rs`) | The overlay's event order is inside Rune; the app sees no press at all | `overlay::fork_tests::a_press_before_the_first_frame_after_show_reaches_the_view` |
| An overlay that gives its GPU back when hidden removes its CAMetalLayer from the view, which otherwise keeps the last drawable (macOS, `overlay/surface.rs`, `platform/macos/surface.rs`) | The surface and its layer are Rune's | `platform::macos::surface::tests::a_released_surface_leaves_no_layer_in_its_view` (macOS) |
| `RUNE_OVERLAY_FRAME_LOG=FILE` writes one JSON line per presented overlay frame: name, time since the first, and `draw_frame` time in ms (`overlay/frame_log.rs`) | Overlays have no `on_frame_encoded`, and `RUNE_FRAME_LOG` covers windows only | `overlay::fork_tests::each_presented_frame_is_one_line_in_the_log` |
| `AppHandle::inspect` runs a closure with a live window's `Runtime` on the UI thread, after the queued updates, and handles the input it queues before the next inspection, without waiting for a frame, so a covered window takes it too; it builds what changed before the closure reads, since a covered window builds no view until it shows; the drain asks for a frame only when an inspection built, handled input or changed the view (`app/inspect.rs`, `app/requests.rs`) | `AppHandle::update` reaches only the app's state; a running window's element tree, accessibility tree and input queue are the runtime's, and `on_frame_drawn` sees them read-only and only on drawn frames | `app::inspect::tests::an_inspection_s_input_is_handled_before_the_next_inspection_reads`, `app::inspect::tests::an_inspection_reads_the_view_an_update_built_without_a_frame` |
| A key's frame builds before taking a drawable, as a timer's does, and presents nothing when it draws what is on screen; `Compositor::redraws` (default `draws_own`) lets a compositor window skip it too. Before, every key press presented a frame, so a terminal's echo waited a display refresh behind it (`window/host/events.rs`, `window/surface/pacing.rs`, `window/host/draw.rs`, `window/surface/presented.rs`, `compose.rs`) | Which frame takes a drawable is decided inside the window's draw; the app can't keep a key from asking for one | `window::tests::a_key_that_changes_nothing_on_screen_presents_no_frame` |
| `Tx::open_uri` opens a link of any scheme natively, such as a `file:` URL or `ssh:`, with the same malformed-link checks as `open_url`, and headless runs record it with the others (`open_url/any_scheme.rs`). A terminal opens the paths and links its output names | `Tx::open_url` refuses every scheme but `http:`, `https:` and `mailto:`; an app that spawned `open` or `xdg-open` itself would skip the headless record its wire tests read | `open_url::any_scheme::tests::open_uri_takes_any_scheme_natively_and_still_refuses_malformed_links` |
| `El::modal_press_through` lets the pointer reach what is behind a modal that closes on an outside press: the press asks the modal to close and goes on to the element under it, and hover follows the pointer there; a press on the element the modal is anchored to leaves the modal to that element's press instead, as a popover's invoker toggles it; focus and keys stay trapped in the modal (`runtime/input/modal_press_through.rs`; the pointer's reach in `runtime/input/hit.rs`, `hover.rs`, `gesture.rs`, `pointer/cursor.rs`, `pointer/drag.rs`, `pointer/press.rs`; the flag in `el/focus.rs`). A pinned tile-header popover closes on a press on another header control or the terminal, and that press lands there, as a light-dismiss popover's does, while a second press on its own trigger closes it | A modal's outside press is swallowed inside Rune's pointer handling, and the hit list leaves out everything behind the modal, so the app never sees the press | `runtime::tests::modal_press_through::a_press_outside_a_press_through_modal_closes_it_and_presses_what_is_under_it`, `runtime::tests::modal_press_through::a_press_outside_a_modal_only_closes_it_by_default`, `runtime::tests::modal_press_through::a_press_on_a_press_through_modals_invoker_leaves_the_modal_to_the_invoker` |
| A `Tx::element_at` callback (and its `_in`, `_with`, `_in_with` forms) runs on the frame's clock, as its handler does, with the window's held modifiers, focus and trace; before, a frame and a key observed at rest ran it with a blank `Tx` whose `clock()` was 0, so a deadline it stamped had already passed (`runtime/frame/pick_clock.rs`, `runtime/frame.rs`, `runtime/input/physical.rs`). A notice posted from a drag's drop pick stays up its full time | The `Tx` a pick-read callback gets is built inside Rune's frame | `runtime::tests::pick_reads::a_pick_read_callback_runs_on_the_frame_clock_its_handler_saw` |
| `App::on_frame_drawn` also runs after a desktop window's `Unchanged` frame, which leaves on screen what the runtime built, so an app that tracks which commit its window shows sees an idle window catch up to its last commit (`window/host/unchanged.rs`, `window/host/draw.rs`) | Which frames reach the hook is decided inside the window's draw; an `Unchanged` frame called no hook, so the app waited for a draw that never came | `window::host::unchanged::tests::on_frame_drawn_reads_the_runtime_an_unchanged_frame_shows` |
| `App::on_quit` panics on a second registration instead of replacing the first hook, naming the fix: install one hook that does both (`app/hooks.rs`). attn's native app once set it twice and lost its window-frame save at quit | `on_quit` is a builder setter that stores one hook, so a second call drops the first with no sign; the app cannot see what an earlier call set | `app::fork_tests::a_second_on_quit_panics_instead_of_dropping_the_first` |
| `El::grow_from(g, basis)` starts a row's child at a basis, grows it into the free space and lets it shrink below the basis, CSS `flex: g 1 basis; min-width: 0`, so in a wrapping row the basis decides when the child takes a line of its own and there it fits the line (`el/layout.rs`). attn's setting rows keep their words beside the control down to a floor, then move the control under them and wrap the words to the card | `El::grow` sets the basis to 0 and taffy lets a min width beat a max, so no `El` method set a basis that both breaks the line and gives way on it | `crates/rune/tests/integration/grow_from.rs` |
| `El::max_w_frac` caps a width as a fraction of the parent's, CSS `max-width: 100%`, so an item a column does not stretch stops at the column and its children shrink, where it otherwise takes its content's width and runs past (`el/layout.rs`) | Rune's `El` sets taffy's style and exposes only a fixed `max_w`; the app cannot express a fractional cap | `crates/rune/tests/integration/max_w_frac.rs` |
| `El::shrink_first` shrinks an element before its siblings: a shortfall goes to it down to its minimum size, and only then to siblings that shrink (`el/layout.rs`). attn's sheets let their notices give way down to a sentence's first line and whole actions before the body under them gives up its room | Rune offers one shrink weight; ordering who gives way first needs a flex-shrink far above 1, which the app cannot set | `runtime::tests::shrink_first::an_element_that_shrinks_first_takes_a_shortfall_down_to_its_minimum_before_its_siblings` |
| Keyed fields: `TextInput::key`, `TextArea::key` and `TextField::key` give the editor inside the key the app names, `"input"` unless set, so `Tx::focused` and `Tx::focus` tell an app's fields apart (`rune-kit/src/controls/text_input/key.rs`) | The editor is built inside the field's `build`, under a key the kit hard-coded; the app had no element to key | `controls::text_input::key::tests::each_field_s_editor_takes_the_key_the_app_gives_it` |
| `Runtime::accessible_elements` lists each element in the accessibility tree, keyed or not, by its path in `Runtime::elements`, with the role and name `Runtime::accessibility_json` prints for it, and `Runtime::accessibility_action_at` asks an action of an element, or of a text's link, by that path, and `Runtime::contains` takes that full path as `Tx::scroll_into_view` does, not only a key (`a11y/by_path.rs`, `a11y/dump.rs`, `runtime/pick.rs`). attn's native automation finds `{"role": "list-box-option", "name": "Notebook"}` as the tree shows it, and scrolls an unkeyed button into view itself rather than revealing its nearest keyed ancestor, which can be taller than its scroll view, then presses it | The tree's roles and names are computed inside Rune from the whole subtree, and `accessibility_action` reaches only keyed elements | `a11y::by_path::tests::accessible_elements_name_an_unkeyed_element_by_the_role_and_name_the_tree_prints`, `a11y::by_path::tests::an_action_at_a_path_scrolls_an_unkeyed_element_into_view_inside_a_keyed_section_taller_than_its_scroll_view`, `a11y::by_path::tests::an_action_at_a_link_s_path_reaches_the_link`, `a11y::by_path::tests::contains_names_an_unkeyed_element_by_its_path` |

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

The `fork macOS tests` workflow (`.github/workflows/fork-macos.yml`) runs the
patched areas' tests on macOS for each push to `attn`.
