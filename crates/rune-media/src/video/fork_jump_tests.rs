//! A jump on a slow link: the native player keeps playing the old place until the new one arrives.

use super::*;

const LONG: Meta = Meta { duration: 60.0, size: Some((64, 36)), frame: Some(0.25), sound: false };

fn at(shown: f64) -> Sym {
    Sym::Pull(Script { frame: Frame::New(shown), item_time: shown, current: shown, ..Script::READY })
}

fn playing_from_zero() -> New {
    let mut clip = New::new(false, rune_core::time::now());
    clip.c.open(Ok(LONG));
    clip.run(Sym::Play);
    clip.run(at(0.0));
    clip
}

fn jump_to(clip: &mut New, to: f64, exact: bool) {
    clip.send(Event::Seek { to, exact });
    clip.fake.jump = Jump::OnTheWay;
}

#[test]
fn a_playing_jump_lasts_through_the_frames_of_the_old_place() {
    let mut clip = playing_from_zero();
    jump_to(&mut clip, 45.0, true);
    for old in [0.25, 0.5, 0.75] {
        clip.run(at(old));
        assert!(clip.c.is_seeking(), "the frame at {old} is from before the jump");
        assert_eq!(clip.c.time, 45.0);
        assert_eq!(clip.c.presented, Some(old));
    }
    clip.fake.jump = Jump::Arrived { at: 45.0, starved: false };
    clip.run(at(45.0));
    assert!(!clip.c.is_seeking());
    assert_eq!((clip.c.time, clip.c.presented), (45.0, Some(45.0)));
}

#[test]
fn a_jump_is_not_given_up_while_its_bytes_are_on_the_way() {
    let mut clip = playing_from_zero();
    clip.run(Sym::Pause);
    jump_to(&mut clip, 45.0, true);
    let nothing_new = Script { frame: Frame::Same, current: 0.0, item_time: 0.0, player_rate: 0.0, ..Script::READY };
    for jump in [Jump::OnTheWay, Jump::Arrived { at: 45.0, starved: true }] {
        clip.fake.jump = jump;
        for _ in 0..3 {
            clip.run(Sym::Wait(30));
            clip.run(Sym::Pull(nothing_new));
            assert!(clip.c.is_seeking(), "{jump:?}");
            assert_eq!(clip.c.time, 45.0);
        }
    }
    clip.fake.jump = Jump::Arrived { at: 45.0, starved: false };
    clip.run(Sym::Pull(Script { current: 45.0, item_time: 45.0, ..nothing_new }));
    assert!(clip.c.is_seeking(), "it is there, and its picture is still to come");
    clip.run(at(45.0));
    assert!(!clip.c.is_seeking());
}

#[test]
fn a_jump_that_arrives_with_its_bytes_and_shows_no_picture_is_given_up() {
    let mut clip = playing_from_zero();
    clip.run(Sym::Pause);
    jump_to(&mut clip, 45.0, true);
    let there = Sym::Pull(Script { frame: Frame::Same, current: 45.0, item_time: 45.0, player_rate: 0.0, ..Script::READY });
    clip.run(there);
    clip.fake.jump = Jump::Arrived { at: 45.0, starved: false };
    clip.run(Sym::Wait(30));
    clip.run(there);
    assert!(!clip.c.is_seeking());
}

#[test]
fn a_picture_that_comes_before_the_player_says_it_arrived_still_ends_the_jump() {
    for (exact, lands) in [(true, 45.0), (false, 40.0)] {
        let mut clip = playing_from_zero();
        clip.run(Sym::Pause);
        jump_to(&mut clip, 45.0, exact);
        clip.run(at(lands));
        clip.fake.jump = Jump::Arrived { at: lands, starved: false };
        clip.run(Sym::Pull(Script { frame: Frame::Same, current: lands, item_time: lands, player_rate: 0.0, ..Script::READY }));
        assert!(!clip.c.is_seeking(), "exact: {exact}");
        assert_eq!(clip.c.presented, Some(lands));
    }
}

#[test]
fn a_clip_says_that_it_waits_for_bytes_only_while_it_plays() {
    let mut clip = playing_from_zero();
    assert!(!clip.c.waiting);
    let before = clip.c.generation;
    clip.fake.waiting = true;
    clip.run(at(0.25));
    assert!(clip.c.waiting);
    assert_eq!(clip.c.state(), PlayerState::Playing);
    assert_eq!(clip.c.generation, before + 1, "the views that show it run again");
    clip.run(at(0.25));
    assert_eq!(clip.c.generation, before + 1);
    clip.run(Sym::Pause);
    clip.run(at(0.25));
    assert!(!clip.c.waiting);
}
