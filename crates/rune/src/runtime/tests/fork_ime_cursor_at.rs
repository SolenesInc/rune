use super::*;
use crate::el::text;

#[test]
fn a_caret_that_moves_within_its_element_moves_the_input_method() {
    use crate::Live;
    fn editor(caret: &Live<[f32; 4]>, _: &mut Cx<Live<[f32; 4]>>) -> El {
        col().size(200.0, 100.0)
            .child(text("an editor the app draws").key("text"))
            .child(el().key("cells").size(160.0, 80.0).ime_cursor_at(caret))
    }
    let caret = Live::new([8.0, 0.0, 1.0, 16.0]);
    let mut rt = Runtime::new(caret.clone(), editor, (200.0, 100.0), Env::new(true, 2.0));
    rt.settle_all();
    while rt.frame(1.0 / 60.0) {}
    let [x, y, ..] = rt.ime_area.expect("the caret has the input method");
    caret.set([40.0, 32.0, 1.0, 16.0]);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.ime_area, Some([x + 32.0, y + 32.0, 1.0, 16.0]), "the input method follows the caret");
}
