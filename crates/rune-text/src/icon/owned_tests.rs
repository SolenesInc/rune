use swash::zeno::Point;

use super::super::icon_coverage_at;
use super::OwnedIcon;

#[test]
fn owned_icon_rasterizes_and_keeps_distinct_identities() {
    let circle = OwnedIcon::new(
        "circle",
        16.0,
        r#"<circle cx="8" cy="8" r="6" fill="currentColor"/>"#,
    );
    let ring = OwnedIcon::new(
        "ring",
        16.0,
        r#"<circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="2"/>"#,
    );
    let coverage_at = |view: f32, body: &str, px: u32, size: f32| icon_coverage_at(body, view, px, size, Point::new(0.0, 0.0), 1.0);
    assert_ne!(circle, ring);
    assert_eq!(circle, circle.clone());
    assert_eq!(coverage_at(circle.view(), circle.body(), 32, 32.0)[16 * 32 + 16], 255);
    assert_eq!(coverage_at(ring.view(), ring.body(), 32, 32.0)[16 * 32 + 16], 0);
    let invalid = OwnedIcon::new("bad", 0.0, r#"<circle cx="8" cy="8" r="6" fill="currentColor"/>"#);
    assert!(coverage_at(invalid.view(), invalid.body(), 16, 16.0).iter().all(|&b| b == 0));

    let mut text = crate::TextSystem::default();
    let q_circle = text.icon_quad(&circle, 24, [0.0, 0.0]).expect("circle quad");
    let q_ring = text.icon_quad(&ring, 24, [0.0, 0.0]).expect("ring quad");
    assert_ne!(q_circle.uv, q_ring.uv, "distinct owned icons must occupy distinct atlas slots");
}
