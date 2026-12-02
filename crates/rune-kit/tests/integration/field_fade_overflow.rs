//! A field that fades its overflow fades a long value at its end; another cuts it.
use rune::{Cx, El, Env, Runtime, TextEdit, col};
use rune_kit::{Kit, TextInput, root};

fn view(s: &TextEdit, _: &mut Cx<TextEdit>) -> El {
    let k = Kit::neutral(true);
    let fields = col()
        .padding(20.0)
        .child(TextInput::new(s).key("faded").fade_overflow().width(Some(120.0)).build(&k))
        .child(TextInput::new(s).key("cut").width(Some(120.0)).build(&k));
    root(fields, Vec::new())
}

#[test]
fn a_field_that_fades_its_overflow_fades_a_long_value_and_another_cuts_it() {
    let mut rt = Runtime::new(TextEdit::new("A value far too long for the field it was typed into"), view, (600.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let all = rt.elements();
    let top = |key: &str| all.iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("no {key}")).rect[1];
    let right_fade = |key: &str| {
        let (y0, y1) = (top(key), top(key) + 28.0);
        rt.instances
            .iter()
            .filter(|i| i.params[1] == rune::render::KIND_GLYPH && i.rect[1] >= y0 && i.rect[1] < y1)
            .map(|i| rune::render::unpack_fade(i.fade).0[2])
            .fold(0.0, f32::max)
    };
    assert!(right_fade("faded") > 0.0 && right_fade("cut") == 0.0, "faded {}, cut {}", right_fade("faded"), right_fade("cut"));
}
