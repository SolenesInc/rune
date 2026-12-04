//! Reads which real modifiers carry an XKB virtual modifier.

/// The real modifiers that make a virtual modifier active, or `None` when it never reads active,
/// not even with all eight real modifiers held. libxkbcommon before 1.8 never reports a virtual
/// modifier active, so there every virtual modifier is `None` and the `Mod1`/`Mod4` fallbacks
/// apply.
pub(super) fn probe_vmod_mask(mut is_active: impl FnMut(u32) -> bool) -> Option<u32> {
    let mut mask = 0u32;
    for bit in 0..8u32 {
        if is_active(1u32 << bit) {
            mask |= 1u32 << bit;
        }
    }
    if mask != 0 {
        return Some(mask);
    }
    if !is_active(0xff) {
        return None;
    }
    for bit in 0..8u32 {
        if !is_active(0xff & !(1u32 << bit)) {
            mask |= 1u32 << bit;
        }
    }
    Some(mask)
}
