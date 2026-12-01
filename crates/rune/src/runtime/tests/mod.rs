use super::*;
use crate::PointerPress;
use crate::el::{col, el};

mod app_ime;
mod app_input;
mod person_acts;
mod context_menu_key;
mod controls_keep_focus;
mod focus_leaves_with_its_control;
mod disabled_builder_order;
mod draw_on;
mod edit;
mod enter_in_instant;
mod event_markers;
mod find_key;
mod focus_blur;
mod focus_reveal;
mod fold_glide;
mod glyph_replay;
mod group_member;
mod group_opacity;
mod hold_layout;
mod icon_stroke_scale;
mod id_pruning;
mod keep_on_screen;
mod ime_cursor_at;
mod inline_box;
mod input_clipboard;
mod kept_paint;
mod instant_entrances;
mod layout_hover;
mod layout_reads;
mod measure_before_paint;
mod layout_rows;
mod line_fills;
mod live_velocity;
mod loop_sleep;
mod loop_step_icons;
mod matched_in_place;
mod matched_scroll;
mod matched_zoom;
mod modal_autofocus;
mod modal_press_through;
mod max_len;
mod multi_caret;
mod no_motion;
mod on_any_press;
mod on_button;
mod one_snap;
mod pick_reads;
mod picture_scale;
mod pointer_drag;
mod pointer_hit;
mod positioned_text;
mod press_moving;
mod press_outside;
mod press_pointer;
mod press_within;
mod read_only_input;
mod relayout;
mod remount;
mod renderer_kind_backing;
mod reveal_chain;
mod reveal_fps;
mod reveal_phase;
mod scroll_carried;
mod scroll_children;
mod scroll_growth;
mod scroll_hover;
mod scroll_retarget;
mod scroll_spring;
mod secondary_drag;
mod secure_text;
mod selection_edge_walk;
mod selection_phase;
mod selection_phase_virtual;
mod sequence_repeating;
mod settle_input;
mod shimmer;
mod shrink_first;
mod span_box_overline;
mod springs;
mod stream_overflow;
mod stream_pace;
mod text_align_y;
mod text_glide;
mod text_indent;
mod text_keys;
mod text_no_wrap_range;
mod text_quads;
mod text_rebreak;
mod titlebar_press;
mod trailing_last_line;
mod unseen_entrances;
mod walk_support;
mod window_wake;
mod wrap_zoom;

thread_local! {
    /// Runs once inside the next frame, after layout and just before live values latch: a
    /// publication from another thread landing at the worst moment.
    pub(super) static MID_FRAME: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

fn duplicate_view(_: &(), _: &mut Cx<()>) -> El {
    col().children([el().key("card"), el().key("card")])
}
