//! Isolated subtree captures that hold video and external surfaces: the capture draws each at the
//! frame it shows, and leaves the window's own surfaces to be prepared again by its next frame.

use rune_image::pixels::ImageAtlas;
#[cfg(not(target_arch = "wasm32"))]
use rune_image::pixels::Pixels;
use rune_image::place::{SurfaceDraw, SurfaceRevision};
use rune_paint::SubtreeCapture;
use rune_paint::atlas::GlyphAtlas;

use crate::Renderer;

/// What a capture draws into: the device, its queue, and the atlases its instances sample.
#[doc(hidden)]
pub struct CaptureTarget<'a> {
    pub device: &'a rune_gpu::Device,
    pub queue: &'a rune_gpu::Queue,
    pub images: &'a mut ImageAtlas,
    pub atlas: &'a mut dyn GlyphAtlas,
}

impl Renderer {
    /// [`Self::render_subtree_to_readback`], with `surfaces` drawn at their latest frames.
    #[doc(hidden)]
    pub fn render_subtree_with_surfaces_to_readback<S, D: SurfaceRevision>(
        &mut self, target: CaptureTarget<'_>, capture: &SubtreeCapture<S>,
        surfaces: &[SurfaceDraw<D>], format: rune_gpu::TextureFormat,
    ) -> rune_staging::Readback {
        let CaptureTarget { device, queue, images, atlas } = target;
        self.prepare_captured_surfaces(device, queue, surfaces, capture, format);
        let readback = self.render_subtree_to_readback(device, queue, images, atlas, capture, format);
        self.leave_captured_surfaces();
        readback
    }

    /// [`Self::capture_prepared_subtree_pixels`], with `surfaces` drawn at their latest frames.
    #[doc(hidden)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_subtree_with_surfaces_pixels<S, D: SurfaceRevision>(
        &mut self, target: CaptureTarget<'_>, capture: &SubtreeCapture<S>, surfaces: &[SurfaceDraw<D>],
    ) -> Result<Pixels, String> {
        let CaptureTarget { device, queue, images, atlas } = target;
        let format = self.subtree_target_format(capture.srgb_blend);
        self.prepare_captured_surfaces(device, queue, surfaces, capture, format);
        let pixels = self.capture_prepared_subtree_pixels(device, queue, images, atlas, capture);
        self.leave_captured_surfaces();
        pixels
    }

    /// The window waits for the pipelines that compile on a thread of their own, and draws again. A
    /// capture has no later frame, so it compiles them in place of that thread's.
    ///
    /// An empty `surfaces` still prepares while the window draws surfaces, which would otherwise
    /// draw in the capture at the window's own places.
    fn prepare_captured_surfaces<S, D: SurfaceRevision>(
        &mut self, device: &rune_gpu::Device, queue: &rune_gpu::Queue, surfaces: &[SurfaceDraw<D>],
        capture: &SubtreeCapture<S>, format: rune_gpu::TextureFormat,
    ) {
        if surfaces.iter().any(|drawn| drawn.surface.has_latest_frame()) && self.surfaces_pending() {
            self.surfaces_building = None;
        }
        if !surfaces.is_empty() || self.surfaces.is_some() {
            self.prepare_surfaces_for_format_generic(
                device, queue, surfaces, capture.size, format, capture.srgb_blend, self.uploads.edr_headroom,
            );
        }
    }

    fn leave_captured_surfaces(&mut self) {
        if let Some(s) = &mut self.surfaces {
            s.set_srgb_blend(self.srgb_blend);
            s.set_target_format(self.format);
            s.set_edr_headroom(crate::upload::surfaces::edr_headroom_for_target(
                self.format, self.srgb_blend, self.uploads.edr_headroom,
            ));
        }
    }
}
