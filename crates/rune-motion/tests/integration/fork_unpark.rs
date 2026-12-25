//! A row taken back from a parked subtree is shown in the frame that shows its new parent.
use rune_motion::prelude::*;

const LIST: NodeId = NodeId(1);
const ROW: NodeId = NodeId(2);
const INSIDE: NodeId = NodeId(3);
const HOLDER: NodeId = NodeId(4);

fn mount(scene: &mut Scene, slot: u32, id: NodeId, parent: Option<NodeId>, frame: Rect) {
    scene.insert_lazy_resting_with_slot(
        slot, id, parent, None, frame, 1.0, Corners::ZERO, Color::TRANSPARENT, None, false, 0.0,
    );
}

#[test]
fn fork_a_row_unparked_under_a_parent_not_shown_yet_is_shown_with_it() {
    let mut scene = Scene::new();
    scene.insert(LIST, NodeSpec::new(Rect::new(0.0, 0.0, 200.0, 400.0)), Mount::Initial);
    mount(&mut scene, 0, ROW, Some(LIST), Rect::new(0.0, 0.0, 200.0, 20.0));
    mount(&mut scene, 1, INSIDE, Some(ROW), Rect::new(4.0, 2.0, 50.0, 16.0));
    scene.frame_at(0.0);
    assert!(scene.park_subtree(0));
    scene.frame_at(0.1);

    mount(&mut scene, 2, HOLDER, Some(LIST), Rect::new(0.0, 100.0, 200.0, 40.0));
    assert!(scene.unpark_subtree(0, Some(2)));
    scene.set_frame(LIST, Rect::new(0.0, 10.0, 200.0, 400.0), LayoutAnim::INSTANT);
    scene.frame_at(0.2);

    assert_eq!(scene.exact_rect_by_slot(0), Some(Rect::new(0.0, 110.0, 200.0, 20.0)));
    assert_eq!(scene.exact_rect_by_slot(1), Some(Rect::new(4.0, 112.0, 50.0, 16.0)));
    assert!(scene.frame_at(0.3).changed.is_empty(), "nothing is left for the next frame");
}
