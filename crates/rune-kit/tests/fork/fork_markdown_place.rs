//! `Markdown::rendered`: from a selection to the text and source bytes it covers.

use rune::{Cx, El, Env, Runtime, SelectedText, TextStyle, col};
use rune_kit::markdown::{Markdown, MarkdownStyle, TextStep};
use rune_kit::Kit;

const EVERY_BLOCK: &str = "# A \"title\"\n\nHello **world** &amp; [a link](https://x.dev) -- it's `code`.\n\n- one\n- two\n\n  second paragraph\n  - nested\n\n- [ ] a task\n\n> quoted\n\n> [!NOTE]\n> noted\n\n<details open>\n<summary>More</summary>\n\nshown body\n\n</details>\n\n| a | b |\n|---|---|\n| c | d |\n\n```rust\nfn main() {}\n```\n\n```diff\n-old\n+new\n\n same\n```\n";
const HELD: &str = "Noted[^1] here.\n\n1. first\n2. second\n   - nested\n\n> - a quoted item\n\n> [!TIP]\n> - an alert's item\n\n<details open>\n<summary>\n  Summary   <b>label</b>\n</summary>\n\n- folded item\n\n</details>\n\n[^1]: the note\n";

type Doc = (String, Option<f32>);

fn markdown((src, measure): &Doc) -> Markdown {
    let style = MarkdownStyle::from_kit(&Kit::neutral(true));
    let style = match measure {
        Some(m) => style.text_width(480.0).prose_measure(*m).prose_lines(*m * 0.75),
        None => style,
    };
    Markdown::new(src.clone()).style(style).selectable(true)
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

#[test]
fn part_of_a_text_is_the_bytes_it_was_written_in() {
    // Right-to-left prose wraps its code in direction marks, and tabs draw as spaces in this font.
    let src = "\u{5e9}\u{5dc}\u{5d5}\u{5dd} `one` \u{5e2}\u{5d5}\u{5dc}\u{5dd} `two`\n\n```diff\n-\told\n+\tnew\n```\n";
    fn drawn(src: &str) -> Markdown {
        let style = MarkdownStyle::from_kit(&Kit::neutral(true)).code_block_font(TextStyle::new(13.0, 400.0));
        Markdown::new(src.to_owned()).style(style).selectable(true)
    }
    fn view(src: &String, _: &mut Cx<String>) -> El {
        col().w_full().child(drawn(src).build(&Kit::neutral(true)).key("md"))
    }
    let mut rt = Runtime::new(src.to_owned(), view, (480.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    let root = elements.iter().find(|e| e.key.as_deref() == Some("md")).expect("the document").path.clone();
    let rendered = drawn(src).rendered();
    for word in ["two", "new"] {
        let (path, at) = elements
            .iter()
            .find_map(|e| Some((e.path.clone(), e.text.as_deref()?.find(word)?)))
            .unwrap_or_else(|| panic!("no {word}"));
        rt.update(move |_, tx| tx.select_text(path, at..at + 3));
        rt.frame(1.0 / 60.0);
        let selection = rt.selection().expect("a selection");
        let piece = selection.texts().iter().find(|p| p.is_selected()).expect("the word");
        assert_eq!(piece.text(), word);
        let (i, range) = rendered.text_at(&root, piece).expect("its text");
        let written: Vec<&str> = rendered.source_ranges(src, i, range).into_iter().map(|r| &src[r]).collect();
        assert_eq!(written, [word]);
    }
}

#[test]
fn blocks_span_their_lines_and_texts_say_where_they_sit() {
    use TextStep::*;
    let src = "# Title\n\n```\ncode\n```\n\n- a\n- b\n\n| h |\n|---|\n| c |\n\n<details><summary>More</summary>\n\nbody\n\n</details>\n";
    let rendered = Markdown::new(src).rendered();
    let blocks: Vec<&str> = rendered.block_sources().iter().map(|r| &src[r.clone()]).collect();
    assert_eq!(blocks[..3], ["# Title", "```\ncode\n```", "- a\n- b"]);
    let places: Vec<&[TextStep]> = (0..rendered.texts().count()).map(|i| rendered.place(i)).collect();
    let want: [&[TextStep]; 8] = [
        &[Block(0)],
        &[Block(1)],
        &[Block(2), Item(0), Block(0)],
        &[Block(2), Item(1), Block(0)],
        &[Block(3), Head, Cell(0)],
        &[Block(3), Row(0), Cell(0)],
        &[Block(4), Block(0)],
        &[Block(4), Block(1)],
    ];
    assert_eq!(places, want);
}

#[test]
fn a_summary_maps_its_collapsed_words_to_their_source() {
    let rendered = Markdown::new(HELD).rendered();
    let i = rendered.texts().position(|t| t == "Summary label").expect("the summary");
    let source = |r| rendered.source_ranges(HELD, i, r).into_iter().map(|r| &HELD[r]).collect::<Vec<_>>();
    assert_eq!(source(0..7), ["Summary"]);
    assert_eq!(source(8..13), ["label"]);
}
