use std::time::Duration;

use crate::time::Instant;
use crate::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, el};

#[derive(Default)]
struct Seen {
    keys: Vec<(Key, Option<Instant>)>,
}

fn view(_: &Seen, _: &mut Cx<Seen>) -> El { el().size(100.0, 100.0) }

fn app() -> Runtime<Seen> {
    let mut rt = Runtime::new(Seen::default(), view, (100.0, 100.0), Env::new(true, 1.0));
    rt.on_key = Some(|s, e, tx| { s.keys.push((e.key.clone(), tx.input_time())); true });
    rt.frame(0.0);
    rt
}

#[test]
fn input_fed_to_a_runtime_under_an_arrival_keeps_that_arrival_time() {
    let mut rt = app();
    let ago = Duration::from_millis(300);
    let before = crate::time::now();
    let after = {
        let _arrival = crate::input_arrived(ago);
        let after = crate::time::now();
        rt.key(KeyEvent { key: Key::Down, mods: Mods::default() });
        after
    };
    rt.key(KeyEvent { key: Key::Up, mods: Mods::default() });
    rt.frame(0.0);
    let keys = &rt.state.keys;
    let arrived = keys[0].1.expect("the key under the arrival has its time");
    assert!((before - ago..=after - ago).contains(&arrived), "it arrived 300 ms before it was fed");
    assert_eq!(keys[1], (Key::Up, None), "the arrival ends with its guard");
}
