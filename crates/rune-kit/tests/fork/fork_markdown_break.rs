//! `<br>` in a [`Markdown`], the only way to break a line in a table cell.

use rune::{Cx, El, Env, Runtime, col};
use rune_kit::markdown::{Block, Case, find, parse};
use rune_kit::{Kit, Markdown};

const SRC: &str = "| a |\n|---|\n| one<br>two |\n| one |\n\nSay <b>three</b><BR/>four<name>.\n";

#[test]
fn a_br_breaks_the_line_in_a_cell_and_in_prose_and_other_tags_stay_out() {
    let blocks = parse(SRC);
    let [Block::Table(table), Block::Para(para)] = blocks.as_slice() else { panic!("{blocks:?}") };
    assert_eq!(table.rows[0][0].text, "one\ntwo");
    assert_eq!(para.text, "Say three\nfour.");
    let two = SRC.find("two").unwrap();
    assert_eq!(find(SRC, "two", Case::Insensitive), [vec![two..two + 3]], "the text after it keeps its place in the source");
}

#[test]
fn a_cell_with_a_br_is_two_lines_tall() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().w_full().child(Markdown::new(SRC).build(&Kit::neutral(true)))
    }
    let mut rt = Runtime::new((), view, (480.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    let height = |t: &str| elements.iter().find(|e| e.text.as_deref() == Some(t)).and_then(|e| e.text_size).unwrap_or_else(|| panic!("no {t:?}"))[1];
    assert_eq!((height("one\ntwo") / height("one")).round(), 2.0);
}
