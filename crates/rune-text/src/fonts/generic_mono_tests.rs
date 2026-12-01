use parley::PositionedLayoutItem;
use rune_core::tok::{Family, TextStyle};

use crate::TextSystem;

fn first_font(ts: &mut TextSystem, family: Family) -> Vec<(usize, u32)> {
    let layout = ts.layout_rich("M", &[], TextStyle::new(14.0, 400.0).family(family), 2.0, None);
    let mut ids = Vec::new();
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(run) = item else { continue };
            let font = run.run().font();
            ids.push((font.data.as_ref().as_ptr() as usize, font.index));
        }
    }
    ids
}

/// A named CSS list whose families are not installed falls back through its generic
/// `monospace` or `ui-monospace` to the monospace font `Family::SystemMono` shapes with, not to
/// the sans; a terminal's stack of mono fonts keeps a monospace cell on a machine with none of
/// them.
#[test]
fn a_named_lists_generic_monospace_shapes_with_the_system_monospace_font() {
    let mut ts = TextSystem::default();
    if ts.system_mono().is_empty() {
        eprintln!("skipping: no monospace font installed");
        return;
    }
    let mono = first_font(&mut ts, Family::SystemMono);
    let sans = first_font(&mut ts, Family::Sans);
    assert_ne!(mono, sans);
    for list in ["No Such Mono, \"Also Missing\", monospace", "No Such Mono, ui-monospace"] {
        assert_eq!(first_font(&mut ts, Family::Named(list)), mono, "{list}");
        assert_eq!(ts.resolved_family(Family::Named(list)), ts.resolved_family(Family::SystemMono), "{list}");
    }
    let mut fresh = TextSystem::default();
    let first = first_font(&mut fresh, Family::Named("No Such Mono, monospace"));
    assert_eq!(first, first_font(&mut fresh, Family::SystemMono), "before anything else loads the system mono");
}
