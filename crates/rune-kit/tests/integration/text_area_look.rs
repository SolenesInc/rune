//! A text area set to its own type and padding is its rows of that type tall, its text that far
//! inside its edges, and its placeholder in the ink it is given.
use rune::{Color, Cx, El, Env, Runtime, TextEdit, TextStyle};
use rune_kit::{Kit, TextArea, root};

const INK: Color = Color { r: 0.2, g: 0.6, b: 0.4, a: 1.0 };
/// The kind `params[1]` gives a painted glyph.
const GLYPH: f32 = 2.0;

fn view(edit: &TextEdit, _: &mut Cx<TextEdit>) -> El {
    let k = Kit::neutral(true);
    let font = TextStyle { size: 15.0, line_height: 24.0, ..k.ty.ui };
    let area = TextArea::new(edit).key("note").placeholder("What changed").placeholder_ink(INK).font(font).padding(12.0, 6.0).rows(4).build(&k);
    root(rune::col().w_full().h_full().padding(16.0).child(area), Vec::new())
}

#[test]
fn an_area_takes_its_own_type_padding_and_placeholder_ink() {
    let mut rt = Runtime::new(TextEdit::default(), view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    let field = elements.iter().find(|e| e.role == "textbox" && e.key.is_none()).or_else(|| elements.iter().find(|e| e.role == "textbox")).expect("the area").rect;
    let editor = elements.iter().find(|e| e.key.as_deref() == Some("note")).expect("the editor").rect;
    assert_eq!(field[3], 4.0 * 24.0 + 2.0 * 6.0, "four rows of its own type and its padding: {field:?}");
    assert_eq!((editor[0] - field[0], editor[1] - field[1]), (12.0, 6.0), "{field:?} {editor:?}");
    let glyphs: Vec<[f32; 4]> = rt
        .instances
        .iter()
        .filter(|p| {
            let (x, y) = (p.rect[0] + p.rect[2] / 2.0, p.rect[1] + p.rect[3] / 2.0);
            p.params[1] == GLYPH && x >= editor[0] && y >= editor[1] && x < editor[0] + editor[2] && y < editor[1] + editor[3]
        })
        .map(|p| p.fill)
        .collect();
    assert!(!glyphs.is_empty(), "the placeholder paints glyphs in the editor");
    assert!(glyphs.iter().all(|[r, g, b, _]| g > r && g > b), "the placeholder's glyphs take its green ink: {glyphs:?}");
}
