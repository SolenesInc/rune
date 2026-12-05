//! A `Tx::capture_subtree` read back on the GPU answers a window that draws nothing more: an idle
//! window polls its device only when it draws or wakes, so the readback must wake it unpolled.

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::subtree_readback::SubtreeReadbackQueue;
use super::{Gpu, OFFSCREEN_FORMAT, Renderer};
use crate::{Color, Cx, El, Env, Runtime, el};

#[derive(Default)]
struct Shot {
    size: Option<Result<(u32, u32), String>>,
}

fn card(_: &Shot, _: &mut Cx<Shot>) -> El {
    el().w_full().h_full().child(el().key("card").absolute(10.0, 10.0).size(30.0, 20.0).fill(Color::WHITE))
}

#[test]
fn fork_a_subtree_readback_wakes_its_host_while_nothing_polls_the_device() {
    let Some(gpu) = Gpu::test_headless() else { return };
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let mut rt = Runtime::new(Shot::default(), card, (80.0, 40.0), Env::new(true, 1.0));
    rt.core_mut().set_subtree_capture_hosted(true);
    rt.update(|_, tx| tx.capture_subtree("card", |s: &mut Shot, taken, _| s.size = Some(taken.map(|p| p.size()))));
    rt.frame(0.0);

    let woken = Arc::new((Mutex::new(false), Condvar::new()));
    let wake = Arc::clone(&woken);
    let mut readbacks = SubtreeReadbackQueue::default();
    readbacks.submit(&gpu, &mut renderer, rt.core_mut(), move || {
        let (lock, cv) = &*wake;
        *lock.lock().unwrap() = true;
        cv.notify_all();
    });
    let (lock, cv) = &*woken;
    // A tripwire: the readback of a 30x20 card finishes in milliseconds.
    let (woke, waited) = cv.wait_timeout_while(lock.lock().unwrap(), Duration::from_secs(10), |woke| !*woke).unwrap();
    drop(woke);
    assert!(!waited.timed_out(), "the readback woke no one while nothing polled the device");

    assert!(readbacks.poll(Some(&gpu.device), false, rt.core_mut()));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.size, Some(Ok((30, 20))));
}
