use std::time::Duration;

use super::{DisplayLinkCore, LOW_POWER_FRAME, Opportunity, ThermalState, present_min_duration};
use crate::time::Instant;

fn ms(n: u64) -> Duration { Duration::from_millis(n) }

#[test]
fn fork_present_min_duration_none_at_native_rate_and_half_refresh_below_capped_period() {
    let p120 = Duration::from_nanos(1_000_000_000 / 120);
    let p100 = Duration::from_nanos(1_000_000_000 / 100);
    let p60 = LOW_POWER_FRAME;
    let p30 = Duration::from_nanos(1_000_000_000 / 30);

    assert_eq!(present_min_duration(p120, p120), None);
    assert_eq!(present_min_duration(p60, p60), None);
    assert_eq!(present_min_duration(p120, p60), None);
    assert_eq!(present_min_duration(p60, Duration::ZERO), None);

    let d60_on_120 = present_min_duration(p60, p120).expect("60 Hz on 120 Hz needs a floor");
    assert!((d60_on_120 - 0.0125).abs() < 1e-4, "expected ~12.5 ms, got {d60_on_120}");

    let d30_on_120 = present_min_duration(p30, p120).expect("30 Hz on 120 Hz needs a floor");
    assert!((d30_on_120 - 0.029166).abs() < 1e-4, "expected ~29.17 ms, got {d30_on_120}");

    let d60_on_100 = present_min_duration(p60, p100).expect("60 Hz on 100 Hz needs a floor");
    assert!((d60_on_100 - 0.011666).abs() < 1e-4, "expected ~11.67 ms, got {d60_on_100}");
}

#[test]
fn fork_display_link_core_tracks_subnative_present_duration_and_clears_on_native_urgent_or_stop() {
    let p120 = Duration::from_nanos(1_000_000_000 / 120);
    let t0 = Instant::now();
    let mut core = DisplayLinkCore::new(p120);
    core.set_thermal(ThermalState::Fair);

    // Unsteered under ThermalState::Fair paces at 60 Hz on 120 Hz hardware.
    assert_eq!(core.claim(Some(t0 + p120), t0), Opportunity::Tick(t0 + p120));
    let floor = core.present_min_duration().expect("60 Hz cap sets a present duration floor");
    assert!((floor - 0.0125).abs() < 1e-4, "expected ~12.5 ms, got {floor}");
    core.presented(t0 + ms(1));

    // Urgent admission bypasses pacing once and clears the minimum duration for that frame.
    core.admit_once();
    assert_eq!(core.claim(None, t0 + ms(4)), Opportunity::UrgentNow);
    assert_eq!(core.present_min_duration(), None);
    core.presented(t0 + ms(5));

    // User input lifts ThermalState::Fair back to native 120 Hz -> no minimum duration.
    let t_input = t0 + ms(40);
    core.note_input(t_input);
    assert_eq!(core.claim(Some(t_input + p120), t_input), Opportunity::Tick(t_input + p120));
    assert_eq!(core.present_min_duration(), None);

    // Low Power Mode caps even steered motion at 60 Hz -> sets the floor again.
    core.set_capped(true);
    let t_lpm = t_input + ms(20);
    assert_eq!(core.claim(Some(t_lpm + p120), t_lpm), Opportunity::Tick(t_lpm + p120));
    assert!(core.present_min_duration().is_some());

    // Coasting, stopping, or unpaced draws clear any stale floor.
    let _ = core.coast();
    assert_eq!(core.present_min_duration(), None);

    assert_eq!(core.claim(Some(t_lpm + ms(40) + p120), t_lpm + ms(40)), Opportunity::Tick(t_lpm + ms(40) + p120));
    assert!(core.present_min_duration().is_some());
    core.consume_unpaced();
    assert_eq!(core.present_min_duration(), None);
}
