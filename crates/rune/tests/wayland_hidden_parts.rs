//! A part of a Wayland window's decorations that the window's state hides leaves nothing on screen.
//! WSLg's compositor shows each surface until the surface is destroyed, so a part hidden by
//! attaching a NULL buffer stayed on screen, where the window had been: maximizing attn left the old
//! window's outline drawn over it.
#![cfg(target_os = "linux")]

mod wslg_compositor;

use wslg_compositor::{Configure, State};

const CONFIGURES: &[Configure] = &[
    Configure { width: 800, height: 600, states: &[State::Activated] },
    Configure { width: 1920, height: 1080, states: &[State::Maximized, State::Activated] },
    Configure { width: 800, height: 600, states: &[State::Activated] },
    Configure { width: 1920, height: 1080, states: &[State::Fullscreen, State::Activated] },
    Configure { width: 800, height: 600, states: &[State::Activated] },
];

#[test]
fn fork_a_maximized_or_fullscreen_window_leaves_no_hidden_part_of_its_decorations_on_screen() {
    let record = wslg_compositor::run_window(CONFIGURES);
    let shown: Vec<_> = ["floating", "maximized", "floating", "fullscreen", "floating"]
        .into_iter()
        .zip(record.parts_shown.iter().map(Vec::len))
        .collect();
    assert_eq!(
        shown,
        [("floating", 5), ("maximized", 1), ("floating", 5), ("fullscreen", 0), ("floating", 5)],
        "a floating window shows its headerbar and four borders, a maximized one its headerbar alone, a fullscreen one none",
    );
    let floating = &record.parts_shown[0];
    assert_eq!(&record.parts_shown[2], floating, "after a maximize, the parts come back where they were, stacked as they were");
    assert_eq!(&record.parts_shown[4], floating, "after fullscreen, the parts come back where they were, stacked as they were");
}
