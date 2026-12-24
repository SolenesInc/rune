//! A clip on a slow link: what it says while its bytes are on the way.

use super::*;

fn playing() -> New {
    let mut clip = New::new(false, rune_core::time::now());
    clip.run(Sym::Open);
    clip.run(Sym::Play);
    clip.run(Sym::Pull(Script::FRAME));
    clip
}

#[test]
fn a_seek_is_not_given_up_while_its_bytes_are_on_the_way() {
    let mut clip = playing();
    clip.run(Sym::Pause);
    clip.run(Sym::Seek(0.75));
    clip.fake.seek_waits = true;
    let nothing_new = Sym::Pull(Script { item_time: 0.75, current: 0.75, player_rate: 0.0, ..Script::READY });
    for _ in 0..3 {
        clip.run(Sym::Wait(30));
        clip.run(nothing_new);
        assert!(clip.c.is_seeking());
        assert_eq!(clip.c.time, 0.75);
    }
    clip.fake.seek_waits = false;
    clip.run(Sym::Wait(30));
    clip.run(nothing_new);
    assert!(!clip.c.is_seeking(), "it has the bytes, and still shows no picture");
}

#[test]
fn a_clip_says_that_it_waits_for_bytes_only_while_it_plays() {
    let mut clip = playing();
    assert!(!clip.c.waiting);
    let before = clip.c.generation;
    clip.fake.waiting = true;
    clip.run(Sym::Pull(Script::READY));
    assert!(clip.c.waiting);
    assert_eq!(clip.c.state(), PlayerState::Playing);
    assert_eq!(clip.c.generation, before + 1, "the views that show it run again");
    clip.run(Sym::Pull(Script::READY));
    assert_eq!(clip.c.generation, before + 1);
    clip.run(Sym::Pause);
    clip.run(Sym::Pull(Script::READY));
    assert!(!clip.c.waiting);
}
