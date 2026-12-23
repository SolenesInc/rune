//! A terminal row with a reading line reads the spaces before the cursor, so a reader finds the cursor after a prompt's
//! space and not on the prompt.

use rune::{Cx, El, Env, GridRow, Runtime, TextStyle, grid};

fn view(caret: &u16, _: &mut Cx<u16>) -> El {
    let style = TextStyle::new(16.0, 400.0);
    let row = GridRow::new("", Vec::new(), style).reading_line("$         ");
    grid(10, 8.0, 16.0, vec![row.into()])
        .size(80.0, 16.0)
        .key("terminal")
        .role("terminal")
        .label("Terminal")
        .grid_caret(*caret, 0)
}

#[test]
fn the_caret_after_a_prompts_space_reads_after_the_space() {
    let mut rt = Runtime::new(2, view, (80.0, 16.0), Env::new(true, 1.0));
    for col in [2, 1, 5] {
        rt.update(|caret, _| *caret = col);
        rt.frame(0.0);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains(&format!("\"selection\":[1,{col},1,{col}]")), "{tree}");
    }
}
