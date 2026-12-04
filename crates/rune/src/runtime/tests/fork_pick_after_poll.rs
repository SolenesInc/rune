use super::*;
use crate::Pick;

#[test]
fn a_press_s_pick_in_a_frame_a_poll_changed_answers_for_what_the_window_showed() {
    #[derive(Default)]
    struct S {
        rows: usize,
        delivered: bool,
        picked: Option<Option<String>>,
        interactive: Option<Option<String>>,
        local: Option<[f32; 2]>,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        col()
            .key("tiles")
            .w_full()
            .h_full()
            .children((0..s.rows).map(|k| el().key(format!("row{k}")).size(100.0, 20.0)))
            .child(
                el().key("header")
                    .size(100.0, 40.0)
                    .on_press_tx(|_: &mut S, tx| {
                        tx.element_at_in("tiles", 50.0, 10.0, |s: &mut S, picked, _| {
                            s.local = picked.as_ref().map(|p| p.local());
                            s.picked = Some(picked.and_then(|p| p.key().map(str::to_owned)));
                        });
                        tx.element_at_in_with(
                            "tiles",
                            50.0,
                            10.0,
                            Pick::new().interactive(true),
                            |s: &mut S, picked, _| {
                                s.interactive =
                                    Some(picked.and_then(|p| p.key().map(str::to_owned)));
                            },
                        );
                    }),
            )
    }
    fn poll(s: &mut S, _: f64, _: &mut Tx) -> bool {
        if !s.delivered || s.rows == 2 {
            return false;
        }
        s.rows = 2;
        true
    }
    let mut rt = Runtime::new(S::default(), view, (100.0, 200.0), Env::new(true, 1.0));
    rt.motion.enable_motion_needs_cause();
    rt.poll = Some(poll);
    rt.frame(0.0);
    rt.pointer_move(50.0, 10.0);
    rt.frame(1.0 / 60.0);
    rt.state.delivered = true;
    rt.pointer_down(50.0, 10.0);
    rt.pointer_up(50.0, 10.0);
    rt.frame(2.0 / 60.0);
    assert_eq!(
        rt.state.rows, 2,
        "the poll delivered its rows in the press's frame"
    );
    assert_eq!(
        rt.state.picked,
        Some(Some("header".to_owned())),
        "the pick finds the header the press landed on"
    );
    assert_eq!(
        rt.state.local,
        Some([50.0, 10.0]),
        "in the header's coordinates as the window showed it"
    );
    assert_eq!(
        rt.state.interactive,
        Some(Some("header".to_owned())),
        "an interactive pick finds it too"
    );
}
