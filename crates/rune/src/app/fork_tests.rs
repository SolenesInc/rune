// Tests of SolenesInc/rune's patches, listed in FORK.md.

use crate::{App, AppSpec, Cx, Tx, el};

fn spec() -> AppSpec<u32> {
    AppSpec::new("test", (100.0, 100.0), || 0, |_: &u32, _: &mut Cx<u32>| el())
}

#[test]
#[should_panic(expected = "App::on_quit is already set")]
fn a_second_on_quit_panics_instead_of_dropping_the_first() {
    fn save(_: &mut u32, _: &mut Tx) {}
    fn tidy(_: &mut u32, _: &mut Tx) {}
    let _ = App::new(spec()).on_quit(save).on_quit(tidy);
}
