//! `settle_all` lands a hover fading out, by the default curve or a group's own, and one the
//! settle itself starts by laying a row out under the resting pointer: frames that move no time
//! then bring the window to rest.

use rune::{Anim, Color, Curve, Cx, Easing, El, Env, Runtime, col, el};

struct Rows {
    custom: bool,
    shown: usize,
}

fn view(s: &Rows, _: &mut Cx<Rows>) -> El {
    col().children((0..s.shown).map(|n| {
        let row = el()
            .key(format!("row{n}"))
            .size(240.0, 30.0)
            .on_press(|_: &mut Rows| {})
            .hover_fill(Color::WHITE);
        let slow = Anim::from(Curve::tween(0.4, Easing::EASE_OUT));
        if s.custom {
            row.hover_motion(slow, slow)
        } else {
            row
        }
    }))
}

fn settles(rt: &mut Runtime<Rows>) -> bool {
    rt.settle_all();
    rt.frame(0.0);
    (0..3).any(|_| {
        let rests = !rt.animating;
        rt.frame(0.0);
        rests
    })
}

#[test]
fn settle_all_lands_the_hover_with_the_rest_of_the_motion() {
    for custom in [false, true] {
        let mut rt = Runtime::new(
            Rows { custom, shown: 3 },
            view,
            (240.0, 150.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.pointer_move(60.0, 15.0);
        rt.frame(1.0);
        rt.pointer_leave();
        rt.frame(0.0);
        assert!(rt.animating, "the hover fades out, custom={custom}");
        assert!(settles(&mut rt), "a settle lands the fade, custom={custom}");

        rt.pointer_move(60.0, 45.0);
        rt.frame(1.0);
        rt.update(|s, _| s.shown = 0);
        rt.frame(0.0);
        rt.update(|s, _| s.shown = 3);
        assert!(
            settles(&mut rt),
            "a settle lands the hover it starts under the pointer, custom={custom}"
        );
    }
}
