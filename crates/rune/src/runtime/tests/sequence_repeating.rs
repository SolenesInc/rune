//! Fork main's row 113 (`Sequence::repeat`) is covered by upstream's `Sequence::repeating`:
//! its test, renamed to it, passes here.

use super::*;

#[test]
fn a_repeating_sequence_bounces_every_lap_without_commits_and_cools_to_rest_when_dropped() {
    fn view(bouncing: &bool, _: &mut Cx<bool>) -> El {
        const BOUNCE: &[crate::Beat] = &[
            crate::Beat::new(0.0).opacity(0.5).scale(0.6),
            crate::Beat::new(0.56).easing(crate::Easing::LINEAR),
            crate::Beat::new(1.12).opacity(0.5).scale(0.6).easing(crate::Easing::LINEAR),
            crate::Beat::new(1.4).opacity(0.5).scale(0.6),
        ];
        let dot = el().key("dot").size(4.0, 4.0).fill(Color::WHITE);
        el().size(20.0, 20.0).child(if *bouncing { dot.sequence(crate::Sequence::new(BOUNCE).repeating()) } else { dot })
    }
    let pose = |rt: &Runtime<bool>| rt.elements().into_iter().find(|e| e.key.as_deref() == Some("dot")).unwrap();
    let mut rt = Runtime::new(true, view, (20.0, 20.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let commits = rt.stats.commits;
    for lap in 0..3 {
        let to_quarter = if lap == 0 { 0.28 } else { 1.4 - 0.56 + 0.28 };
        assert!(rt.frame(to_quarter), "lap {lap} keeps asking for frames");
        assert!((pose(&rt).scale - 0.8).abs() < 1e-3, "lap {lap}: {}", pose(&rt).scale);
        assert!((pose(&rt).opacity - 0.75).abs() < 1e-3);
        assert!(rt.frame(0.28));
        assert!((pose(&rt).scale - 1.0).abs() < 1e-3, "lap {lap} peaks");
    }
    assert_eq!(rt.stats.commits, commits, "laps play on the render clock");
    rt.update(|s, _| *s = false);
    for _ in 0..120 { rt.frame(1.0 / 60.0); }
    assert!(!rt.frame(1.0 / 60.0), "a dropped loop cools and sleeps");
    assert!((pose(&rt).scale - 1.0).abs() < 1e-3 && (pose(&rt).opacity - 1.0).abs() < 1e-3);
    let mut reduced = Runtime::new(true, view, (20.0, 20.0), Env::new(true, 1.0));
    reduced.set_system_reduced_motion(true);
    assert!(!reduced.frame(0.0));
    reduced.frame(0.56);
    assert_eq!(pose(&reduced).scale, 0.6, "reduced motion holds the first pose");
    assert_eq!(pose(&reduced).loop_phase, Some(0.0));
}
