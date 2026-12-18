use crate::{Cx, El, ElementInfo, Env, Runtime, ScrollSpec, col, el};

#[derive(Default)]
struct S {
    read: Vec<(&'static str, Option<ElementInfo>)>,
}

/// Twenty 20-point rows in a 100-point scrolling viewport.
fn view(_: &S, _: &mut Cx<S>) -> El {
    let rows = col().key("rows").w_full().children((0..20).map(|n| el().key(format!("row-{n}")).w_full().h(20.0)));
    col().size(100.0, 100.0).child(col().key("scroll").size(100.0, 100.0).scroll(ScrollSpec { stick_bottom: false }).child(rows))
}

#[test]
fn fork_read_element_is_the_listed_element_without_building_the_list() {
    let mut rt = Runtime::new(S::default(), view, (100.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.wheel(50.0, 50.0, -30.0);
    for _ in 0..60 { rt.frame(1.0 / 60.0); }
    let listed = rt.elements();
    let (_, builds) = super::elements::count_elements_builds(|| {
        rt.update(|_, tx| {
            for key in ["row-0", "row-5", "rows", "missing"] {
                tx.read_element(key, move |s: &mut S, e, _| s.read.push((key, e)));
            }
        });
        rt.frame(1.0 / 60.0);
    });
    assert_eq!(builds, 0, "a keyed read looks the element up");
    let read: Vec<_> = rt.state.read.drain(..).collect();
    assert_eq!(read.len(), 4);
    for (key, element) in read {
        let want = listed.iter().find(|e| !e.exiting && e.key.as_deref() == Some(key));
        assert_eq!(element.is_some(), want.is_some(), "{key}");
        let (Some(e), Some(want)) = (element, want) else { continue };
        assert_eq!(
            (&e.path, e.rect, e.visible, e.opacity, e.inert, e.exiting, e.moving, e.scrolled),
            (&want.path, want.rect, want.visible, want.opacity, want.inert, want.exiting, want.moving, want.scrolled),
            "{key}"
        );
    }
}

#[derive(Default)]
struct Toggled {
    extra: bool,
    reads: Vec<[f32; 4]>,
}

fn toggled_view(s: &Toggled, _: &mut Cx<Toggled>) -> El {
    let left = col().key("left").w(50.0).h_full().children(s.extra.then(|| (0..4).map(|n| el().key(format!("extra-{n}")).w_full().h(10.0))).into_iter().flatten());
    let toggle = el().key("toggle").size(50.0, 20.0).on_press(|s: &mut Toggled| s.extra = !s.extra);
    crate::row().size(200.0, 100.0).child(col().w(50.0).h_full().child(toggle).child(left)).child(el().key("page").size(100.0, 80.0))
}

fn read_page(_: &mut Toggled, _: f64, tx: &mut crate::Tx) -> bool {
    tx.read_element("page", |s: &mut Toggled, e, _| s.reads.extend(e.map(|e| e.rect)));
    false
}

/// A press that adds nodes ahead of `page`, then a key, commits the new tree before the key
/// routes and before it is drawn; the poll after that input reads `page` and gets its own rect.
#[test]
fn fork_read_element_after_a_commit_that_moves_nodes_is_the_elements_own_rect() {
    let mut rt = Runtime::new(Toggled::default(), toggled_view, (200.0, 100.0), Env::new(true, 1.0));
    rt.poll = Some(read_page);
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    let page = rt.element("page").expect("page").rect;
    for _ in 0..2 {
        rt.pointer_down(10.0, 10.0);
        rt.pointer_up(10.0, 10.0);
        rt.key(crate::KeyEvent { key: crate::Key::Escape, mods: crate::Mods::default() });
        for _ in 0..3 { rt.frame(1.0 / 60.0); }
    }
    let reads = std::mem::take(&mut rt.state.reads);
    assert!(reads.len() >= 6, "{reads:?}");
    assert!(reads.iter().all(|r| *r == page), "page at {page:?}, read {reads:?}");
}
