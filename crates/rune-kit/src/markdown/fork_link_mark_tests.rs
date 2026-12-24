//! The app's say in a link: its own icon before it, or no link at all; and where a wrapped link's
//! underline ends.

use super::*;
use rune::{Cx, Env, InlineIcon, Key, KeyEvent, Mods, Pixels, Runtime};

const LINE: Color = Color { r: 0.0, g: 1.0, b: 0.0, a: 1.0 };
const CODE_LINK: Color = Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
const HOVER_LINE: Color = Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };

struct App {
    src: String,
    web_icons: bool,
    mark: Option<Pixels>,
    gone: bool,
    heard: Vec<String>,
}

impl App {
    fn new(src: &str) -> Self {
        App { src: src.to_owned(), web_icons: false, mark: Some(Pixels::from_rgba(8, 8, vec![255; 8 * 8 * 4])), gone: false, heard: Vec::new() }
    }
}

/// Links named "agent:..." and those to example.com take the app's icon, and "gone:..." is plain
/// text while `gone`.
fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = Kit::neutral(true);
    let style = MarkdownStyle::from_kit(&k);
    let style = if s.web_icons { style.link_icons(14.0, 4.0) } else { style };
    let (mark, gone) = (s.mark.clone(), s.gone);
    let md = Markdown::new(s.src.clone())
        .selectable(true)
        .on_link(|s: &mut App, url| s.heard.push(format!("press {url}")))
        .on_link_secondary(|s: &mut App, url, _, _| s.heard.push(format!("menu {url}")))
        .on_link_hover(|s: &mut App, url, _, _| s.heard.extend(url.map(|u| format!("hover {u}"))))
        .code_link(CODE_LINK, |code| (code.starts_with("gone:") || code.starts_with("agent:")).then(|| code.to_owned()))
        .link_help(|url| Some(url.to_owned()))
        .link_style(|_| Some((Span::new(0, 0).underline(LINE), LinkPaint::new().underline(HOVER_LINE))))
        .link_mark(move |url| {
            (url.starts_with("agent:") || url.contains("example.com")).then(|| mark.clone().map(|m| InlineIcon::image(m).size(8.0).gap(5.0))).flatten()
        })
        .link_plain(move |url| gone && url.starts_with("gone:"))
        .render(&style);
    col().w_full().child(md.key("md"))
}

fn shown(app: App, width: f32) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (width, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn rects(rt: &Runtime<App>, kind: f32) -> Vec<[f32; 4]> {
    rt.instances.iter().filter(|i| i.params[1] == kind).map(|i| i.rect).collect()
}

fn marks(rt: &Runtime<App>) -> Vec<[f32; 4]> {
    rects(rt, rune::render::KIND_IMAGE)
}

/// The underlines in `color`, top to bottom, the runs of a line joined.
fn underlines(rt: &Runtime<App>, color: Color) -> Vec<[f32; 4]> {
    let fill = color.premul_srgb(1.0);
    let mut out: Vec<[f32; 4]> = Vec::new();
    for r in rt.instances.iter().filter(|i| i.params[1] == rune::render::KIND_RECT && i.fill == fill).map(|i| i.rect) {
        match out.iter_mut().find(|o| o[1] == r[1] && (o[0] + o[2] - r[0]).abs() < 1.0) {
            Some(o) => o[2] = r[0] + r[2] - o[0],
            None => out.push(r),
        }
    }
    out.sort_by(|a, b| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap());
    out
}

/// How many letters and glyph icons, such as the globe, the text draws.
fn glyphs(rt: &Runtime<App>) -> usize {
    rects(rt, rune::render::KIND_GLYPH).len()
}

fn links(rt: &Runtime<App>) -> Vec<String> {
    fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
        if v.get("role").and_then(|r| r.as_str()) == Some("link") {
            out.push(v.get("name").and_then(|n| n.as_str()).unwrap_or_default().to_owned());
        }
        for c in v.get("children").and_then(|c| c.as_array()).into_iter().flatten() {
            walk(c, out);
        }
    }
    let mut out = Vec::new();
    walk(&rt.accessibility_json(), &mut out);
    out
}

const MIXED: &str = "Ask [Heron](agent:heron) or read [the docs](https://example.com/docs) and [the rest](https://rune.dev).";

