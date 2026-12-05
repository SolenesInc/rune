//! `El::live_redraw`: a drawing kept outside the view paints again when its bound value changes,
//! with no commit, and only then.

use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::{Cx, El, Env, Live, Shape, canvas_with, col, el};

struct S {
    width: Rc<Cell<f32>>,
    builds: Rc<Cell<u32>>,
    redraw: Live<f32>,
    fade: Live<f32>,
}

fn view(s: &S, _: &mut Cx<S>) -> El {
    let (width, builds) = (s.width.clone(), s.builds.clone());
    let drawing = canvas_with(move |_, _| {
        builds.set(builds.get() + 1);
        Shape::new().rect([0.0, 0.0, width.get(), 10.0], Color::WHITE)
    });
    col()
        .child(drawing.key("canvas").size(100.0, 20.0).live_redraw(&s.redraw))
        .child(el().key("beside").size(100.0, 20.0).fill(Color::WHITE).live_opacity(&s.fade))
}

fn two(s: &(Rc<Cell<f32>>, [Live<f32>; 2]), _: &mut Cx<(Rc<Cell<f32>>, [Live<f32>; 2])>) -> El {
    let (width, redraws) = s;
    let mut row = crate::row();
    for (i, redraw) in redraws.iter().enumerate() {
        let width = width.clone();
        let drawing = canvas_with(move |_, _| Shape::new().rect([0.0, 0.0, if i == 0 { width.get() } else { 30.0 }, 10.0], Color::WHITE));
        row = row.child(drawing.key(format!("canvas-{i}")).size(100.0, 20.0).live_redraw(redraw));
    }
    row
}

#[test]
fn fork_a_redraw_paints_its_canvas_again_and_keeps_the_others() {
    let width = Rc::new(Cell::new(20.0));
    let redraws = [Live::new(0.0), Live::new(0.0)];
    let mut rt = Runtime::new((width.clone(), redraws.clone()), two, (200.0, 100.0), Env::new(true, 1.0));
    rt.set_paint_keep_strict(true);
    rt.frame(0.0);
    width.set(80.0);
    redraws[0].set(1.0);
    rt.frame(1.0 / 60.0);
    assert!(rt.paint_keep_last_kept() > 0, "the canvas with nothing new is copied");
    assert!(rt.instances.iter().any(|i| i.rect[2] >= 79.0), "the redrawn canvas shows its new width");
}

fn drawn(rt: &Runtime<S>) -> Vec<[f32; 4]> {
    rt.instances.iter().map(|i| i.rect).collect()
}

fn window() -> (Runtime<S>, Rc<Cell<f32>>, Rc<Cell<u32>>, Live<f32>, Live<f32>) {
    let (width, builds) = (Rc::new(Cell::new(20.0)), Rc::new(Cell::new(0)));
    let (redraw, fade) = (Live::new(0.0), Live::new(1.0));
    let state = S { width: width.clone(), builds: builds.clone(), redraw: redraw.clone(), fade: fade.clone() };
    let mut rt = Runtime::new(state, view, (200.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    (rt, width, builds, redraw, fade)
}

#[test]
fn fork_a_redraw_paints_the_new_drawing_without_a_commit() {
    let (mut rt, width, builds, redraw, _) = window();
    let (commits, paints, built) = (rt.stats.commits, rt.stats.paints, builds.get());
    let before = drawn(&rt);
    width.set(80.0);
    redraw.set(1.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(builds.get(), built + 1, "the builder ran again");
    assert_eq!(rt.stats.commits, commits, "no commit");
    assert_eq!(rt.stats.paints, paints + 1, "one paint");
    assert_ne!(drawn(&rt), before, "the paint shows the wider drawing");
}

#[test]
fn fork_a_paint_for_another_live_value_keeps_the_drawing() {
    let (mut rt, width, builds, _, fade) = window();
    let (paints, built) = (rt.stats.paints, builds.get());
    width.set(80.0);
    fade.set(0.5);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.stats.paints, paints + 1, "the fade painted");
    assert_eq!(builds.get(), built, "the drawing was not built again");
}
