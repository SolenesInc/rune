//! A field select takes the height it is given.
use rune::{Cx, El, Env, Runtime, col};
use rune_kit::{Kit, Select, SelectAppearance, root};

fn short(_: &(), _: &mut Cx<()>) -> El {
    let k = Kit::neutral(true);
    let mut layer = Vec::new();
    let select = Select::new("root", &["Notebook"]).appearance(SelectAppearance::Field).height(24.0).build(&k, &mut layer);
    root(col().padding(16.0).child(select), layer)
}

#[test]
fn a_field_select_takes_the_height_it_is_given() {
    let mut rt = Runtime::new((), short, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(rt.presented("root-trigger").expect("the trigger").0[3], 24.0);
}
