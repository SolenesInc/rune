use super::*;

#[derive(Default)]
struct Form {
    edit: crate::TextEdit,
    polls: Vec<Option<String>>,
    blurs: usize,
    gone: bool,
    holding: bool,
    holds: usize,
    late: bool,
}

fn view(s: &Form, _: &mut Cx<Form>) -> El {
    col()
        .size(300.0, 200.0)
        .child(el().key("heading").size(200.0, 30.0))
        .children((!s.gone).then(|| {
            crate::text_input(&s.edit, crate::TextStyle::new(14.0, 400.0))
                .key("field")
                .size(200.0, 40.0)
                .on_edit(|s: &mut Form| &mut s.edit)
                .on_blur(|s: &mut Form, _| s.blurs += 1)
        }))
        .child(
            el().key("next")
                .size(200.0, 30.0)
                .focusable(true)
                .on_focus(|s: &mut Form, _| {
                    s.holding = true;
                    s.holds += 1;
                })
                .on_blur(|s: &mut Form, _| s.holding = false),
        )
        .children(s.late.then(|| {
            el().key("late")
                .size(200.0, 30.0)
                .focusable(true)
                .on_focus(|s: &mut Form, _| s.holding = true)
                .on_blur(|s: &mut Form, _| s.holding = false)
        }))
        .children(s.holding.then(|| el().key("holding").size(200.0, 10.0)))
}

fn form() -> Runtime<Form> {
    let mut rt = Runtime::new(Form::default(), view, (300.0, 200.0), Env::new(true, 1.0));
    rt.app_mut().poll = Some(|s: &mut Form, _, tx: &mut Tx| {
        s.polls.push(tx.focused().map(str::to_owned));
        false
    });
    rt.window_focus(true);
    rt.frame(0.0);
    rt
}

fn focused(rt: &Runtime<Form>) -> Option<&str> {
    rt.focus.path().map(|p| p.rsplit('/').next().unwrap_or(p))
}

fn click(rt: &mut Runtime<Form>, key: &str) {
    let (x, y) = rt.find(key).unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
}

#[test]
fn a_press_that_takes_focus_off_a_field_blurs_it_in_the_frame_it_lands_though_poll_never_sees_it_gone() {
    let mut rt = form();
    click(&mut rt, "field");
    rt.frame(0.0);
    rt.key(KeyEvent { key: crate::Key::Text("typed".into()), mods: Default::default() });
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("field"));
    click(&mut rt, "heading");
    rt.frame(0.0);
    assert_ne!(focused(&rt), Some("field"));
    assert_eq!(rt.state().blurs, 1);
    assert!(
        rt.state().polls.last().unwrap().as_deref().is_some_and(|f| f.ends_with("field")),
        "poll runs before the frame's input, so it alone would not see the focus leave"
    );
    click(&mut rt, "field");
    rt.frame(0.0);
    assert_eq!(rt.state().blurs, 1, "taking focus is not a blur");
}

#[test]
fn tab_and_the_window_losing_focus_each_blur_the_focused_field() {
    let mut rt = form();
    click(&mut rt, "field");
    rt.frame(0.0);
    rt.key(KeyEvent { key: crate::Key::Tab, mods: Default::default() });
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("next"));
    assert_eq!(rt.state().blurs, 1);

    click(&mut rt, "field");
    rt.frame(0.0);
    rt.window_focus(false);
    rt.frame(0.0);
    assert_eq!(rt.state().blurs, 2, "the window going inactive blurs it, as a page's input");
}

#[test]
fn a_focused_field_a_rebuild_removes_runs_its_on_blur_once() {
    let mut rt = form();
    click(&mut rt, "field");
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("field"));
    rt.update(|s, _| s.gone = true);
    rt.frame(0.0);
    rt.frame(0.0);
    assert_ne!(focused(&rt), Some("field"));
    assert_eq!(rt.state().blurs, 1);
}


fn holding(rt: &Runtime<Form>) -> bool {
    rt.find("holding").is_some()
}

#[test]
fn tab_a_press_and_tx_focus_each_run_on_focus_and_the_frame_that_moved_focus_draws_it() {
    let mut rt = form();
    click(&mut rt, "field");
    rt.frame(0.0);
    rt.key(KeyEvent { key: crate::Key::Tab, mods: Default::default() });
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("next"));
    assert!(holding(&rt), "Tab ran on_focus in the frame it moved focus");
    assert!(!rt.stale(), "an idle window draws nothing more");

    click(&mut rt, "heading");
    rt.frame(0.0);
    assert!(!holding(&rt));
    click(&mut rt, "next");
    rt.frame(0.0);
    assert!(holding(&rt), "a press focuses it as Tab does");

    click(&mut rt, "heading");
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("next", false));
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("next"));
    assert!(holding(&rt), "Tx::focus runs on_focus in the commit that applies it");
    assert_eq!(rt.state().holds, 3);
}

#[test]
fn an_element_focused_in_the_commit_that_mounts_it_runs_its_on_focus_in_that_frame() {
    let mut rt = form();
    rt.update(|s, tx| {
        s.late = true;
        tx.focus("late", false);
    });
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("late"));
    assert!(holding(&rt));
}

#[test]
fn the_window_coming_back_runs_on_focus_of_the_element_it_left_focused() {
    let mut rt = form();
    click(&mut rt, "next");
    rt.frame(0.0);
    rt.window_focus(false);
    rt.frame(0.0);
    assert!(!holding(&rt), "the window going away blurs it");
    rt.window_focus(true);
    rt.frame(0.0);
    assert!(holding(&rt), "and coming back focuses it again");
    rt.window_focus(true);
    rt.frame(0.0);
    assert_eq!(rt.state().holds, 2, "a repeated notification does not repeat it");
}

#[test]
fn focus_that_moves_while_the_window_is_away_runs_on_focus_once_it_comes_back() {
    let mut rt = form();
    click(&mut rt, "field");
    rt.frame(0.0);
    rt.window_focus(false);
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("next", false));
    rt.frame(0.0);
    assert_eq!(focused(&rt), Some("next"));
    assert_eq!(rt.state().holds, 0, "the element waits for the window");
    rt.window_focus(true);
    rt.frame(0.0);
    assert!(holding(&rt));
    assert_eq!(rt.state().holds, 1);
}
