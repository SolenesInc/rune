use super::*;

#[path = "../../../../vendor/winit/src/platform_impl/linux/common/xkb/vmod_probe.rs"]
mod winit_vmod_probe;

const MOD1: u32 = 1 << 3;
const MOD4: u32 = 1 << 6;

fn xkbcommon_before_1_8(_depressed: u32) -> bool {
    false
}

#[test]
fn fork_alt_and_super_fall_back_to_mod1_and_mod4_when_no_virtual_modifier_reads_active() {
    let masks = resolve_mod_masks(RawModMasks {
        alt: probe_vmod_mask(xkbcommon_before_1_8),
        super_mod: probe_vmod_mask(xkbcommon_before_1_8),
        hyper: probe_vmod_mask(xkbcommon_before_1_8),
        meta: probe_vmod_mask(xkbcommon_before_1_8),
        mod1: MOD1,
        mod4: MOD4,
    });
    assert_eq!(masks, ResolvedModMasks::fallback());
    assert!(masks.alt_active(MOD1) && masks.super_active(MOD4));
}

#[test]
fn fork_winit_reads_a_virtual_modifier_that_never_reads_active_as_undeclared() {
    assert_eq!(winit_vmod_probe::probe_vmod_mask(xkbcommon_before_1_8), None);
    assert_eq!(winit_vmod_probe::probe_vmod_mask(|dep| dep & MOD1 == MOD1), Some(MOD1));
}
