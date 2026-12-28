//! `Markdown::rendered`: from a selection to the text and source bytes it covers.

use rune::{Cx, El, Env, Runtime, SelectedText, col};
use rune_kit::markdown::{Dialect, Markdown, MarkdownStyle};
use rune_kit::Kit;

const EVERY_BLOCK: &str = "# A \"title\"\n\nHello **world** &amp; [a link](https://x.dev) -- it's `code`.\n\n- one\n- two\n\n  second paragraph\n  - nested\n\n- [ ] a task\n\n> quoted\n\n> [!NOTE]\n> noted\n\n<details open>\n<summary>More</summary>\n\nshown body\n\n</details>\n\n| a | b |\n|---|---|\n| c | d |\n\n```rust\nfn main() {}\n```\n\n```diff\n-old\n+new\n\n same\n```\n";
const HELD: &str = "Noted[^1] here.\n\n1. first\n2. second\n   - nested\n\n> - a quoted item\n\n> [!TIP]\n> - an alert's item\n\n<details open>\n<summary>\n  Summary   <b>label</b>\n</summary>\n\n- folded item\n\n</details>\n\n[^1]: the note\n";

const DIALECT: Dialect = Dialect::new().alerts(true).details(true).html_breaks(true).footnotes(true);

type Doc = (String, Option<f32>);

fn markdown((src, measure): &Doc) -> Markdown {
    let style = MarkdownStyle::from_kit(&Kit::neutral(true));
    let style = match measure {
        Some(m) => style.text_width(480.0).prose_width(*m).prose_text_width(*m * 0.75),
        None => style,
    };
    Markdown::new(src.clone()).dialect(DIALECT).style(style).selectable(true)
}

fn view(doc: &Doc, _: &mut Cx<Doc>) -> El {
    col().w_full().child(markdown(doc).build(&Kit::neutral(true)).key("md"))
}

/// Everything `doc` draws, selected, and the path of the document's element.
fn all_selected(doc: &Doc) -> (Vec<SelectedText>, String) {
    let mut rt = Runtime::new(doc.clone(), view, (480.0, 4000.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let root = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("md")).expect("the document").path;
    let at = root.clone();
    rt.update(move |_, tx| tx.select_all_text(at));
    rt.frame(1.0 / 60.0);
    let texts = rt.selection().expect("everything selected").texts().to_vec();
    (texts, root)
}

#[test]
fn each_text_a_document_draws_is_found_by_its_piece_of_the_selection() {
    let long = (0..80).map(|i| format!("Paragraph {i}\n\n- item {i}\n")).collect::<Vec<_>>().join("\n");
    for (src, measure) in [(EVERY_BLOCK, None), (EVERY_BLOCK, Some(320.0)), (HELD, None), (HELD, Some(320.0)), (&long, None)] {
        let doc = (src.to_owned(), measure);
        let rendered = markdown(&doc).rendered();
        let texts: Vec<&str> = rendered.texts().collect();
        let (pieces, root) = all_selected(&doc);
        let mut read = vec![String::new(); texts.len()];
        for piece in pieces.iter().filter(|p| !p.is_empty()) {
            let Some((i, range)) = rendered.text_at(&root, piece) else { panic!("no text at {}", piece.path()) };
            if !read[i].is_empty() {
                read[i].push('\n');
            }
            read[i].push_str(&texts[i][range]);
        }
        assert_eq!(read, texts, "each text is selected whole, once");
        assert!(rendered.text_at("elsewhere", &pieces[0]).is_none(), "a piece outside the document");
    }
}
