//! A child that asked for no motion under a parent's `child_exit`.
use rune::{Cx, El, Env, Runtime, Transition, el};

#[test]
fn fork_a_child_that_asked_for_no_motion_leaves_at_once_under_its_parents_child_exit() {
    fn view(shown: &bool, _: &mut Cx<bool>) -> El {
        let children = shown.then(|| [
            el().key("page").size(100.0, 100.0),
            el().key("still").size(100.0, 100.0).transition(Transition::none()).keep_own_exit(),
        ]);
        rune::row().size(200.0, 100.0).child_exit(Transition::offset(-200.0, 0.0).fade_last(0.01)).children(children.into_iter().flatten())
    }
    let mut rt = Runtime::new(true, view, (200.0, 100.0), Env { scale: 1.0, system_dark: true });
    rt.frame(0.0);
    rt.state = false; rt.invalidate(); rt.frame(0.0); rt.frame(1.0 / 60.0);
    let leaving = |key: &str| rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key));
    assert!(leaving("page"), "the page leaves the way its parent says");
    assert!(!leaving("still"), "the child that asked for no motion is gone at once");
}
