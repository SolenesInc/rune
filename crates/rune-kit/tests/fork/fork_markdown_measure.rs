//! `MarkdownStyle::prose_measure` and `prose_lines`, and hyphenated names in inline code.

use rune::{Cx, El, ElementInfo, Env, Image, ImageCache, Key, KeyEvent, Mods, Runtime, col};
use rune_kit::markdown::{Markdown, MarkdownStyle};
use rune_kit::Kit;

type Doc = (String, f32, fn(MarkdownStyle) -> MarkdownStyle);

/// A picture 1200 wide.
fn wide_picture() -> Image {
    thread_local! {
        static WIDE: Image = {
            let image = ImageCache::new(std::sync::Arc::new(|| {})).rgba(1200, 8, [40u8, 80, 120, 255].repeat(1200 * 8));
            image.wait().unwrap();
            image
        };
    }
    WIDE.with(Clone::clone)
}

fn view((src, column, set): &Doc, _: &mut Cx<Doc>) -> El {
    let style = set(MarkdownStyle::from_kit(&Kit::neutral(true)).table_full_width(true).text_width(*column));
    let md = Markdown::new(src.clone()).style(style).images(|_| Some(wide_picture()));
    col().w_full().child(md.build(&Kit::neutral(true)))
}

fn elements(src: &str, column: f32, set: fn(MarkdownStyle) -> MarkdownStyle) -> Vec<ElementInfo> {
    let mut rt = Runtime::new((src.to_owned(), column, set), view, (column, 1600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.elements()
}

fn end(e: &ElementInfo) -> f32 {
    (e.rect[0] + e.rect[2]).round()
}

fn text_at<'a>(elements: &'a [ElementInfo], start: &str) -> &'a ElementInfo {
    let found = elements.iter().find(|e| e.text.as_deref().is_some_and(|t| t.starts_with(start)));
    found.unwrap_or_else(|| panic!("no text {start:?}"))
}

fn ends_of(elements: &[ElementInfo], role: &str) -> Vec<f32> {
    elements.iter().filter(|e| e.role == role).map(end).collect()
}

#[test]
fn prose_sits_centred_at_its_measure_while_the_rest_takes_the_column() {
    let src = "# Heading\n\nA paragraph long enough to wrap if it had to, and then some more words after that.\n\n- an item\n\n> a quote\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n\n---\n\n![Wide](wide.png)\n";
    let spans = |column: f32| {
        let elements = elements(src, column, |s| s.prose_measure(760.0));
        (0..8)
            .map(|i| {
                let key = format!("b{i}");
                let block = elements.iter().find(|e| e.key.as_deref() == Some(&key)).unwrap_or_else(|| panic!("no {key}"));
                let within = format!("{}/measure", block.path);
                let e = elements.iter().find(|e| e.path == within).unwrap_or(block);
                (e.rect[0].round(), e.rect[2].round())
            })
            .collect::<Vec<_>>()
    };
    // Heading, paragraph, list, quote, table, code, rule and picture.
    let (prose, holds, column) = ((420.0, 760.0), (420.0, 1180.0), (0.0, 1600.0));
    assert_eq!(spans(1600.0), [prose, prose, holds, holds, column, column, column, (200.0, 1200.0)]);
    assert_eq!(spans(500.0), [(0.0, 500.0); 8], "a narrow column is filled");
}

#[test]
fn in_a_list_or_quote_lines_and_code_keep_the_measure_while_pictures_and_tables_run_on() {
    let src = "- An item long enough to wrap at the measure if it had to, and then some more words after that.\n\n  ![Wide](wide.png)\n\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n\n  ```rust\n  fn main() {}\n  ```\n\n  <details open><summary>More</summary>\n\n  A folded line long enough to wrap at the measure if it had to, and then some more words after that.\n\n  ![Wide](wide.png)\n\n  </details>\n\n> A quote long enough to wrap at the measure if it had to, and then some more words after that.\n>\n> ![Wide](wide.png)\n>\n> | a | b |\n> |---|---|\n> | 1 | 2 |\n>\n> ```rust\n> fn main() {}\n> ```\n";
    let ends = |column: f32| {
        let elements = elements(src, column, |s| s.prose_measure(620.0));
        let lines = ["An item", "A folded line", "A quote"].map(|t| end(text_at(&elements, t)));
        (lines, ends_of(&elements, "image"), ends_of(&elements, "table"), ends_of(&elements, "code"))
    };
    assert_eq!(ends(1600.0), ([1110.0; 3], vec![1600.0; 3], vec![1600.0; 2], vec![1110.0; 2]));
    let (lines, pictures, tables, code) = ends(500.0);
    assert!(lines.iter().chain(&pictures).chain(&tables).chain(&code).all(|end| *end <= 500.0), "everything fits a narrow column");
}

