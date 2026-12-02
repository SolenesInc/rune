//! `App::on_input`: the app hears each input the person gives, and none it makes itself.

use crate::{App, AppSpec, Cx, El, Env, Key, KeyEvent, Mods, PhysicalInput, el};

#[test]
fn a_headless_runtime_tells_the_app_of_each_input_the_person_gives_and_of_none_it_makes_itself() {
    fn view(_: &usize, _: &mut Cx<usize>) -> El { el() }
    let mut rt = App::new(AppSpec::new("input", (100.0, 100.0), || 0, view))
        .on_input(|heard: &mut usize, _| *heard += 1)
        .headless_runtime((100.0, 100.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
    rt.pointer_move(10.0, 10.0);
    rt.pointer_down(10.0, 10.0);
    rt.pointer_up(10.0, 10.0);
    rt.wheel(10.0, 10.0, 4.0);
    rt.physical_input(PhysicalInput::Modifiers(Mods { shift: true, ..Mods::default() }));
    rt.frame(0.0);
    assert_eq!(rt.state, 6);
    rt.window_focus(true);
    rt.window_focus(false);
    rt.frame(0.0);
    assert_eq!(rt.state, 6, "losing focus is not input");
    rt.update(|_, tx| tx.send_key(KeyEvent { key: Key::Tab, mods: Mods::default() }));
    rt.frame(0.0);
    assert_eq!(rt.state, 6, "a key the app sends is not input");
}

#[test]
fn input_the_app_hears_rebuilds_no_view() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static VIEWS: AtomicUsize = AtomicUsize::new(0);
    fn view(_: &usize, _: &mut Cx<usize>) -> El {
        VIEWS.fetch_add(1, Ordering::Relaxed);
        el()
    }
    let mut rt = App::new(AppSpec::new("input", (100.0, 100.0), || 0, view))
        .on_input(|heard: &mut usize, _| *heard += 1)
        .headless_runtime((100.0, 100.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let views = VIEWS.load(Ordering::Relaxed);
    rt.pointer_move(10.0, 10.0);
    rt.frame(0.0);
    assert_eq!(rt.state, 1);
    assert_eq!(VIEWS.load(Ordering::Relaxed), views);
}