#[test]
fn the_apps_icon_stands_before_a_link_of_any_scheme_with_web_icons_on_and_off() {
    let plain = shown(App { mark: None, ..App::new(MIXED) }, 900.0);
    assert!(marks(&plain).is_empty());
    let off = shown(App::new(MIXED), 900.0);
    let on = shown(App { web_icons: true, ..App::new(MIXED) }, 900.0);
    let globes = shown(App { web_icons: true, mark: None, ..App::new(MIXED) }, 900.0);
    for rt in [&off, &on] {
        let (marks, lines) = (marks(rt), underlines(rt, LINE));
        assert_eq!((marks.len(), lines.len()), (2, 3));
        for (mark, line) in marks.iter().zip(&lines) {
            assert_eq!(mark[2], 8.0);
            assert!((line[0] - (mark[0] + 8.0 + 5.0)).abs() <= 1.0, "the link starts the gap after its icon: {mark:?} {line:?}");
        }
    }
    let text = glyphs(&plain);
    assert_eq!(glyphs(&off), text);
    assert_eq!(glyphs(&globes), text + 2, "without the app's icons both web links show a globe");
    assert_eq!(glyphs(&on), text + 1, "the app's icon stands in place of the globe, and only there");
}

#[test]
fn a_link_with_an_icon_still_opens_and_copies_as_its_words_and_one_without_words_has_none() {
    let mut rt = shown(App::new("Ask [Heron](agent:heron) now[](agent:none)."), 480.0);
    assert_eq!(marks(&rt).len(), 1);
    let line = underlines(&rt, LINE)[0];
    let at = (line[0] + line[2] / 2.0, line[1] - 5.0);
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    rt.frame(0.1);
    rt.pointer_up(at.0, at.1);
    rt.frame(0.2);
    assert!(rt.state.heard.contains(&"press agent:heron".to_owned()), "{:?}", rt.state.heard);
    rt.update(|_, tx| tx.select_all_text("md"));
    rt.frame(1.0);
    assert_eq!(rt.selected_text().as_deref(), Some("Ask Heron now."));
}

#[test]
fn code_that_names_a_thing_takes_the_look_of_its_link_at_rest_and_under_the_pointer() {
    let mut rt = shown(App::new("Ask `agent:heron` or run `cargo test`."), 480.0);
    let (marks, resting) = (marks(&rt), underlines(&rt, LINE));
    assert_eq!((marks.len(), resting.len(), links(&rt).len()), (1, 1, 1));
    assert!((resting[0][0] - (marks[0][0] + 13.0)).abs() <= 1.0, "{marks:?} {resting:?}");
    assert!(rt.instances.iter().any(|i| i.fill == CODE_LINK.premul_srgb(1.0)), "a look with no ink leaves the code link's");
    rt.pointer_move(resting[0][0] + 10.0, resting[0][1] - 5.0);
    rt.frame(1.0);
    assert_eq!((underlines(&rt, LINE).len(), underlines(&rt, HOVER_LINE).len()), (0, 1));
}

#[test]
fn links_that_touch_each_take_their_icon() {
    let rt = shown(App::new("([Heron](agent:heron)/[Ledger](agent:ledger)) and [Wren](agent:wren)[Crow](agent:crow)."), 600.0);
    assert_eq!(marks(&rt).len(), 4);
}

#[test]
fn the_icon_never_parts_from_the_first_word_of_its_link() {
    let mut wrapped = 0;
    for width in 60..320 {
        let rt = shown(App::new("Please ask ([Heron of the marsh](agent:heron)) about it."), width as f32);
        let (marks, lines) = (marks(&rt), underlines(&rt, LINE));
        let (mark, first) = (marks[0], lines[0]);
        assert!(mark[1] < first[1] && first[1] - mark[1] < 16.0, "at {width} the icon is on another line: {mark:?} {first:?}");
        assert!((first[0] - (mark[0] + 13.0)).abs() <= 1.0, "at {width} the icon is off its word: {mark:?} {first:?}");
        wrapped += usize::from(lines.len() > 1);
    }
    assert!(wrapped > 20, "the widths wrap the link");
}

#[test]
fn a_table_column_makes_room_for_the_icons_in_it() {
    let src = "| who | what |\n|---|---|\n| [Heron](agent:heron) and [Wren](agent:wren) | one |\n";
    let height = |app: App| {
        let rt = shown(app, 600.0);
        let e = rt.elements().into_iter().find(|e| e.text.as_deref().is_some_and(|t| t.starts_with("Heron"))).unwrap();
        (e.rect[3], marks(&rt).len())
    };
    let (bare, none) = height(App { mark: None, ..App::new(src) });
    let (marked, two) = height(App::new(src));
    assert_eq!((none, two), (0, 2));
    assert_eq!(marked, bare, "the cell keeps to one line");
}

