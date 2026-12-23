//! A frame that settles twice keeps the memos parked before it, however many elements came since.

use rune::{Cx, El, Env, Runtime, col, memo, text};

struct Shown {
    page: bool,
    rows: usize,
}

fn view(s: &Shown, cx: &mut Cx<Shown>) -> El {
    let page = s.page.then(|| {
        memo("page", (), || {
            col().children((0..100).map(|n| text(format!("page {n}"))))
        })
    });
    let height = cx.layout("rows").map_or(0.0, |[_, _, _, h]| h);
    col()
        .children(page)
        .child(
            col()
                .key("rows")
                .children((0..s.rows).map(|n| text(format!("row {n}")))),
        )
        .child(text(format!("{height} high")))
}

#[test]
fn a_parked_memo_outlives_frames_that_settle_twice_while_rows_are_added() {
    let mut rt = Runtime::new(
        Shown {
            page: true,
            rows: 1,
        },
        view,
        (300.0, 200.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.update(|s, _| s.page = false);
    rt.frame(0.0);
    for rows in 2..200 {
        rt.update(move |s, _| s.rows = rows);
        rt.frame(0.0);
    }
    rt.update(|s, _| s.page = true);
    rt.frame(0.0);
    let said = |words: &str| {
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some(words))
    };
    assert!(
        said("page 99") && said("row 198"),
        "the page is whole again beside every row"
    );
}
