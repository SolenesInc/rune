//! A Wayland window's decorations never resize a shm pool while the compositor holds one of its
//! buffers. WSLg's compositor reads a held buffer through the mapping its pool had when the buffer was
//! attached, and a resize may move that mapping: it crashed about 2 s after attn's window opened.
#![cfg(target_os = "linux")]

mod wslg_compositor;

use wslg_compositor::{Configure, State};

const CONFIGURES: &[Configure] = &[
    Configure { width: 800, height: 600, states: &[] },
    Configure { width: 800, height: 600, states: &[State::Activated] },
    Configure { width: 1280, height: 800, states: &[State::Activated] },
    Configure { width: 1920, height: 1080, states: &[State::Activated] },
    Configure { width: 1920, height: 1080, states: &[] },
    Configure { width: 1200, height: 700, states: &[State::Activated] },
];

#[test]
fn fork_a_windows_decorations_never_resize_a_pool_under_a_buffer_the_compositor_holds() {
    let record = wslg_compositor::run_window(CONFIGURES);
    assert_eq!(record.parts_shown.len(), CONFIGURES.len(), "the decorations draw for each configure");
    assert_eq!(record.resizes_under_held_buffers, Vec::<String>::new());
}
