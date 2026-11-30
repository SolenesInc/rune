//! A disabled field given an ink draws its value in it at full strength, in place of dimming the
//! whole field to half.
use rune::{Color, Cx, El, Env, Runtime, TextEdit};
use rune_kit::{Kit, TextArea, TextInput, root};

const INK: Color = Color { r: 0.2, g: 0.6, b: 0.4, a: 1.0 };
/// The kind `params[1]` gives a painted glyph.
const GLYPH: f32 = 2.0;

fn view(inked: &bool, _: &mut Cx<bool>) -> El {
    let k = Kit::neutral(true);
    let mut line = TextInput::new(&TextEdit::new("Main")).key("line").disabled(true);
    let mut area = TextArea::new(&TextEdit::new("Notes")).key("area").disabled(true);
    if *inked {
        (line, area) = (line.disabled_ink(INK), area.disabled_ink(INK));
    }
    root(rune::col().w_full().h_full().padding(16.0).gap(16.0).child(line.build(&k)).child(area.build(&k)), Vec::new())
}

fn faded_and_glyph_fills(inked: bool) -> (Vec<f32>, Vec<[f32; 4]>) {
    let mut rt = Runtime::new(inked, view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let faded = rt.elements().iter().map(|e| e.layer_opacity).filter(|o| *o < 1.0).collect();
    let fills = rt.instances.iter().filter(|p| p.params[1] == GLYPH).map(|p| p.fill).collect();
    (faded, fills)
}

#[test]
fn a_disabled_field_given_an_ink_draws_its_value_in_it_at_full_strength() {
    let (faded, fills) = faded_and_glyph_fills(true);
    assert!(faded.is_empty(), "nothing dims: {faded:?}");
    assert!(!fills.is_empty() && fills.iter().all(|[r, g, b, _]| g > r && g > b), "both values in the green ink: {fills:?}");
    let (faded, _) = faded_and_glyph_fills(false);
    assert!(!faded.is_empty(), "without an ink a disabled field dims");
}
