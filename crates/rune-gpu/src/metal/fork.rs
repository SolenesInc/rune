//! The fork's settings for this backend (FORK.md).

/// Whether sampled textures the CPU writes, or only the GPU reads, use `MTLStorageMode::Shared`
/// on Apple Silicon (upstream #1764), so an idle texture takes a write in place with
/// `replaceRegion`. Off: on the Apple Paravirtual device of GitHub's macOS runners, a write in
/// place lost what an earlier staged blit had put into the same texture, and attn's glyph
/// atlases dropped glyphs. Every sampled texture is `Private` and every write a staged blit, as
/// before #1764.
pub(super) const SHARED_SAMPLED_TEXTURES: bool = false;

/// Sets the minimum on-screen duration (seconds) passed to Metal's
/// `presentDrawable:afterMinimumDuration:` for the next present on `surface`. `None` (or `<= 0`)
/// presents immediately on the next display refresh with `presentDrawable:`.
pub fn set_present_min_duration(surface: &wgpu::Surface<'_>, secs: Option<f64>) {
    if let Some(surface) = surface.as_custom::<super::surface::MetalSurface>() {
        surface.set_present_min_duration(secs);
    }
}