#[test]
fn prose_lines_end_short_of_the_measure() {
    const LONG: &str = "words long enough to fill the line and wrap at least once, whatever the measure turns out to be, because they go on and on past the end of it";
    let src = format!("# Heading {LONG}\n\nParagraph {LONG}\n\n- Item {LONG}\n\n  ```\n  code\n  ```\n\n> Quote {LONG}\n\n| a | b |\n|---|---|\n| 1 | 2 |\n");
    let spans = |column: f32| {
        let elements = elements(&src, column, |s| s.prose_measure(736.0).prose_lines(560.0));
        let line = |t: &str| {
            let e = text_at(&elements, t);
            ((e.rect[0] + e.inset[0]).round(), (e.rect[0] + e.rect[2] - e.inset[2]).round())
        };
        let lines = ["Heading", "Paragraph", "Item", "Quote"].map(line);
        assert_eq!(text_at(&elements, "Heading").key.as_deref(), Some("b0"), "a selection finds a text by its block's key");
        (lines, ends_of(&elements, "code"), ends_of(&elements, "table"))
    };
    let ([heading, paragraph, item, quote], code, table) = spans(1600.0);
    assert_eq!([heading, paragraph], [(432.0, 992.0); 2]);
    assert!(item.0 > 432.0 && quote.0 > 432.0, "an item and a quote sit in from the start: {item:?} {quote:?}");
    assert_eq!([item.1, quote.1], [992.0; 2], "their lines end where the others do");
    assert_eq!(code, [1168.0], "an item's code runs to the end of the measure");
    assert_eq!(table, [1600.0], "a table still takes the column");
    let ([heading, paragraph, item, quote], code, _) = spans(500.0);
    assert_eq!([heading, paragraph], [(0.0, 500.0); 2], "a narrow column is filled");
    assert_eq!([item.1, quote.1, code[0]], [500.0; 3]);
}

#[test]
fn copying_a_measured_list_takes_its_source() {
    const SRC: &str = "# Title\n\n- alpha\n- [x] beta\n\nLast *line*.\n";
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let kit = Kit::neutral(true);
        let style = MarkdownStyle::from_kit(&kit).prose_measure(320.0);
        col().w_full().child(Markdown::new(SRC).style(style).selectable(true).copy_source(true).build(&kit).key("note"))
    }
    let mut rt = Runtime::new((), view, (480.0, 800.0), Env::new(true, 2.0));
    rt.frame(0.0);
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    let alpha = rt.elements().into_iter().find(|e| e.text.as_deref() == Some("alpha")).expect("the item").path;
    let mut copied = |path: String| {
        rt.update(|_, tx| tx.select_all_text(path));
        rt.frame(1.0 / 60.0);
        rt.key(KeyEvent { key: Key::Command('c'), mods: Mods { cmd: true, ..Mods::default() } });
        rt.frame(1.0 / 60.0);
        clipboard.text().map(|t| t.to_string()).unwrap_or_default()
    };
    assert_eq!(copied("note/b1".into()), "- alpha\n- [x] beta", "a whole list");
    assert_eq!(copied(alpha), "- alpha", "a whole item");
}

#[test]
fn a_hyphenated_name_in_code_stays_whole_unless_it_is_wider_than_its_line() {
    let size = |src: &str, column: f32| elements(src, column, |s| s).into_iter().find_map(|e| e.text_size).expect("the paragraph");
    for column in (140..480).step_by(4).map(|w| w as f32) {
        assert_eq!(
            size("The first run used `cargo-mutants` and then `git add -p` twice.", column),
            size("The first run used `cargo_mutants` and then `git add _p` twice.", column),
            "a hyphen in code is no place to end a line, at {column}"
        );
    }
    assert!(
        size("Then used cargo-mutants", 150.0)[0] > size("Then used `cargo-mutants`", 150.0)[0],
        "a hyphen in prose still ends a line"
    );
    let narrow = size("Read `set-reading-text-plain-code-style` first.", 90.0);
    assert!(narrow[0] <= 90.0 && narrow[1] > 60.0, "a name wider than its line breaks inside it: {narrow:?}");
}