#[test]
fn a_link_follows_the_app_when_its_icon_changes_or_the_thing_goes() {
    let mut rt = shown(App { mark: None, ..App::new("Ask [Heron](agent:heron) of [Reed](gone:reed).") }, 480.0);
    assert_eq!((marks(&rt).len(), links(&rt)), (0, vec!["Heron".to_owned(), "Reed".to_owned()]));
    rt.update(|s, _| s.mark = App::new("").mark);
    rt.frame(1.0);
    assert_eq!(marks(&rt).len(), 1);
    rt.update(|s, _| s.gone = true);
    rt.frame(2.0);
    assert_eq!((underlines(&rt, LINE).len(), links(&rt)), (1, vec!["Heron".to_owned()]));
    rt.update(|s, _| s.gone = false);
    rt.frame(3.0);
    assert_eq!(links(&rt), ["Heron", "Reed"]);
}

#[test]
fn a_link_the_app_calls_plain_is_the_text_around_it() {
    // The same words, as a link that is gone and as no link.
    let inks = |src: &str| {
        let rt = shown(App { gone: true, ..App::new(src) }, 480.0);
        assert!(underlines(&rt, LINE).is_empty());
        rt.instances.iter().map(|i| (i.rect, i.fill)).collect::<Vec<_>>()
    };
    assert_eq!(inks("So **[Reed *the* bird](gone:reed) went**."), inks("So **Reed *the* bird went**."));
    let coded = |gone| shown(App { gone, ..App::new("Read `gone:notes` first.") }, 480.0);
    let inked = |rt: &Runtime<App>| rt.instances.iter().any(|i| i.fill == CODE_LINK.premul_srgb(1.0));
    let (code, link) = (coded(true), coded(false));
    assert_eq!((links(&link).len(), inked(&link)), (1, true));
    assert_eq!((links(&code).len(), inked(&code)), (0, false), "code that names a thing that is gone is code");

    for gone in [false, true] {
        let mut rt = shown(App { gone, ..App::new("[Reed went](gone:reed)") }, 480.0);
        assert_eq!(links(&rt).len(), usize::from(!gone), "the link role");
        let e = rt.elements().into_iter().find(|e| e.text.as_deref() == Some("Reed went")).unwrap();
        let at = (e.rect[0] + 10.0, e.rect[1] + e.rect[3] / 2.0);
        rt.pointer_move(at.0, at.1);
        rt.frame(0.1);
        assert_eq!(rt.cursor(), if gone { Cursor::Text } else { Cursor::Pointer });
        rt.pointer_down(at.0, at.1);
        rt.frame(0.2);
        rt.pointer_up(at.0, at.1);
        rt.frame(0.3);
        rt.secondary_down(at.0, at.1);
        rt.frame(0.4);
        rt.secondary_up(at.0, at.1);
        rt.frame(0.5);
        let all = ["hover gone:reed", "press gone:reed", "menu gone:reed"];
        assert_eq!(rt.state.heard, if gone { &[][..] } else { &all[..] });

        let mut rt = shown(App { gone, ..App::new("[Reed went](gone:reed)") }, 480.0);
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
        rt.frame(0.1);
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.frame(0.2);
        assert_eq!(rt.state.heard.iter().any(|h| h == "press gone:reed"), !gone, "a Tab stop: {:?}", rt.state.heard);
    }
}

#[test]
fn a_wrapped_links_underline_ends_at_the_last_word_of_each_line() {
    let words = "the long name of a link that wraps over a few lines of its paragraph";
    let font = MarkdownStyle::from_kit(&Kit::neutral(true)).body;
    for width in [150.0, 190.0, 233.0] {
        let mut rt = shown(App::new(&format!("[{words}](https://rune.dev)")), width);
        let lines: Vec<f32> = rune::text::measure_lines(words, font, Some(width))
            .into_iter()
            .map(|(r, _)| rune::text::measure(words[r].trim_end(), &[], font, None).0)
            .collect();
        assert!(lines.len() > 1);
        let ends = |rt: &Runtime<App>, color| underlines(rt, color).iter().map(|r| r[0] + r[2]).collect::<Vec<f32>>();
        let near = |got: &[f32]| got.len() == lines.len() && got.iter().zip(&lines).all(|(a, b)| (a - b).abs() <= 1.0);
        let resting = ends(&rt, LINE);
        assert!(near(&resting), "at rest, {width} wide: {resting:?}, the words end at {lines:?}");
        rt.pointer_move(20.0, 10.0);
        rt.frame(1.0);
        let hovered = ends(&rt, HOVER_LINE);
        assert!(near(&hovered), "under the pointer, {width} wide: {hovered:?}, the words end at {lines:?}");
        assert!(ends(&rt, LINE).is_empty(), "the hover line covers the resting one");
    }
}
