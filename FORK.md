# SolenesInc/rune, on upstream

This is attn's own Rune: upstream [anomalyco/rune](https://github.com/anomalyco/rune)'s
`dev` with only the changes attn needs and upstream lacks. It holds upstream through
`05f5d0096ca6b058b94b164b87069bf0aa81d864`; `git diff 05f5d0096` is the whole difference.

A change belongs here only when an app cannot do the job through Rune's public API or the raw
window handle. Remove it, with its tests, once upstream makes it unneeded.

The fork's tests are its ledger. Each change comes with the tests that fail without it, and every
test the fork adds has `fork_` in its path and sits in a file named `fork_*.rs` under a crate's
`tests/`. `scripts/fork-tests.sh` runs them all, and `scripts/fork-tests.sh --list` lists them.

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
| `controls::switch::tests::focused_switch_in_retained_region_splices_on_click_and_space` (rune-kit-core) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `controls::switch::tests::focused_switch_in_retained_region_splices_on_click_and_space` (rune-kit-core) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::a_diff_reads_its_file_header_and_lines` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::a_diff_reads_its_file_header_and_lines` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::a_table_reads_its_headers_rows_and_selection` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::a_table_reads_its_headers_rows_and_selection` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::diff_labels_and_comment_filter_reach_the_accessibility_tree` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::diff_labels_and_comment_filter_reach_the_accessibility_tree` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::diff_labels_support_rtl_and_fall_back_on_blank_strings` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::data::diff_labels_support_rtl_and_fall_back_on_blank_strings` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::overlays::hover_card_role_and_label_reach_accessibility_tree_and_web_mirror` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/a11y/main.rs::overlays::hover_card_role_and_label_reach_accessibility_tree_and_web_mirror` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/code_editor_gutter_scratch.rs::code_editor_open_gutter_leaves_no_deferred_scratch_during_typing` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/code_editor_gutter_scratch.rs::code_editor_open_gutter_leaves_no_deferred_scratch_during_typing` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::combobox::focused_combobox_handles_keys_before_app_and_returns_focus_on_close` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::combobox::focused_combobox_handles_keys_before_app_and_returns_focus_on_close` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::diff_labels::singular_fold_counts_and_trailing_gap_use_unchanged_and_unmodified_labels` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::diff_labels::singular_fold_counts_and_trailing_gap_use_unchanged_and_unmodified_labels` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::hover_card::hover_card_focus_opens_escape_dismisses_and_described_by_links_when_open` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::hover_card::hover_card_focus_opens_escape_dismisses_and_described_by_links_when_open` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::hover_within::the_nearest_hover_motion_within_wins_including_across_anchors` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::hover_within::the_nearest_hover_motion_within_wins_including_across_anchors` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::i18n_rtl::shortcuts_read_left_to_right_in_rtl_menus_buttons_and_keybinds` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::i18n_rtl::shortcuts_read_left_to_right_in_rtl_menus_buttons_and_keybinds` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::popup_list_motion::filtered_out_rows_clipped_away_leave_at_once` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::popup_list_motion::filtered_out_rows_clipped_away_leave_at_once` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::table_wide_controls::table_scroll_fade_default_zero_and_narrow_vertical` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::table_wide_controls::table_scroll_fade_default_zero_and_narrow_vertical` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::word_select_trailing_space::diff_view_double_click_excludes_trailing_space_by_default_and_allows_opt_in` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/integration/main.rs::word_select_trailing_space::diff_view_double_click_excludes_trailing_space_by_default_and_allows_opt_in` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown::markdown_and_tooltips_render_without_a_kit` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown::markdown_and_tooltips_render_without_a_kit` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown::renders_each_block_type_with_kit_tokens` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown::renders_each_block_type_with_kit_tokens` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown::style_builders_override_kit_tokens` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown::style_builders_override_kit_tokens` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_list_copy::copy_source_slices_items_across_streaming_list_chunk_boundaries` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_list_copy::copy_source_slices_items_across_streaming_list_chunk_boundaries` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_list_copy::copy_source_slices_whole_list_item_subsets_preserving_inline_markdown_and_source_markers` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_list_copy::copy_source_slices_whole_list_item_subsets_preserving_inline_markdown_and_source_markers` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_list_copy::single_whole_list_item_keeps_marker_and_partial_drops_it_across_plain_html_and_source` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_list_copy::single_whole_list_item_keeps_marker_and_partial_drops_it_across_plain_html_and_source` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_select::a_quote_with_paragraphs_a_list_and_code_copies_as_plain_text` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/markdown/main.rs::markdown_select::a_quote_with_paragraphs_a_list_and_code_copies_as_plain_text` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::narrow_dark` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::narrow_dark` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::narrow_light` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::narrow_light` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::session_dark` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::session_dark` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::session_light` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::session_light` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::streaming_fence_dark` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::streaming_fence_dark` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::streaming_fence_light` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/mermaid/main.rs::markdown_fixture::streaming_fence_light` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/rest_memory.rs::large_markdown_close_and_rest_returns_near_start_page_baseline` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune-kit/tests/rest_memory.rs::large_markdown_close_and_rest_returns_near_start_page_baseline` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/alloc.rs::gliding_scroll_with_cold_parents_twins_inh_cold_and_allocates_nothing_steady` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/alloc.rs::gliding_scroll_with_cold_parents_twins_inh_cold_and_allocates_nothing_steady` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/alloc.rs::scroll_edge_fades_allocate_nothing_per_frame` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/alloc.rs::scroll_edge_fades_allocate_nothing_per_frame` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/alloc.rs::streaming_presentation_with_many_rows_allocates_nothing` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::backdrop_blur::scrolled_content_changes_the_blur_and_a_still_frame_stays_idle` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::backdrop_blur::scrolled_content_changes_the_blur_and_a_still_frame_stays_idle` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::caret_follow::single_line_fields_follow_the_caret_both_ways` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::caret_follow::single_line_fields_follow_the_caret_both_ways` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::clip::an_explicit_soft_clip_still_wins` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::clip::an_explicit_soft_clip_still_wins` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::clip::overflowing_scroll_content_stays_inside_the_box_as_it_scrolls` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::clip::overflowing_scroll_content_stays_inside_the_box_as_it_scrolls` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::font_families::default_faces_keep_batch_c_pixels` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_edge_fade::each_edge_fades_only_once_content_is_hidden_under_it` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_edge_fade::each_edge_fades_only_once_content_is_hidden_under_it` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_edge_fade::edge_pixels_fade_by_the_hidden_extent` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_edge_fade::edge_pixels_fade_by_the_hidden_extent` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_edge_fade::stuck_and_virtual_lists_follow_their_bottom` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_edge_fade::stuck_and_virtual_lists_follow_their_bottom` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_x::glyphs_scrolled_out_of_sight_are_not_drawn` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_x::glyphs_scrolled_out_of_sight_are_not_drawn` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_x::left_and_right_edges_fade_only_over_hidden_content` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::scroll_x::left_and_right_edges_fade_only_over_hidden_content` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::selection_hidden::hidden_text_by_opacity_layer_opacity_live_opacity_and_collapsed_clip_cannot_select_paint_or_copy` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::selection_hidden::hidden_text_by_opacity_layer_opacity_live_opacity_and_collapsed_clip_cannot_select_paint_or_copy` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::selection_hidden::scrolled_offscreen_clipped_cards_still_select_all_without_painting_offscreen_selection` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::selection_hidden::scrolled_offscreen_clipped_cards_still_select_all_without_painting_offscreen_selection` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::sticky_paint::sticky_fade_exemption_is_continuous_on_each_axis_and_preserves_explicit_clips` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/integration/main.rs::sticky_paint::sticky_fade_exemption_is_continuous_on_each_axis_and_preserves_explicit_clips` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/nested_fold_stability.rs::folding_card_keeps_its_inset_and_only_feathers_hidden_content` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/nested_fold_stability.rs::folding_card_keeps_its_inset_and_only_feathers_hidden_content` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::fractional_viewport_heights_tail_fold_stay_jump_free_at_dt0` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::fractional_viewport_heights_tail_fold_stay_jump_free_at_dt0` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::minimal_seven_row_tail_fold_upper_glyphs_stay_monotone_and_jump_free` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::minimal_seven_row_tail_fold_upper_glyphs_stay_monotone_and_jump_free` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::nested_and_windowed_virtual_rows_bottom_pinned_folds_stay_stable` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::nested_and_windowed_virtual_rows_bottom_pinned_folds_stay_stable` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::two_fold_middle_cohort_and_mid_fold_wheel_detach_handoff` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::two_fold_middle_cohort_and_mid_fold_wheel_detach_handoff` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::upper_and_fixed_footer_simultaneous_invariance_and_midflight_reversal` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pinned_fold_upper_stability.rs::upper_and_fixed_footer_simultaneous_invariance_and_midflight_reversal` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::a_fold_carries_an_inner_scroll_that_is_still_settling` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::a_fold_carries_an_inner_scroll_that_is_still_settling` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::a_nested_scroll_can_finish_settling_before_its_parent` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::a_nested_scroll_can_finish_settling_before_its_parent` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::held_short_stack_is_pixel_snapped_at_rest` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::held_short_stack_is_pixel_snapped_at_rest` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::idle_nested_scroll_follows_pinned_fold` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::idle_nested_scroll_follows_pinned_fold` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::non_overflowing_fold_glide_stays_pixel_locked_every_frame_across_scales` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::non_overflowing_fold_glide_stays_pixel_locked_every_frame_across_scales` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::outer_scroll_takes_over_settling_inner_y_only` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::outer_scroll_takes_over_settling_inner_y_only` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::pinned_inner_fold_does_not_move_the_line_below_it` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::pinned_inner_fold_does_not_move_the_line_below_it` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::pinned_viewport_tracks_presented_bottom` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::pinned_viewport_tracks_presented_bottom` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::subpixel_outer_pan_preserves_an_inner_settle_on_the_same_pixel_phase` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/pixel_stability.rs::subpixel_outer_pan_preserves_an_inner_settle_on_the_same_pixel_phase` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/public_api/main.rs::retained_region_latch::unlatched_then_late_retained_region_splices_and_unmounts` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/public_api/main.rs::retained_region_latch::unlatched_then_late_retained_region_splices_and_unmounts` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/rising_launch.rs::a_tall_launch_stops_at_its_row_without_dropping_back` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/rising_launch.rs::a_tall_launch_stops_at_its_row_without_dropping_back` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::bottom_pinned_nested_growth_fold_text_stays_invariant_at_fractional_scales` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::bottom_pinned_nested_growth_fold_text_stays_invariant_at_fractional_scales` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::bottom_pinned_reversing_fold_and_empty_body_keep_zero_subpixel_drift` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::bottom_pinned_reversing_fold_and_empty_body_keep_zero_subpixel_drift` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::bottom_pinned_vertical_fold_inline_image_keeps_horizontal_and_vertical_snap` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::bottom_pinned_vertical_fold_inline_image_keeps_horizontal_and_vertical_snap` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::detached_keep_on_screen_sticky_header_glyphs_stay_invariant_through_settle_and_reopen` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::detached_keep_on_screen_sticky_header_glyphs_stay_invariant_through_settle_and_reopen` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::horizontal_scroll_inline_image_glides_subpixel_on_x_and_keeps_y_snapped` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::horizontal_scroll_inline_image_glides_subpixel_on_x_and_keeps_y_snapped` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::rounded_and_feathered_folds_preserve_interior_without_bleeding_shared_edge` | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `crates/rune/tests/stationary_fold_paint_stability.rs::rounded_and_feathered_folds_preserve_interior_without_bleeding_shared_edge` | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `fonts_tests::system_fonts::windows_fast_path::tests::pending_script_promotes_once_when_uncovered_char_arrives` (rune-text) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `layout::box_decos::tests::span_box_decorations_linear_visits_and_bit_exact_parity_across_ltr_rtl_and_bidi` (rune-text) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `layout::box_decos::tests::span_box_decorations_linear_visits_and_bit_exact_parity_across_ltr_rtl_and_bidi` (rune-text) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `markdown::wrap_diff_tests::cjk_inline_code_chains_wrap_between_spans_and_keep_find_copy_and_streaming_clean` (rune-kit-core) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `raster::apple_hvgl::tests::system_pingfang_ui_and_hidden_weights_increase_ink` (rune-text-raster) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `runtime::commit::text_layout::leaf_measure::tests::carried_wrapped_perform_layout_skips_lay_out_text_and_rejects_mismatches` (rune-runtime) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `runtime::commit::text_layout::leaf_measure::tests::carried_wrapped_perform_layout_skips_lay_out_text_and_rejects_mismatches` (rune-runtime) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `runtime::paint::keep::scan::tests::patch_cur_topo_handles_parked_unparked_removed_inserted_and_unsynced` (rune-runtime-paint) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `runtime::paint::keep::scan::tests::patch_cur_topo_handles_parked_unparked_removed_inserted_and_unsynced` (rune-runtime-paint) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `runtime::paint::keep::scan::tests::sync_cur_topo_patches_across_two_frame_swap_and_falls_back` (rune-runtime-paint) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `runtime::paint::keep::scan::tests::sync_cur_topo_patches_across_two_frame_swap_and_falls_back` (rune-runtime-paint) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `scroll_bar::motion_tests::bars_that_keep_their_springs_draw_the_same_frames` (rune-kit-core) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `scroll_bar::motion_tests::bars_that_keep_their_springs_draw_the_same_frames` (rune-kit-core) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `scroll_bar::tests::kept_prepend_projects_thumb_in_the_same_frame_without_retelling_observers` (rune-kit-core) | Linux | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `scroll_bar::tests::kept_prepend_projects_thumb_in_the_same_frame_without_retelling_observers` (rune-kit-core) | macOS | `080b6271e` | [51454305993](https://github.com/SolenesInc/rune/actions/runs/51454305993) |
| `layout::shape::append::tests::streamed_append_extends_trailing_span_and_handles_unclosed_lri` (rune-text) | Linux | `05f5d0096` | [52309233785](https://github.com/SolenesInc/rune/actions/runs/52309233785) |
| `layout::shape::append::tests::streamed_append_extends_trailing_span_and_handles_unclosed_lri` (rune-text) | macOS | `05f5d0096` | [52309233785](https://github.com/SolenesInc/rune/actions/runs/52309233785) |
