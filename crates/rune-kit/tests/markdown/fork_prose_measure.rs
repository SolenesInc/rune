//! `Markdown::copy_source` under `MarkdownStyle::prose_measure`: a top-level list held to the
//! measure keeps its block key on the row that holds it, so copying takes its source.

use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit::{Kit, Markdown, MarkdownStyle};

const SRC: &str = "# Title\n\nHello **world** and [link](https://x.dev/a).\n\n- alpha\n- [x] beta\n\n```rust\nfn main() {}\n```\n\nLast *line*.\n";

fn copy<T: 'static>(rt: &mut Runtime<T>, clipboard: &rune::clipboard::MemoryClipboard, f: impl FnOnce(&mut rune::Tx)) -> String {
    rt.update(|_, tx| f(tx));
    rt.frame(1.0 / 60.0);
    rt.key(KeyEvent { key: Key::Command('c'), mods: Mods { cmd: true, ..Mods::default() } });
    rt.frame(1.0 / 60.0);
    clipboard.text().map(|t| t.to_string()).unwrap_or_default()
}

fn held(_: &(), _: &mut Cx<()>) -> El {
    let k = Kit::neutral(true);
    let style = MarkdownStyle::from_kit(&k).prose_measure(320.0);
    col().w_full().padding(10.0).child(Markdown::new(SRC).style(style).selectable(true).copy_source(true).build(&k).key("note"))
}

#[test]
fn held_to_a_prose_measure_copying_takes_the_source_of_a_whole_list() {
    let mut rt = Runtime::new((), held, (480.0, 800.0), Env::new(true, 2.0));
    rt.frame(0.0);
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    assert_eq!(copy(&mut rt, &clipboard, |tx| tx.select_all_text("note/b2")), "- alpha\n- [x] beta", "a whole list");
    let alpha = rt.elements().into_iter().find(|e| e.path.ends_with("note/b2/#1/i0/#1/b0")).expect("alpha").path;
    assert_eq!(copy(&mut rt, &clipboard, |tx| tx.select_all_text(alpha)), "- alpha", "a whole item, as upstream copies one unmeasured");
}
