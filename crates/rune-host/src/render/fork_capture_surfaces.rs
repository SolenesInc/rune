//! Draws an isolated subtree capture with the video and external surfaces in it. A build without
//! surfaces draws the capture's stream alone.

use super::{Renderer, SubtreeCapture};

type Device<'a> = (&'a rune_gpu::Device, &'a rune_gpu::Queue);
type Atlases<'a> = (&'a mut crate::pixels::ImageAtlas, &'a mut crate::text::Atlas);

#[cfg(feature = "native-surface")]
fn target<'a>(
    (device, queue): Device<'a>,
    (images, atlas): Atlases<'a>,
    capture: &SubtreeCapture,
) -> rune_render_core::scaled::CaptureTarget<'a> {
    if !capture.surfaces.is_empty() {
        super::facade::surface_backend::ensure_surface_backend_hooks();
    }
    rune_render_core::scaled::CaptureTarget { device, queue, images, atlas }
}

pub(crate) fn to_readback(
    renderer: &mut Renderer,
    gpu: Device<'_>,
    atlases: Atlases<'_>,
    capture: &SubtreeCapture,
    format: rune_gpu::TextureFormat,
) -> rune_staging::Readback {
    #[cfg(feature = "native-surface")]
    {
        let target = target(gpu, atlases, capture);
        renderer.render_subtree_with_surfaces_to_readback(target, capture, &capture.surfaces, format)
    }
    #[cfg(not(feature = "native-surface"))]
    renderer.render_subtree_to_readback(gpu.0, gpu.1, atlases.0, atlases.1, capture, format)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn to_pixels(
    renderer: &mut Renderer,
    gpu: Device<'_>,
    atlases: Atlases<'_>,
    capture: &SubtreeCapture,
) -> Result<crate::Pixels, String> {
    #[cfg(feature = "native-surface")]
    {
        let target = target(gpu, atlases, capture);
        renderer.capture_subtree_with_surfaces_pixels(target, capture, &capture.surfaces)
    }
    #[cfg(not(feature = "native-surface"))]
    renderer.capture_prepared_subtree_pixels(gpu.0, gpu.1, atlases.0, atlases.1, capture)
}
