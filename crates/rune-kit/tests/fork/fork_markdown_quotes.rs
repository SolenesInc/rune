//! GFM alerts and `<details>` blocks in a [`Markdown`].

use rune::{Color, Cx, El, ElementInfo, Env, Runtime, col};
use rune_kit::markdown::{Alert, Block, Case, Markdown, Quote, QuoteKind, find, parse};
use rune_kit::{Kit, MarkdownStyle};

fn view(src: &String, _: &mut Cx<String>) -> El {
    col().w_full().child(Markdown::new(src.clone()).build(&Kit::neutral(true)))
}

fn laid_out(src: &str) -> Runtime<String> {
    let mut rt = Runtime::new(src.to_owned(), view, (480.0, 800.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn shows<S>(rt: &Runtime<S>, words: &str) -> bool {
    rt.elements().iter().any(|e| e.text.as_deref() == Some(words))
}

fn quote(b: &Block) -> &Quote {
    match b {
        Block::Quote(q) => q,
        other => panic!("not a quote: {other:?}"),
    }
}

fn words(b: &Block) -> &str {
    match b {
        Block::Para(i) => &i.text,
        other => panic!("not a paragraph: {other:?}"),
    }
}

#[test]
fn an_alert_parses_to_its_kind_without_its_marker_and_maps_to_source() {
    let src = "> [!WARNING]\n> Mind the gap.\n\n> [!note]\n> Lower case.\n\n> [!NOPE]\n> A quote.\n";
    let b = parse(src);
    assert_eq!(quote(&b[0]).kind, QuoteKind::Alert(Alert::Warning));
    assert_eq!(words(&quote(&b[0])[0]), "Mind the gap.");
    assert_eq!(quote(&b[1]).kind, QuoteKind::Alert(Alert::Note));
    assert_eq!(quote(&b[2]).kind, QuoteKind::Plain);
    assert!(words(&quote(&b[2])[0]).starts_with("[!NOPE]"));
    let gap = src.find("gap").unwrap();
    assert_eq!(find(src, "gap", Case::Insensitive), vec![vec![gap..gap + 3]]);
}

#[test]
fn an_alert_shows_its_icon_and_title_beside_a_rule_as_tall_as_its_box() {
    let rt = laid_out("> [!IMPORTANT]\n> One line changes behavior.\n");
    let elements = rt.elements();
    let alert = elements.iter().find(|e| e.role == "note").expect("the alert");
    assert_eq!(alert.label.as_deref(), Some("Important"));
    let title = elements.iter().find(|e| e.text.as_deref() == Some("Important")).expect("the title");
    let icon = elements.iter().find(|e| e.key.as_deref() == Some("icon")).expect("the icon");
    assert!(icon.rect[0] + icon.rect[2] <= title.rect[0], "the icon stands before the title");
    assert_eq!(icon.text_color, title.text_color);
    let rule = elements
        .iter()
        .find(|e| e.rect[2] == 3.0 && e.fill == title.text_color.expect("the title's colour"))
        .expect("the rule");
    assert_eq!((rule.rect[1], rule.rect[3]), (alert.rect[1], alert.rect[3]), "the rule spans the padding too");
    assert!(title.rect[1] >= alert.rect[1] + 8.0, "the title sits inside the padding");
    assert!(shows(&rt, "One line changes behavior."));
    assert!(!elements.iter().any(|e| e.text.as_deref().is_some_and(|t| t.contains("[!"))), "the marker is not drawn");
}

#[test]
fn an_alert_does_not_turn_bare_links_on() {
    use rune_kit::markdown::{Dialect, parse_with};
    let blocks = parse_with("> [!TIP]\n> See https://x.dev now.\n", Dialect::new().autolink(false));
    let Block::Para(p) = &quote(&blocks[0])[0] else { panic!("{blocks:?}") };
    assert!(p.links.is_empty(), "{p:?}");
}

#[test]
fn a_details_block_holds_its_summary_and_markdown_body_and_maps_to_source() {
    let src = "Intro\n\n<details>\n<summary>More <b>here</b></summary>\n\n- one\n- two\n\n</details>\n\n<details open><summary>Open</summary>\n\nShown\n\n</details>\n\nAfter\n";
    let b = parse(src);
    assert_eq!(b.len(), 4, "{b:?}");
    let more = quote(&b[1]);
    assert_eq!(more.kind, QuoteKind::Details { open: false });
    assert_eq!(words(&more[0]), "More here");
    assert!(matches!(&more[1], Block::List { items, .. } if items.len() == 2), "{more:?}");
    assert_eq!(quote(&b[2]).kind, QuoteKind::Details { open: true });
    assert_eq!(words(&b[3]), "After");
    for word in ["here", "two", "Shown"] {
        let at = src.find(word).unwrap();
        assert_eq!(find(src, word, Case::Sensitive), vec![vec![at..at + word.len()]]);
    }
}

#[test]
fn a_details_block_ends_with_what_holds_it() {
    let unclosed = parse("<details><summary>Cut</summary>\n\nstill arriving");
    assert_eq!(quote(&unclosed[0]).len(), 2, "an unclosed block holds the rest: {unclosed:?}");
    let listed = parse("- <details>\n  <summary>In an item</summary>\n\n  body\n- next\n\nAfter\n");
    let Block::List { items, .. } = &listed[0] else { panic!("{listed:?}") };
    assert_eq!(items.len(), 2, "the next item is not in the block: {listed:?}");
    assert_eq!(quote(&items[0][0]).len(), 2);
    assert_eq!(words(&listed[1]), "After");
}

#[derive(Default)]
struct Folds {
    src: String,
    flipped: Vec<usize>,
}

fn folding(s: &Folds, _: &mut Cx<Folds>) -> El {
    let flipped = s.flipped.clone();
    let md = Markdown::new(s.src.clone()).details(
        move |at, open| open != flipped.contains(&at),
        |s: &mut Folds, at, _open, tx| {
            tx.instant();
            match s.flipped.iter().position(|&f| f == at) {
                Some(i) => drop(s.flipped.remove(i)),
                None => s.flipped.push(at),
            }
        },
    );
    col().w_full().child(md.build(&Kit::neutral(true)))
}

fn summary(rt: &Runtime<Folds>, name: &str) -> ElementInfo {
    rt.elements().into_iter().find(|e| e.role == "button" && e.label.as_deref() == Some(name)).unwrap_or_else(|| panic!("no summary {name:?}"))
}

fn press(rt: &mut Runtime<Folds>, name: &str) {
    let r = summary(rt, name).rect;
    let (x, y) = (r[0] + 4.0, r[1] + r[3] * 0.5);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

#[test]
fn a_details_block_opens_and_closes_from_its_summary_as_the_app_says() {
    // Text above the block moves its tag, in a quote as at the top level.
    for (before, prefix) in [("", ""), ("Above.\n\n", ""), ("Above.\n\n", "> ")] {
        let lines = ["<details>", "<summary>More</summary>", "", "Hidden body", "", "</details>"];
        let src = lines.iter().fold(before.to_owned(), |s, l| s + prefix + l + "\n");
        let at = src.find("<details>").unwrap();
        let mut rt = Runtime::new(Folds { src: src.clone(), ..Folds::default() }, folding, (480.0, 800.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert_eq!(summary(&rt, "More").expanded, Some(false));
        assert!(!shows(&rt, "Hidden body"));

        press(&mut rt, "More");
        assert_eq!(rt.state.flipped, [at], "{src:?}");
        assert_eq!(summary(&rt, "More").expanded, Some(true));
        assert!(shows(&rt, "Hidden body"));
        press(&mut rt, "More");
        assert!(rt.state.flipped.is_empty());
        assert!(!shows(&rt, "Hidden body"));

        assert!(shows(&laid_out(&src), "Hidden body"), "without a handler the body shows");
    }
}

#[test]
fn a_folded_block_keeps_the_code_after_it_in_its_own_language_and_the_tasks_in_their_own_state() {
    let src = "<details>\n<summary>More</summary>\n\n```python\ndef hidden(): pass\n```\n\n- [x] hidden task\n\n</details>\n\n```rust\nfn shown() {}\n```\n\n- [ ] shown task\n";
    let after = src.split("</details>\n\n").nth(1).unwrap();
    let mut folded = Runtime::new(Folds { src: src.to_owned(), ..Folds::default() }, folding, (480.0, 800.0), Env::new(true, 1.0));
    folded.frame(0.0);
    let alone = laid_out(after);
    let code = |e: &ElementInfo| e.text.as_deref() == Some("fn shown() {}");
    let (a, b) = (folded.elements(), alone.elements());
    assert_eq!(a.iter().find(|e| code(e)).expect("the code").text_color, b.iter().find(|e| code(e)).expect("the code").text_color);
    let checked: Vec<_> = a.iter().filter(|e| e.role == "checkbox").map(|e| e.label.clone()).collect();
    assert_eq!(checked, [Some("shown task".to_owned())]);
}

#[test]
fn words_know_whether_they_take_a_quotes_own_colour() {
    use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
    type Seen = Rc<RefCell<BTreeMap<String, (bool, bool)>>>;
    fn listening(seen: &Seen, _: &mut Cx<Seen>) -> El {
        let src = "Outside\n\n> Plain\n\n> | Head |\n> |---|\n> | Cell |\n\n> [!NOTE]\n> Alert\n\n<details>\n<summary>More</summary>\n\nFolded\n\n</details>\n\n> > [!TIP]\n> > Alert in a quote\n";
        let seen = seen.clone();
        col().w_full().child(
            Markdown::new(src.to_owned())
                .on_inline_text(move |words, text| {
                    seen.borrow_mut().insert(text.trim().to_owned(), (words.in_quote(), words.in_quote_ink()));
                    Default::default()
                })
                .style(MarkdownStyle::neutral(true).quote(Color::WHITE, 2.0, 12.0, Color::WHITE))
                .build(&Kit::neutral(true)),
        )
    }
    let seen = Seen::default();
    let mut rt = Runtime::new(seen.clone(), listening, (480.0, 800.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let seen = seen.borrow();
    let expected = [
        ("Outside", (false, false)),
        ("Plain", (true, true)),
        ("Head", (true, true)),
        ("Cell", (true, true)),
        ("Alert", (true, false)),
        ("Folded", (true, false)),
        ("Alert in a quote", (true, true)),
    ];
    for (words, takes) in expected {
        assert_eq!(seen.get(words), Some(&takes), "{words:?} (in a quote, in its colour)");
    }
}
