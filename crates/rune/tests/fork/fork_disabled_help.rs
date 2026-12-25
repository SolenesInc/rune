//! A disabled control that is also `El::inert` keeps its tooltips.
use rune::*;

fn control(key: &str, x: f32) -> El {
    el().key(key).absolute(x, 0.0).size(40.0, 40.0)
        .child(el().key(format!("{key}.part")).absolute(0.0, 20.0).size(40.0, 20.0).help(format!("{key}'s part")))
        .help(key.to_owned())
}

fn view(_: &(), _: &mut Cx<()>) -> El {
    el().size(200.0, 40.0)
        .child(control("disabled", 0.0).disabled(true).inert())
        .child(control("inert", 50.0).inert())
        .child(el().absolute(100.0, 0.0).size(40.0, 40.0).inert().child(control("inside", 0.0).disabled(true).inert()))
}

fn tooltip_at(x: f32, y: f32) -> Option<String> {
    let mut rt = Runtime::new((), view, (200.0, 40.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0);
    rt.help_tooltip().map(|(words, _)| words.to_owned())
}

#[test]
fn a_disabled_inert_control_shows_its_tooltip_and_those_inside_it() {
    assert_eq!(tooltip_at(20.0, 10.0).as_deref(), Some("disabled"));
    assert_eq!(tooltip_at(20.0, 30.0).as_deref(), Some("disabled's part"));
}

#[test]
fn an_inert_subtree_that_is_not_disabled_hides_every_tooltip_in_it() {
    assert_eq!(tooltip_at(70.0, 10.0), None);
    assert_eq!(tooltip_at(120.0, 10.0), None, "a disabled control inside an inert region stays out of reach");
}
